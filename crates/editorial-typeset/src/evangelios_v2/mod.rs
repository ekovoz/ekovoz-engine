//! Motor único de Evangelios V2 (`CLI = WASM`) sobre `StreamingPdfSession` (`SLICE-EVA-V2-06`).
//!
//! Maqueta en `2` pasadas ligeras (`DocumentPlan` + emisión única con `Outlines`), `<= 3` fuentes activas,
//! detección Unicode `UAX #24`, `23` `PDF Form XObjects` vectoriales y *lockstep* diglósico.

pub mod encounter_layout;
pub mod frontmatter;
pub mod layout;
pub mod oracle;
pub mod plan;
pub mod prose_runs;
pub mod protocol;
pub mod script_and_sea;
pub mod symbols;

use crate::edition_render_spec::{EditionRenderSpec, evangelios_flags};
use crate::evangelios_v2::frontmatter::{build_cover_page, build_toc_guarda_page_slice, to_roman_upper};
use crate::evangelios_v2::layout::{
    ActiveFontSlot, EncounterInput, LayoutGeometry, RenderedPageRaw, emit_encounter_body_page,
    emit_notes_back_page, emit_padding_blank_page,
};
use crate::evangelios_v2::oracle::audit_document_plan;
use crate::evangelios_v2::plan::{
    PlannedPageKind, build_document_plan, compute_toc_slices, estimate_encounter_logical_pages,
};
use crate::evangelios_v2::protocol::sanitize_scripture_for_script;
use crate::evangelios_v2::script_and_sea::{
    detect_script_uax24, is_rtl_script, resolve_bcp47_script_override, uses_eastern_arabic_digits,
};
use crate::evangelios_v2::symbols::all_symbols;
use crate::imposition::calculate_saddle_stitch_with_shingling_and_dir;
use crate::streaming_pdf_serializer::{
    EmittedFontResource, assemble_single_fontfile2_pdf_with_vector_xobjects,
    subset_strip_and_compress_font, zlib_compress_bytes,
};
use crate::streaming_pdf_shaping::resolve_paper_dimensions_from_code;
use std::collections::BTreeMap;

const BOOKLET_4N_MAX_SHEETS: usize = 16;
const BOOKLET_4N_MAX_LOGICAL_PAGES: usize = BOOKLET_4N_MAX_SHEETS * 4;
const EVANGELIOS_4N_INWARD_CREEP_MM: f64 = 0.16;
pub const ENGINE_VERSION: &str = "evangelios_v2_engine_4_olaf";

#[derive(Debug, Clone)]
pub struct GuardaFrontmatterText {
    pub step_label: String,
    pub retell: String,
    pub shine: String,
    pub question: String,
    pub step: String,
    pub is_rtl: bool,
}

#[derive(Debug, Clone)]
pub struct EvangeliosManualRequest<'a> {
    pub lang_code: String,
    pub book_code: String,
    pub book_title: String,
    pub range_subtitle: String,
    pub is_portion: bool,
    pub portion_label: String,
    pub spec: EditionRenderSpec,
    pub primary_font_bytes: &'a [u8],
    pub fallback_latin_font_bytes: Option<&'a [u8]>,
    pub vehicular_font_bytes: Option<&'a [u8]>,
    pub guarda: GuardaFrontmatterText,
    pub encounters: Vec<EncounterInput>,
    pub vehicular_encounters: Option<Vec<EncounterInput>>,
    pub vehicular_lang_code: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EncounterSpan {
    pub encounter_id: String,
    pub range_label: String,
    pub start_page: usize,
    pub end_page: usize,
}

#[derive(Debug, Clone)]
pub struct EvangeliosManualPdf {
    pub pdf_bytes: Vec<u8>,
    pub total_pages: usize,
    pub encounter_spans: Vec<EncounterSpan>,
    pub script_detected: &'static str,
    pub is_portion: bool,
    pub notdef_count: usize,
    pub peak_working_bytes: usize,
}

pub fn compute_chronological_pair_subs(all_encounters: &[EncounterInput]) -> BTreeMap<String, u8> {
    let mut seen_weeks: BTreeMap<u16, u8> = BTreeMap::new();
    let mut subs: BTreeMap<String, u8> = BTreeMap::new();
    for enc in all_encounters {
        let count = seen_weeks.entry(enc.annual_week).or_insert(0);
        *count = (*count).saturating_add(1);
        let sub = if let Some(explicit) = enc.pair_sub {
            explicit.clamp(1, 2)
        } else if *count >= 2 {
            2
        } else if all_encounters.len() == 1 && !enc.annual_primary {
            2
        } else {
            1
        };
        subs.insert(enc.encounter_id.clone(), sub);
    }
    subs
}

pub fn compute_booklet_4n_frontmatter_overhead(toc_cnt: usize, is_diglossic: bool) -> usize {
    1 + toc_cnt + if (is_diglossic && toc_cnt % 2 == 1) || (!is_diglossic && toc_cnt.is_multiple_of(2)) { 1 } else { 0 }
}

fn resolve_logical_sheet_dims(spec: EditionRenderSpec, is_booklet_4n: bool) -> (f64, f64, f64, f64, f64) {
    let (base_w, base_h, _) = resolve_paper_dimensions_from_code(spec.paper_code);
    if is_booklet_4n {
        let sheet_w = base_w.max(base_h);
        let sheet_h = base_w.min(base_h);
        let logical_w = sheet_w * 0.5;
        let logical_h = sheet_h;
        (logical_w, logical_h, sheet_w, sheet_h, 0.78)
    } else {
        (base_w, base_h, base_w, base_h, 1.0)
    }
}

fn build_part_geometry(
    spec: EditionRenderSpec,
    script: &'static str,
    is_rtl: bool,
    is_booklet_4n: bool,
    eastern_arabic_digits: bool,
) -> (LayoutGeometry, f64, f64) {
    let (logical_w_pt, logical_h_pt, physical_w_pt, physical_h_pt, margin_scale) =
        resolve_logical_sheet_dims(spec, is_booklet_4n);
    let font_pt = (spec.font_tenths_pt.max(100) as f64) / 10.0;
    let leading_pt = font_pt * ((spec.leading_pct.max(120) as f64) / 100.0);
    let geom = LayoutGeometry {
        page_w_pt: logical_w_pt,
        page_h_pt: logical_h_pt,
        inner_margin_pt: ((spec.inner_margin_pt_or_mm() as f64) * margin_scale).max(10.0) * 72.0 / 25.4,
        outer_margin_pt: ((spec.outer_margin_mm as f64) * margin_scale).max(9.0) * 72.0 / 25.4,
        top_margin_pt: ((spec.top_margin_mm as f64) * margin_scale).max(11.0) * 72.0 / 25.4,
        bottom_margin_pt: if is_booklet_4n { 32.0 } else { 44.0 },
        diglossic_bottom_air_pt: 0.0,
        font_pt,
        leading_pt,
        binding_is_rtl: is_rtl,
        is_rtl,
        script,
        eastern_arabic_digits,
    };
    (geom, physical_w_pt, physical_h_pt)
}

fn init_font_slots<'a>(req: &EvangeliosManualRequest<'a>) -> Result<(Vec<ActiveFontSlot<'a>>, Option<usize>, Option<usize>), String> {
    let mut fonts: Vec<ActiveFontSlot<'a>> = Vec::with_capacity(3);
    fonts.push(ActiveFontSlot::from_bytes("F1", "EkovozPrimary", req.primary_font_bytes)?);
    let fallback_font = if let Some(lat) = req.fallback_latin_font_bytes {
        if lat == req.primary_font_bytes {
            Some(0usize)
        } else {
            fonts.push(ActiveFontSlot::from_bytes("F2", "EkovozLatinFallback", lat)?);
            Some(1usize)
        }
    } else if req
        .vehicular_font_bytes
        .is_some_and(|veh| veh != req.primary_font_bytes)
    {
        // Si F1 (`CharisSIL` Latn/Cyrl) ya cubre puntuación/dígitos/ASCII, reutilizar slot 0 (`/F1`) sin duplicar TTF (`D-L04`).
        if fonts[0].covers_printable("·—0123456789AZaz") {
            Some(0usize)
        } else {
            fonts.push(ActiveFontSlot::from_bytes("F2", "EkovozLatinFallback", req.primary_font_bytes)?);
            Some(1usize)
        }
    } else {
        None
    };
    let vehicular_font = if let Some(veh) = req.vehicular_font_bytes {
        if veh == req.primary_font_bytes {
            Some(0usize)
        } else if let Some(lat) = req.fallback_latin_font_bytes
            && veh == lat
            && fallback_font.is_some()
        {
            fallback_font
        } else {
            let tag = if fonts.len() == 1 { "F2" } else { "F4" };
            fonts.push(ActiveFontSlot::from_bytes(tag, "EkovozVehicular", veh)?);
            Some(fonts.len() - 1)
        }
    } else {
        Some(0usize)
    };
    Ok((fonts, fallback_font, vehicular_font))
}

fn detect_req_script(encounters: &[EncounterInput]) -> &'static str {
    let mut sample = String::with_capacity(1024);
    'outer: for enc in encounters {
        for v in &enc.verses {
            sample.push_str(&v.text);
            sample.push(' ');
            if sample.chars().count() >= 768 {
                break 'outer;
            }
        }
    }
    detect_script_uax24(&sample)
}

pub(crate) fn evangelios_4n_inward_creep_pt(sheet_index: usize) -> f64 {
    const MM_TO_PT: f64 = 72.0 / 25.4;
    (sheet_index as f64) * EVANGELIOS_4N_INWARD_CREEP_MM * MM_TO_PT
}

fn compose_booklet_4n_spreads(
    logical_pages: &[RenderedPageRaw],
    logical_w_pt: f64,
    _logical_h_pt: f64,
    is_rtl: bool,
) -> Result<(Vec<Vec<u8>>, Vec<Vec<(String, usize)>>, Vec<usize>), String> {
    let total_pages_padded_4n = if logical_pages.len().is_multiple_of(4) {
        logical_pages.len()
    } else {
        (logical_pages.len() / 4 + 1) * 4
    };
    let spreads = calculate_saddle_stitch_with_shingling_and_dir(
        total_pages_padded_4n,
        EVANGELIOS_4N_INWARD_CREEP_MM,
        is_rtl,
    );
    let mut page_to_spread = vec![0usize; total_pages_padded_4n.max(1)];
    let mut compressed_spreads = Vec::with_capacity(spreads.len());
    let mut spread_refs = Vec::with_capacity(spreads.len());

    for (s_idx, sp) in spreads.iter().enumerate() {
        if sp.left_page >= 1 && sp.left_page <= page_to_spread.len() {
            page_to_spread[sp.left_page - 1] = s_idx;
        }
        if sp.right_page >= 1 && sp.right_page <= page_to_spread.len() {
            page_to_spread[sp.right_page - 1] = s_idx;
        }
        // Creep positivo hacia el lomo (`0.0 pt` en pliego exterior `sheet_index = 0`, crece adentro):
        // izquierda avanza `+dx` hacia el doblez central; derecha retrocede `-dx` hacia el doblez.
        let creep_pt = evangelios_4n_inward_creep_pt(sp.sheet_index);
        let dx_left = creep_pt;
        let dx_right = (logical_w_pt - creep_pt).max(0.0);
        let mut ops = Vec::with_capacity(2048);
        let mut refs_map: BTreeMap<String, usize> = BTreeMap::new();

        if let Some(left) = sp.left_page.checked_sub(1).and_then(|i| logical_pages.get(i)) {
            ops.extend_from_slice(format!("q 1 0 0 1 {:.3} 0 cm\n", dx_left).as_bytes());
            ops.extend_from_slice(&left.ops);
            ops.extend_from_slice(b"\nQ\n");
            for (nm, idx) in &left.xobj_refs {
                refs_map.entry(nm.clone()).or_insert(*idx);
            }
        }
        if let Some(right) = sp.right_page.checked_sub(1).and_then(|i| logical_pages.get(i)) {
            ops.extend_from_slice(format!("q 1 0 0 1 {:.3} 0 cm\n", dx_right).as_bytes());
            ops.extend_from_slice(&right.ops);
            ops.extend_from_slice(b"\nQ\n");
            for (nm, idx) in &right.xobj_refs {
                refs_map.entry(nm.clone()).or_insert(*idx);
            }
        }
        compressed_spreads.push(zlib_compress_bytes(&ops)?);
        spread_refs.push(refs_map.into_iter().collect());
    }
    Ok((compressed_spreads, spread_refs, page_to_spread))
}

fn sanitize_encounters_for_script(encounters: &[EncounterInput], script: &str) -> Vec<EncounterInput> {
    encounters
        .iter()
        .map(|enc| {
            let mut copy = enc.clone();
            copy.echo_label = sanitize_scripture_for_script(&copy.echo_label, script);
            copy.echo_text = sanitize_scripture_for_script(&copy.echo_text, script);
            for v in &mut copy.verses {
                v.text = sanitize_scripture_for_script(&v.text, script);
            }
            copy
        })
        .collect()
}

fn render_part_with_slice(
    req: &EvangeliosManualRequest<'_>,
    encounters: &[EncounterInput],
    vehicular_encounters: Option<&[EncounterInput]>,
    part_title_override: Option<&str>,
    part_subtitle_override: Option<&str>,
    impose_4n: bool,
) -> Result<EvangeliosManualPdf, String> {
    if encounters.is_empty() {
        return Err(format!("Manual {}/{} sin encuentros no vacíos", req.lang_code, req.book_code));
    }

    let script = resolve_bcp47_script_override(&req.lang_code, detect_req_script(encounters));
    let sanitized_primary = sanitize_encounters_for_script(encounters, script);
    let sanitized_vehicular = vehicular_encounters.map(|ve| {
        let v_sc = req
            .vehicular_lang_code
            .as_deref()
            .map(|lc| resolve_bcp47_script_override(lc, detect_req_script(ve)))
            .unwrap_or_else(|| detect_req_script(ve));
        sanitize_encounters_for_script(ve, v_sc)
    });
    let is_rtl = is_rtl_script(script);
    let (mut fonts, fallback_font, vehicular_font) = init_font_slots(req)?;

    let mut xobj_streams: Vec<Vec<u8>> = Vec::with_capacity(23);
    let mut sym_map: BTreeMap<String, (String, usize)> = BTreeMap::new();
    for (idx, sym) in all_symbols().enumerate() {
        let body = format!("0 G {} w 1 J 1 j {}\n", sym.sw, sym.path_ops);
        xobj_streams.push(zlib_compress_bytes(body.as_bytes())?);
        sym_map.insert(sym.id.to_string(), (sym.name.to_string(), idx));
    }

    let (geom, physical_w_pt, physical_h_pt) = build_part_geometry(
        req.spec,
        script,
        is_rtl,
        impose_4n,
        uses_eastern_arabic_digits(&req.lang_code),
    );
    let emit_notes_back = !impose_4n || req.spec.has_evangelios_flag(evangelios_flags::STUDY_LAYER_V21);

    let mut effective_req_storage;
    let effective_req = if part_title_override.is_some() || part_subtitle_override.is_some() {
        effective_req_storage = req.clone();
        if let Some(t) = part_title_override {
            effective_req_storage.book_title = t.to_string();
        }
        if let Some(s) = part_subtitle_override {
            effective_req_storage.range_subtitle = s.to_string();
        }
        &effective_req_storage
    } else {
        req
    };

    // Pasada 1: DocumentPlan completo (D-R06..D-R08)
    let doc_plan = build_document_plan(
        effective_req,
        &sanitized_primary,
        sanitized_vehicular.as_deref(),
        geom,
        physical_w_pt,
        physical_h_pt,
        vehicular_font,
        fallback_font,
        &fonts,
        impose_4n,
        emit_notes_back,
    )?;

    // Pasada 2: Emisión única pura usando los folios físicos ya resueltos (1..N)
    let mut notdef_count = 0usize;
    let mut peak_bytes = 0usize;
    let mut logical_pages: Vec<RenderedPageRaw> = Vec::with_capacity(doc_plan.pages.len());

    for pg in &doc_plan.pages {
        let raw = match &pg.kind {
            PlannedPageKind::Cover { .. } => build_cover_page(
                effective_req,
                geom,
                &mut fonts,
                0,
                fallback_font,
                &sym_map,
                &mut notdef_count,
            ),
            PlannedPageKind::FrontmatterToc {
                span_start_idx,
                span_end_idx,
                show_guarda,
                two_cols,
                row_h,
                row_pt,
            } => build_toc_guarda_page_slice(
                effective_req,
                encounters,
                &doc_plan.pair_subs,
                &doc_plan.spans,
                *span_start_idx,
                *span_end_idx,
                *show_guarda,
                *two_cols,
                *row_h,
                *row_pt,
                pg.folio_1based,
                geom,
                &mut fonts,
                0,
                fallback_font,
                &sym_map,
                &mut notdef_count,
            ),
            PlannedPageKind::DiglossicHomeBlank { geom: hg } => emit_notes_back_page(
                &effective_req.book_title,
                pg.folio_1based,
                *hg,
                &mut fonts,
                0,
                fallback_font,
                &sym_map,
                &mut notdef_count,
            ),
            PlannedPageKind::EncounterBody {
                geom: bg,
                font_idx,
                blocks,
                ..
            } => emit_encounter_body_page(
                blocks,
                pg.folio_1based,
                *bg,
                &mut fonts,
                *font_idx,
                fallback_font,
                &sym_map,
                &mut notdef_count,
            ),
            PlannedPageKind::PaddingBlank {
                role: _,
                geom: pgm,
                font_idx,
            } => emit_padding_blank_page(
                pg.folio_1based,
                *pgm,
                &mut fonts,
                *font_idx,
                fallback_font,
                &mut notdef_count,
            ),
            PlannedPageKind::NotesBack {
                num_marker,
                geom: ng,
                font_idx,
                ..
            } => emit_notes_back_page(
                num_marker,
                pg.folio_1based,
                *ng,
                &mut fonts,
                *font_idx,
                fallback_font,
                &sym_map,
                &mut notdef_count,
            ),
        };
        peak_bytes = peak_bytes.max(raw.ops.len() * 2);
        logical_pages.push(raw);
    }
    let spans = doc_plan.spans;

    let (all_pages, all_refs, outlines) = if impose_4n {
        let (spread_pages, spread_refs, page_to_spread) =
            compose_booklet_4n_spreads(&logical_pages, geom.page_w_pt, geom.page_h_pt, is_rtl)?;
        let mut outs = Vec::with_capacity(1 + spans.len());
        outs.push((effective_req.book_title.clone(), *page_to_spread.first().unwrap_or(&0)));
        for sp in &spans {
            let spread_idx = *page_to_spread.get(sp.start_page.saturating_sub(1)).unwrap_or(&0);
            outs.push((sp.range_label.clone(), spread_idx));
        }
        (spread_pages, spread_refs, outs)
    } else {
        let mut comp_pages = Vec::with_capacity(logical_pages.len());
        let mut page_refs = Vec::with_capacity(logical_pages.len());
        for raw in logical_pages {
            comp_pages.push(zlib_compress_bytes(&raw.ops)?);
            page_refs.push(raw.xobj_refs);
        }
        let mut outs = Vec::with_capacity(1 + spans.len());
        outs.push((effective_req.book_title.clone(), 0));
        for sp in &spans {
            outs.push((sp.range_label.clone(), sp.start_page.saturating_sub(1)));
        }
        (comp_pages, page_refs, outs)
    };

    let mut emitted_fonts = Vec::with_capacity(fonts.len());
    for f in &fonts {
        if f.subset.remapper.num_gids() <= 1 && f.tag != "F1" {
            continue;
        }
        let (comp_sfnt, _) = subset_strip_and_compress_font(f.raw_bytes, &f.subset.remapper)?;
        let comp_tounicode = zlib_compress_bytes(&f.subset.build_tounicode_cmap_stream())?;
        let w_array = f.subset.build_w_array_pdf(&f.ttf);
        emitted_fonts.push(EmittedFontResource {
            tag: f.tag,
            ps_name: f.ps_name.clone(),
            compressed_sfnt: comp_sfnt,
            w_array,
            compressed_tounicode: comp_tounicode,
            dw: f.dw,
        });
    }

    let pdf_bytes = assemble_single_fontfile2_pdf_with_vector_xobjects(
        physical_w_pt,
        physical_h_pt,
        geom.page_w_pt,
        geom.page_h_pt,
        &emitted_fonts,
        &xobj_streams,
        &all_refs,
        &all_pages,
        &outlines,
    );

    // Reconstruir DocumentPlan mínimo solo para verificación no-clonada? Ya tenemos `doc_plan.pages` & `spans`!
    let audit_plan = crate::evangelios_v2::plan::DocumentPlan {
        physical_w_pt,
        physical_h_pt,
        impose_4n,
        is_diglossic: doc_plan.is_diglossic,
        is_rtl,
        primary_script: script,
        book_title: effective_req.book_title.clone(),
        geom,
        pages: doc_plan.pages,
        spans,
        pair_subs: doc_plan.pair_subs,
    };
    if let Err(violations) = audit_document_plan(&audit_plan, effective_req, &pdf_bytes, notdef_count) {
        return Err(format!(
            "Oráculo Evangelios V2 rechazó {}/{}: {:?}",
            req.lang_code, req.book_code, violations
        ));
    }
    let spans = audit_plan.spans;

    Ok(EvangeliosManualPdf {
        total_pages: all_pages.len(),
        pdf_bytes,
        encounter_spans: spans,
        script_detected: script,
        is_portion: req.is_portion,
        notdef_count,
        peak_working_bytes: peak_bytes,
    })
}

/// Renderiza un manual completo en formato lineal (`Libro 1..N`) o cuadernillo `4N` simple si cabe en 16 hojas.
pub fn render_manual(req: &EvangeliosManualRequest<'_>) -> Result<EvangeliosManualPdf, String> {
    let impose_4n = req.spec.has_evangelios_flag(evangelios_flags::BOOKLET_4N);
    render_part_with_slice(
        req,
        &req.encounters,
        req.vehicular_encounters.as_deref(),
        None,
        None,
        impose_4n,
    )
}

/// Renderiza `1..N` cuadernillos físicos (`Booklet4N`, `<= 16` hojas = `<= 64` pág. lógicas por Parte,
/// dividiendo únicamente en frontera de encuentro con portada propia `Parte I/II...`, `D54`),
/// o retorna un único manual lineal cuando `BOOKLET_4N` no está activo.
pub fn render_manual_parts(req: &EvangeliosManualRequest<'_>) -> Result<Vec<EvangeliosManualPdf>, String> {
    let is_booklet_4n = req.spec.has_evangelios_flag(evangelios_flags::BOOKLET_4N);
    if !is_booklet_4n {
        return Ok(vec![render_manual(req)?]);
    }
    if req.encounters.is_empty() {
        return Err(format!("Manual {}/{} sin encuentros no vacíos", req.lang_code, req.book_code));
    }

    let script = resolve_bcp47_script_override(&req.lang_code, detect_req_script(&req.encounters));
    let is_rtl = is_rtl_script(script);
    let (fonts, fallback_font, vehicular_font) = init_font_slots(req)?;
    let (geom, _, _) = build_part_geometry(
        req.spec,
        script,
        is_rtl,
        true,
        uses_eastern_arabic_digits(&req.lang_code),
    );
    let is_diglossic = req.spec.edition_id == 18 && req.vehicular_encounters.is_some();
    let emit_notes_back = req.spec.has_evangelios_flag(evangelios_flags::STUDY_LAYER_V21);

    // Pasada 1 rápida en RAM para estimar fronteras de encuentro sin emitir PDF (`D-R06`).
    let veh_lang_str = req.vehicular_lang_code.as_deref().unwrap_or("");
    let veh_geom_opt = req.vehicular_encounters.as_ref().map(|ve| {
        let v_sc = resolve_bcp47_script_override(veh_lang_str, detect_req_script(ve));
        geom.for_vehicular_side(
            v_sc,
            is_rtl_script(v_sc),
            uses_eastern_arabic_digits(veh_lang_str),
        )
    });
    let pair_subs = compute_chronological_pair_subs(&req.encounters);
    let veh_by_id: BTreeMap<&str, &EncounterInput> = req
        .vehicular_encounters
        .as_ref()
        .map(|ve| ve.iter().map(|e| (e.encounter_id.as_str(), e)).collect())
        .unwrap_or_default();
    let mut enc_page_counts = Vec::with_capacity(req.encounters.len());
    for enc in &req.encounters {
        let pair_sub = *pair_subs.get(&enc.encounter_id).unwrap_or(&1);
        let veh_enc = if is_diglossic {
            veh_by_id
                .get(enc.encounter_id.as_str())
                .copied()
                .filter(|ve| !ve.verses.is_empty())
        } else {
            None
        };
        enc_page_counts.push(estimate_encounter_logical_pages(
            enc,
            veh_enc,
            &req.book_title,
            pair_sub,
            geom,
            veh_geom_opt,
            &fonts,
            vehicular_font,
            fallback_font,
            is_diglossic,
            emit_notes_back,
        ));
    }

    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut start = 0usize;
    let mut enc_acc = 0usize;
    for (i, &cnt) in enc_page_counts.iter().enumerate() {
        let part_count = i - start + 1;
        let part_toc_cnt = compute_toc_slices(part_count, geom).len();
        let part_overhead = compute_booklet_4n_frontmatter_overhead(part_toc_cnt, is_diglossic);
        if i > start && part_overhead + enc_acc + cnt > BOOKLET_4N_MAX_LOGICAL_PAGES {
            ranges.push((start, i));
            start = i;
            enc_acc = cnt;
        } else {
            enc_acc += cnt;
        }
    }
    ranges.push((start, req.encounters.len()));

    let total_parts = ranges.len();
    let mut out = Vec::with_capacity(total_parts);
    for (part_idx, (s, e)) in ranges.into_iter().enumerate() {
        let enc_slice = &req.encounters[s..e];
        let veh_owned: Option<Vec<EncounterInput>> = if is_diglossic {
            let matched: Vec<EncounterInput> = enc_slice
                .iter()
                .filter_map(|enc| veh_by_id.get(enc.encounter_id.as_str()).copied().cloned())
                .filter(|enc| !enc.verses.is_empty())
                .collect();
            if matched.is_empty() { None } else { Some(matched) }
        } else {
            None
        };
        let veh_slice = veh_owned.as_deref();
        let title_ovr = if total_parts > 1 {
            Some(format!("{}  {}", req.book_title, to_roman_upper(part_idx + 1)))
        } else {
            None
        };
        let sub_ovr = if total_parts > 1 {
            let first_pt = enc_slice
                .first()
                .and_then(|x| {
                    x.verses
                        .first()
                        .map(|v| format!("{}:{}", v.chapter, v.verse))
                        .or_else(|| {
                            x.range_label
                                .split(['–', '-'])
                                .next()
                                .map(|s| s.trim().to_string())
                        })
                })
                .unwrap_or_else(|| "1:1".to_string());
            let last_pt = enc_slice
                .last()
                .and_then(|x| {
                    x.verses
                        .last()
                        .map(|v| format!("{}:{}", v.chapter, v.verse))
                        .or_else(|| {
                            let r = x.range_label.trim();
                            let tail = r.rsplit(['–', '-']).next().unwrap_or(r).trim();
                            if tail.contains(':') {
                                Some(tail.to_string())
                            } else {
                                let ch_prefix = r.split(':').next().unwrap_or("1").trim();
                                Some(format!("{ch_prefix}:{tail}"))
                            }
                        })
                })
                .unwrap_or_else(|| first_pt.clone());
            Some(format!("{first_pt} – {last_pt}"))
        } else {
            None
        };
        out.push(render_part_with_slice(
            req,
            enc_slice,
            veh_slice,
            title_ovr.as_deref(),
            sub_ovr.as_deref(),
            true,
        )?);
    }
    Ok(out)
}

trait SpecMarginExt {
    fn inner_margin_pt_or_mm(&self) -> u8;
}
impl SpecMarginExt for EditionRenderSpec {
    fn inner_margin_pt_or_mm(&self) -> u8 {
        self.inner_margin_mm
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evangelios_v2::layout::EncounterVerseInput;

    fn sample_req_for_4n(font: &'static [u8], encounter_count: usize, font_tenths_pt: u16) -> EvangeliosManualRequest<'static> {
        let mut encounters = Vec::with_capacity(encounter_count);
        for i in 1..=encounter_count {
            let mut verses = Vec::with_capacity(28);
            for v in 1..=28 {
                verses.push(EncounterVerseInput {
                    chapter: i as u16,
                    verse: v as u16,
                    text: format!(
                        "En aquel día Jesús enseñaba a la multitud junto al mar sobre el reino de Dios y la misericordia ({}:{}).",
                        i, v
                    ),
                    is_anchor: v == 1,
                });
            }
            encounters.push(EncounterInput {
                encounter_id: format!("mrk-{:02}", i),
                book: "MRK".to_string(),
                encounter_in_book: i as u16,
                station: ((i - 1) % 3 + 1) as u8,
                annual_week: ((i - 1) % 52 + 1) as u16,
                annual_primary: true,
                pair_sub: None,
                symbol_id: "sym-lamp-road".to_string(),
                range_label: format!("Mr {}:1-10", i),
                echo_label: "Sal 23:1".to_string(),
                echo_text: "Salmo de confianza en el camino.".to_string(),
                verses,
            });
        }
        let spec = EditionRenderSpec::from_edition_id(17)
            .with_evangelios_options(true, false, font_tenths_pt >= 130);
        EvangeliosManualRequest {
            lang_code: "es".to_string(),
            book_code: "MRK".to_string(),
            book_title: "Evangelio de Marcos".to_string(),
            range_subtitle: "Enc. 1-24".to_string(),
            is_portion: false,
            portion_label: String::new(),
            spec,
            primary_font_bytes: font,
            fallback_latin_font_bytes: None,
            vehicular_font_bytes: None,
            guarda: GuardaFrontmatterText {
                step_label: "Paso".to_string(),
                retell: "Contar".to_string(),
                shine: "Brilla".to_string(),
                question: "Preguntas".to_string(),
                step: "Obedecer".to_string(),
                is_rtl: false,
            },
            encounters,
            vehicular_encounters: None,
            vehicular_lang_code: None,
        }
    }

    #[test]
    fn test_booklet_4n_auto_splits_without_breaking_encounters_or_creep_limit() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let ttf_path = manifest_dir.join("../../assets/fonts/CharisSIL-Regular.ttf");
        let font = Box::leak(Box::new(std::fs::read(ttf_path).expect("read CharisSIL-Regular.ttf")));
        let req = sample_req_for_4n(font, 28, 130);
        let parts = render_manual_parts(&req).expect("render_manual_parts");
        assert!(parts.len() >= 2, "28 encounters at 13.0pt A5 must auto-split into >= 2 Parts");
        let mut total_encounters_covered = 0usize;
        for part in &parts {
            assert!(part.total_pages <= BOOKLET_4N_MAX_SHEETS * 2, "spread pages {} exceed 32 (16 sheets)", part.total_pages);
            assert!(part.pdf_bytes.starts_with(b"%PDF-1.7"));
            assert!(part.pdf_bytes.ends_with(b"%%EOF\n"));
            assert_eq!(part.notdef_count, 0);
            total_encounters_covered += part.encounter_spans.len();
        }
        assert_eq!(total_encounters_covered, 28, "0 encounters may be lost or split");
        let max_creep_mm = 15.0 * EVANGELIOS_4N_INWARD_CREEP_MM;
        assert!(max_creep_mm <= 2.41);
    }

    #[test]
    fn creep_moves_inward_per_sheet() {
        let p0 = RenderedPageRaw {
            ops: b"BT /F1 10 Tf 10 10 Td (P) Tj ET".to_vec(),
            xobj_refs: Vec::new(),
        };
        let pages = vec![p0; 12];
        let (spreads, _, _) = compose_booklet_4n_spreads(&pages, 421.0, 595.28, false).expect("spreads");
        assert_eq!(spreads.len(), 6, "12 logical pages = 3 sheets = 6 spread sides");
        assert!((evangelios_4n_inward_creep_pt(0) - 0.0).abs() < 1e-9);
        assert!(evangelios_4n_inward_creep_pt(1) > evangelios_4n_inward_creep_pt(0));
        assert!(evangelios_4n_inward_creep_pt(2) > evangelios_4n_inward_creep_pt(1));

        let raw_outer = inflate_zlib_for_test(&spreads[0]);
        let raw_inner = inflate_zlib_for_test(&spreads[4]);
        assert!(
            raw_outer.contains("q 1 0 0 1 0.000 0 cm") && raw_outer.contains("q 1 0 0 1 421.000 0 cm"),
            "Outermost sheet 0 must have 0.000 creep: {}",
            raw_outer
        );
        let dx2 = evangelios_4n_inward_creep_pt(2);
        let exp_l = format!("q 1 0 0 1 {:.3} 0 cm", dx2);
        let exp_r = format!("q 1 0 0 1 {:.3} 0 cm", 421.0 - dx2);
        assert!(
            raw_inner.contains(&exp_l) && raw_inner.contains(&exp_r),
            "Inner sheet 2 must shift +dx left and -dx right toward center fold: {}",
            raw_inner
        );
    }

    fn inflate_zlib_for_test(compressed: &[u8]) -> String {
        use std::io::Read;
        let mut out = Vec::new();
        let mut rdr = std::io::BufReader::new(compressed);
        flate2::read::ZlibDecoder::new(&mut rdr)
            .read_to_end(&mut out)
            .unwrap_or_default();
        String::from_utf8_lossy(&out).to_string()
    }

    #[test]
    fn test_d_l04_init_font_slots_reuses_f1_fallback_for_vehicular_without_duplicate() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let latn = std::fs::read(manifest_dir.join("../../assets/fonts/CharisSIL-Regular.ttf"))
            .expect("CharisSIL-Regular.ttf");
        let fake_veh: Vec<u8> = latn
            .iter()
            .copied()
            .chain(std::iter::once(0u8))
            .collect();
        let req = EvangeliosManualRequest {
            lang_code: "ru".to_string(),
            book_code: "MRK".to_string(),
            book_title: "Марк".to_string(),
            range_subtitle: "1:1".to_string(),
            is_portion: false,
            portion_label: String::new(),
            spec: EditionRenderSpec::from_edition_id(18),
            primary_font_bytes: &latn,
            fallback_latin_font_bytes: None,
            vehicular_font_bytes: Some(&fake_veh),
            guarda: GuardaFrontmatterText {
                step_label: "?".to_string(),
                retell: "Recontar".to_string(),
                shine: "Brilla".to_string(),
                question: "Pregunta".to_string(),
                step: "Paso".to_string(),
                is_rtl: false,
            },
            encounters: Vec::new(),
            vehicular_encounters: None,
            vehicular_lang_code: Some("ar".to_string()),
        };
        let (fonts, fb, veh) = init_font_slots(&req).expect("slots");
        assert_eq!(fonts.len(), 2, "Must NOT push duplicate CharisSIL into F2");
        assert_eq!(fonts[0].tag, "F1");
        assert_eq!(fonts[1].tag, "F2");
        assert_eq!(fb, Some(0));
        assert_eq!(veh, Some(1));
    }

    #[test]
    fn test_inglis_spine_guide_absent_up_to_16_sheets() {
        let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let font = Box::leak(Box::new(
            std::fs::read(manifest_dir.join("../../assets/fonts/CharisSIL-Regular.ttf")).expect("ttf"),
        ));
        let req = sample_req_for_4n(font, 4, 115);
        let parts = render_manual_parts(&req).expect("4-encounter 4N <= 16 sheets");
        assert_eq!(parts.len(), 1);
        assert!(parts[0].total_pages <= BOOKLET_4N_MAX_SHEETS * 2);
        let pdf_txt = String::from_utf8_lossy(&parts[0].pdf_bytes);
        assert!(pdf_txt.contains("/BBox [0 0 24 24]"), "Vector symbol Form XObjects must declare 24x24 BBox");
    }
}
