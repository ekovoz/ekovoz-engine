//! Oráculo determinista de invariantes editoriales y geométricos (`SLICE-EV2D-11`, `D-R12`, `ARB-EVA-40`).
//!
//! Valida el `DocumentPlan` (Pasada 1) + streams PDF reales (Pasada 2) contra las 8 reglas duras:
//! folios `1..N`, paridad espejo diglósica, cero desborde `< y_min`, `soloClosing == 0`, cero líneas
//! punteadas `d`, capitular/insignia solo en `verse == 1`, cero códigos OSIS/`Parte`/`Porción`/`es ·` en portada
//! y `notdef_count == 0`.

use crate::evangelios_v2::EvangeliosManualRequest;
use crate::evangelios_v2::plan::{DocumentPlan, PlanBlock, PlannedPageKind, SideRole};
use std::io::Read;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OracleViolation {
    InvalidFolioSequence { expected: usize, got: usize },
    DiglossicParityMismatch { folio: usize, role: &'static str },
    BottomMarginOverflow { folio: usize, min_y_x10: i64, y_min_x10: i64 },
    SoloClosingMarks { folio: usize },
    SoloHeadWithoutProse { folio: usize },
    CapProseOverlap { folio: usize, chapter: u16, prose_y_x10: i64 },
    DashedLineOperator { page_idx: usize },
    NonBinaryGray { page_idx: usize, detail: String },
    LiteralNotdefCidInStream { page_idx: usize },
    FauxItalicOrBold { page_idx: usize, detail: String },
    Booklet4NExceededSheets { logical_pages: usize },
    MissingOutlineOrFormXObject { detail: String },
    InvalidMidChapterDropCap { folio: usize, chapter: u16 },
    OrphanDropCap { folio: usize, chapter: u16 },
    RawOsisOrLanguageLeakInCover { text: String },
    MissingGlyphsNotdef { count: usize },
    CreepExceedsInnerMargin { max_creep_x10: i64, inner_margin_x10: i64 },
    DiglossicFreeAirBelowFloor { min_free_milli: u16 },
    MalformedPdf(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OracleReport {
    pub logical_pages: usize,
    pub pdf_pages: usize,
    pub notdef_count: usize,
    pub diglossic_min_free_ratio_milli: Option<u16>,
}

fn has_raw_osis_or_leak(text: &str, lang_code: &str) -> bool {
    let trimmed = text.trim();
    if matches!(trimmed, "MRK" | "MAT" | "LUK" | "JHN" | "ISA" | "PSA") {
        return true;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("parte ")
        || lower.contains("porción")
        || lower.contains("porcion")
        || lower.contains("portion")
    {
        return true;
    }
    let iso_prefix = format!("{} ·", lang_code.trim().to_ascii_lowercase());
    if lower.starts_with(&iso_prefix) {
        return true;
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let mut numeric_ranges = 0usize;
    for (k, &ch) in chars.iter().enumerate() {
        if matches!(ch, '-' | '–') {
            let left = chars[..k].iter().rfind(|c| !c.is_whitespace());
            let right = chars[k + 1..].iter().find(|c| !c.is_whitespace());
            if left.is_some_and(char::is_ascii_digit) && right.is_some_and(char::is_ascii_digit) {
                numeric_ranges += 1;
            }
        }
    }
    numeric_ranges > 2
}

pub fn audit_document_plan(
    plan: &DocumentPlan,
    req: &EvangeliosManualRequest<'_>,
    pdf_bytes: &[u8],
    notdef_count: usize,
) -> Result<OracleReport, Vec<OracleViolation>> {
    let mut violations = Vec::new();
    let mut diglossic_min_free_ratio_milli: Option<u16> = None;

    if notdef_count > 0 {
        violations.push(OracleViolation::MissingGlyphsNotdef { count: notdef_count });
    }
    if plan.impose_4n && plan.pages.len() > 64 {
        violations.push(OracleViolation::Booklet4NExceededSheets {
            logical_pages: plan.pages.len(),
        });
    }

    for (idx, pg) in plan.pages.iter().enumerate() {
        let expected = idx + 1;
        if pg.folio_1based != expected {
            violations.push(OracleViolation::InvalidFolioSequence {
                expected,
                got: pg.folio_1based,
            });
        }

        match &pg.kind {
            PlannedPageKind::Cover { book_title, sub_raw } => {
                if has_raw_osis_or_leak(book_title, &req.lang_code) {
                    violations.push(OracleViolation::RawOsisOrLanguageLeakInCover {
                        text: book_title.clone(),
                    });
                }
                if has_raw_osis_or_leak(sub_raw, &req.lang_code) {
                    violations.push(OracleViolation::RawOsisOrLanguageLeakInCover {
                        text: sub_raw.clone(),
                    });
                }
            }
            PlannedPageKind::EncounterBody {
                role,
                geom,
                blocks,
                has_prose,
                ..
            } => {
                if plan.is_diglossic && *role == SideRole::Vehicular {
                    let min_y = blocks
                        .iter()
                        .map(PlanBlock::min_y_pt)
                        .fold(plan.geom.y_top(), f64::min);
                    let usable_h = (plan.geom.y_top() - plan.geom.bottom_margin_pt).max(1.0);
                    let free_milli =
                        (((min_y - plan.geom.bottom_margin_pt).max(0.0) / usable_h) * 1000.0)
                            .round()
                            .clamp(0.0, 1000.0) as u16;
                    diglossic_min_free_ratio_milli = Some(
                        diglossic_min_free_ratio_milli
                            .map_or(free_milli, |cur| cur.min(free_milli)),
                    );
                }
                if plan.is_diglossic {
                    match role {
                        SideRole::Maternal if pg.folio_1based % 2 != 0 => {
                            violations.push(OracleViolation::DiglossicParityMismatch {
                                folio: pg.folio_1based,
                                role: "Maternal",
                            });
                        }
                        SideRole::Vehicular if pg.folio_1based % 2 != 1 => {
                            violations.push(OracleViolation::DiglossicParityMismatch {
                                folio: pg.folio_1based,
                                role: "Vehicular",
                            });
                        }
                        _ => {}
                    }
                    if (geom.inner_margin_pt - geom.outer_margin_pt).abs() > 0.1
                        && (geom.content_x(pg.folio_1based) - geom.content_x(pg.folio_1based + 1)).abs() < 0.1
                    {
                        violations.push(OracleViolation::DiglossicParityMismatch {
                            folio: pg.folio_1based,
                            role: "MirrorX",
                        });
                    }
                }
                if (geom.inner_margin_pt - geom.outer_margin_pt).abs() > 0.1 {
                    let is_odd = pg.folio_1based % 2 == 1;
                    let expected_x = if plan.is_rtl {
                        if is_odd { geom.outer_margin_pt } else { geom.inner_margin_pt }
                    } else if is_odd {
                        geom.inner_margin_pt
                    } else {
                        geom.outer_margin_pt
                    };
                    if geom.binding_is_rtl != plan.is_rtl
                        || (geom.content_x(pg.folio_1based) - expected_x).abs() > 0.1
                    {
                        violations.push(OracleViolation::DiglossicParityMismatch {
                            folio: pg.folio_1based,
                            role: if plan.is_rtl { "RtlMirrorX" } else { "MirrorX" },
                        });
                    }
                }

                let has_closing = blocks
                    .iter()
                    .any(|b| matches!(b, PlanBlock::ClosingMarks { .. }));
                if has_closing && !*has_prose {
                    violations.push(OracleViolation::SoloClosingMarks {
                        folio: pg.folio_1based,
                    });
                }
                let has_head = blocks.iter().any(|b| {
                    matches!(b, PlanBlock::EncounterHeader { .. } | PlanBlock::EchoBlock { .. })
                });
                if has_head && !*has_prose {
                    violations.push(OracleViolation::SoloHeadWithoutProse {
                        folio: pg.folio_1based,
                    });
                }

                // Recolectar AABB de DropCap / ChapterBadge y verificar que ninguna ProseLine se encime (`H136`).
                let x_left = geom.content_x(pg.folio_1based);
                let w = geom.content_w();
                let mut cap_boxes: Vec<(u16, f64, f64, f64, f64)> = Vec::new();
                for blk in blocks {
                    match blk {
                        PlanBlock::DropCap {
                            chapter,
                            y_baseline,
                            font_pt,
                            ..
                        } => {
                            let drop_x = if geom.is_rtl { x_left + w - 22.0 } else { x_left };
                            cap_boxes.push((
                                *chapter,
                                drop_x,
                                drop_x + 24.0,
                                *y_baseline - geom.leading_pt * 0.65,
                                *y_baseline + (*font_pt).max(geom.font_pt * 1.15),
                            ));
                        }
                        PlanBlock::ChapterBadge {
                            chapter,
                            y_baseline,
                            ..
                        } => {
                            let bx = if geom.is_rtl { x_left + w - 20.0 } else { x_left };
                            cap_boxes.push((
                                *chapter,
                                bx,
                                bx + 19.0,
                                *y_baseline - 3.5,
                                *y_baseline + 12.5,
                            ));
                        }
                        _ => {}
                    }
                }
                for blk in blocks {
                    if let PlanBlock::ProseLine {
                        x_off,
                        width_pt,
                        y_pt,
                        ..
                    } = blk
                    {
                        let lx0 = x_left + *x_off;
                        let lx1 = lx0 + *width_pt;
                        for &(ch, cx0, cx1, cy0, cy1) in &cap_boxes {
                            if *y_pt >= cy0 && *y_pt <= cy1 && lx0 < cx1 - 0.5 && lx1 > cx0 + 0.5 {
                                violations.push(OracleViolation::CapProseOverlap {
                                    folio: pg.folio_1based,
                                    chapter: ch,
                                    prose_y_x10: (*y_pt * 10.0).round() as i64,
                                });
                            }
                        }
                    }
                }

                for blk in blocks {
                    let min_y = blk.min_y_pt();
                    if min_y + 1.5 < geom.y_min() {
                        violations.push(OracleViolation::BottomMarginOverflow {
                            folio: pg.folio_1based,
                            min_y_x10: (min_y * 10.0).round() as i64,
                            y_min_x10: (geom.y_min() * 10.0).round() as i64,
                        });
                    }
                    match blk {
                        PlanBlock::DropCap {
                            chapter,
                            y_baseline,
                            starts_at_verse_1,
                            ..
                        } => {
                            if !starts_at_verse_1 {
                                violations.push(OracleViolation::InvalidMidChapterDropCap {
                                    folio: pg.folio_1based,
                                    chapter: *chapter,
                                });
                            }
                            if !*has_prose || *y_baseline + 1.5 < geom.y_min() {
                                violations.push(OracleViolation::OrphanDropCap {
                                    folio: pg.folio_1based,
                                    chapter: *chapter,
                                });
                            }
                        }
                        PlanBlock::ChapterBadge {
                            chapter,
                            y_baseline,
                            starts_at_verse_1,
                            ..
                        } => {
                            if !starts_at_verse_1 {
                                violations.push(OracleViolation::InvalidMidChapterDropCap {
                                    folio: pg.folio_1based,
                                    chapter: *chapter,
                                });
                            }
                            if !*has_prose || *y_baseline + 1.5 < geom.y_min() {
                                violations.push(OracleViolation::OrphanDropCap {
                                    folio: pg.folio_1based,
                                    chapter: *chapter,
                                });
                            }
                        }
                        _ => {}
                    }
                }
            }
            PlannedPageKind::PaddingBlank { role, .. } => {
                let valid = match role {
                    SideRole::Maternal => pg.folio_1based % 2 == 0,
                    SideRole::Vehicular => pg.folio_1based % 2 == 1,
                    SideRole::Mono => pg.folio_1based % 2 == 0,
                };
                if !valid {
                    violations.push(OracleViolation::DiglossicParityMismatch {
                        folio: pg.folio_1based,
                        role: match role {
                            SideRole::Maternal => "PaddingBlankMaternal",
                            SideRole::Vehicular => "PaddingBlankVehicular",
                            SideRole::Mono => "PaddingBlankMono",
                        },
                    });
                }
            }
            PlannedPageKind::NotesBack { .. } => {
                if pg.folio_1based % 2 != 0 {
                    violations.push(OracleViolation::DiglossicParityMismatch {
                        folio: pg.folio_1based,
                        role: "NotesBack",
                    });
                }
            }
            PlannedPageKind::FrontmatterToc {
                span_start_idx,
                span_end_idx,
                show_guarda,
                two_cols,
                row_h,
                ..
            } => {
                let n_rows = span_end_idx.saturating_sub(*span_start_idx);
                if n_rows > 0 {
                    let rows_in_col = if *two_cols { n_rows.div_ceil(2) } else { n_rows };
                    let guarda_drop = if *show_guarda { 82.0 } else { 0.0 };
                    let last_row_y = plan.geom.y_top()
                        - guarda_drop
                        - (rows_in_col.saturating_sub(1) as f64) * *row_h;
                    if last_row_y + 1.5 < plan.geom.y_min() {
                        violations.push(OracleViolation::BottomMarginOverflow {
                            folio: pg.folio_1based,
                            min_y_x10: (last_row_y * 10.0).round() as i64,
                            y_min_x10: (plan.geom.y_min() * 10.0).round() as i64,
                        });
                    }
                }
            }
            _ => {}
        }
    }

    if plan.impose_4n {
        let sheets = plan.pages.len().div_ceil(4);
        let max_creep_pt = crate::evangelios_v2::evangelios_4n_inward_creep_pt(sheets.saturating_sub(1));
        if plan.geom.inner_margin_pt <= max_creep_pt {
            violations.push(OracleViolation::CreepExceedsInnerMargin {
                max_creep_x10: (max_creep_pt * 10.0).round() as i64,
                inner_margin_x10: (plan.geom.inner_margin_pt * 10.0).round() as i64,
            });
        }
    }
    if let Some(min_free) = diglossic_min_free_ratio_milli
        && min_free < 350
    {
        violations.push(OracleViolation::DiglossicFreeAirBelowFloor {
            min_free_milli: min_free,
        });
    }

    let pdf_pages = audit_pdf_streams_and_pages(pdf_bytes, &mut violations);
    if plan.impose_4n && pdf_pages > 32 {
        violations.push(OracleViolation::Booklet4NExceededSheets {
            logical_pages: pdf_pages * 2,
        });
    }

    if violations.is_empty() {
        Ok(OracleReport {
            logical_pages: plan.pages.len(),
            pdf_pages,
            notdef_count,
            diglossic_min_free_ratio_milli,
        })
    } else {
        Err(violations)
    }
}

fn find_subslice(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from + needle.len() > haystack.len() {
        return None;
    }
    haystack[from..].windows(needle.len()).position(|w| w == needle).map(|i| from + i)
}

fn contains_dashed_operator(bytes: &[u8]) -> bool {
    find_subslice(bytes, b"[2 3] 0 d", 0).is_some()
        || find_subslice(bytes, b"] 0 d", 0).is_some()
}

fn scan_content_stream_text(
    text: &str,
    stream_idx: usize,
    violations: &mut Vec<OracleViolation>,
    used_sym_xobjs: &mut Vec<String>,
) {
    if text.contains("/CIDInit") || text.contains("begincmap") {
        return;
    }
    let has_text_ops = text.contains("BT") && (text.contains("Tj") || text.contains("TJ"));
    if has_text_ops && text.contains("<0000>") {
        violations.push(OracleViolation::LiteralNotdefCidInStream {
            page_idx: stream_idx,
        });
    }
    let tokens: Vec<&str> = text.split_whitespace().collect();
    for (i, &tok) in tokens.iter().enumerate() {
        if (tok == "g" || tok == "G")
            && let Some(prev) = i.checked_sub(1).and_then(|k| tokens.get(k))
            && let Ok(val) = prev.parse::<f64>()
        {
            let is_binary = (val - 0.0).abs() <= 1e-4 || (val - 1.0).abs() <= 1e-4;
            if !is_binary {
                violations.push(OracleViolation::NonBinaryGray {
                    page_idx: stream_idx,
                    detail: format!("{prev} {tok}"),
                });
            }
        } else if tok == "Tr"
            && let Some(prev) = i.checked_sub(1).and_then(|k| tokens.get(k))
            && let Ok(mode) = prev.parse::<i64>()
            && mode != 0
        {
            violations.push(OracleViolation::FauxItalicOrBold {
                page_idx: stream_idx,
                detail: format!("{prev} Tr"),
            });
        } else if tok == "Tm"
            && i >= 6
            && let (Ok(b), Ok(c)) = (tokens[i - 5].parse::<f64>(), tokens[i - 4].parse::<f64>())
            && (b.abs() > 1e-4 || c.abs() > 1e-4)
        {
            violations.push(OracleViolation::FauxItalicOrBold {
                page_idx: stream_idx,
                detail: format!("Tm shear ({b}, {c})"),
            });
        } else if tok == "Do"
            && let Some(prev) = i.checked_sub(1).and_then(|k| tokens.get(k))
            && let Some(sym_name) = prev.strip_prefix('/')
            && !used_sym_xobjs.iter().any(|s| s == sym_name)
        {
            used_sym_xobjs.push(sym_name.to_string());
        }
    }
}

fn audit_pdf_streams_and_pages(pdf_bytes: &[u8], violations: &mut Vec<OracleViolation>) -> usize {
    if !pdf_bytes.starts_with(b"%PDF-") || find_subslice(pdf_bytes, b"%%EOF", pdf_bytes.len().saturating_sub(1024)).is_none() {
        violations.push(OracleViolation::MalformedPdf("Missing %PDF- header or %%EOF trailer".to_string()));
        return 0;
    }
    if find_subslice(pdf_bytes, b"/Outlines ", 0).is_none() {
        violations.push(OracleViolation::MissingOutlineOrFormXObject {
            detail: "Catalog missing /Outlines".to_string(),
        });
    }
    let mut page_count = 0usize;
    let mut pos = 0usize;
    while let Some(idx) = find_subslice(pdf_bytes, b"/Type /Page", pos) {
        let next = pdf_bytes.get(idx + 11).copied();
        if next != Some(b's') {
            page_count += 1;
        }
        pos = idx + 11;
    }
    if page_count == 0 {
        violations.push(OracleViolation::MalformedPdf("Zero /Type /Page objects found".to_string()));
    }
    let mut xobj_defs = 0usize;
    let mut xp = 0usize;
    while let Some(idx) = find_subslice(pdf_bytes, b"/Subtype /Form", xp) {
        xobj_defs += 1;
        xp = idx + 14;
    }
    let mut used_xobjs: Vec<String> = Vec::new();
    let mut stream_idx = 0usize;
    let mut s_pos = 0usize;
    while let Some(start) = find_subslice(pdf_bytes, b"stream", s_pos) {
        let mut body_start = start + 6;
        if pdf_bytes.get(body_start) == Some(&b'\r') {
            body_start += 1;
        }
        if pdf_bytes.get(body_start) == Some(&b'\n') {
            body_start += 1;
            if let Some(end) = find_subslice(pdf_bytes, b"endstream", body_start) {
                stream_idx += 1;
                let slice = &pdf_bytes[body_start..end];
                if contains_dashed_operator(slice) {
                    violations.push(OracleViolation::DashedLineOperator { page_idx: stream_idx });
                }
                if let Ok(raw_text) = std::str::from_utf8(slice) {
                    scan_content_stream_text(raw_text, stream_idx, violations, &mut used_xobjs);
                } else if slice.starts_with(&[0x78]) {
                    let mut dec = flate2::read::ZlibDecoder::new(slice);
                    let mut out = Vec::new();
                    if dec.read_to_end(&mut out).is_ok() {
                        if contains_dashed_operator(&out) {
                            violations.push(OracleViolation::DashedLineOperator { page_idx: stream_idx });
                        }
                        if let Ok(dec_text) = std::str::from_utf8(&out) {
                            scan_content_stream_text(dec_text, stream_idx, violations, &mut used_xobjs);
                        }
                    }
                }
                s_pos = end + 9;
                continue;
            }
        }
        s_pos = start + 6;
    }
    for nm in &used_xobjs {
        let key = format!("/{nm} ");
        if find_subslice(pdf_bytes, key.as_bytes(), 0).is_none() || xobj_defs == 0 {
            violations.push(OracleViolation::MissingOutlineOrFormXObject {
                detail: format!("Missing Form XObject definition or resource for /{nm}"),
            });
        }
    }
    page_count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::edition_render_spec::EditionRenderSpec;
    use crate::evangelios_v2::layout::{ActiveFontSlot, EncounterInput, EncounterVerseInput, LayoutGeometry};
    use crate::evangelios_v2::plan::build_document_plan;
    use crate::evangelios_v2::script_and_sea::ActiveMarksMode;
    use crate::evangelios_v2::{GuardaFrontmatterText, render_manual};

    static TEST_TTF: &[u8] = include_bytes!("../../../../web/assets/fonts/CharisSIL-Regular.ttf");

    fn sample_request_mrk02_mid_chapter() -> EvangeliosManualRequest<'static> {
        let mut verses = Vec::new();
        for v in 21..=35u16 {
            verses.push(EncounterVerseInput {
                chapter: 1,
                verse: v,
                text: "«¿Quién puede perdonar pecados sino solo Dios?» Decía mientras enseñaba a la multitud junto al mar.".to_string(),
                is_anchor: v == 25,
            });
        }
        let enc = EncounterInput {
            encounter_id: "mrk-02".to_string(),
            book: "MRK".to_string(),
            encounter_in_book: 2,
            station: 2,
            annual_week: 1,
            annual_primary: false,
            pair_sub: None,
            symbol_id: "sym-boat-net".to_string(),
            range_label: "1:21–2:12".to_string(),
            echo_label: "Salmo 103:3".to_string(),
            echo_text: "El que perdona todas tus iniquidades.".to_string(),
            verses,
        };
        EvangeliosManualRequest {
            lang_code: "es".to_string(),
            book_code: "MRK".to_string(),
            book_title: "Marcos".to_string(),
            range_subtitle: "1:21 – 2:12".to_string(),
            is_portion: false,
            portion_label: String::new(),
            spec: EditionRenderSpec::from_edition_id(17),
            primary_font_bytes: TEST_TTF,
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
            encounters: vec![enc],
            vehicular_encounters: None,
            vehicular_lang_code: None,
        }
    }

    #[test]
    fn test_oracle_passes_clean_mrk02_and_blocks_mid_chapter_dropcap() {
        let req = sample_request_mrk02_mid_chapter();
        let out = render_manual(&req).expect("clean mrk-02 must pass integrated oracle");
        assert!(out.total_pages >= 3);

        // Construir plan limpio y mutarlo con 4 violaciones para probar el rechazo del oráculo.
        let slots = [ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).unwrap()];
        let geom = LayoutGeometry {
            page_w_pt: 595.28,
            page_h_pt: 841.89,
            inner_margin_pt: 44.0,
            outer_margin_pt: 32.0,
            top_margin_pt: 44.0,
            bottom_margin_pt: 44.0,
            diglossic_bottom_air_pt: 0.0,
            font_pt: 11.5,
            leading_pt: 16.0,
            binding_is_rtl: false,
            is_rtl: false,
            script: "Latn",
            eastern_arabic_digits: false,
        };
        let mut plan = build_document_plan(
            &req,
            &req.encounters,
            None,
            geom,
            595.28,
            841.89,
            None,
            None,
            &slots,
            false,
            true,
        )
        .unwrap();

        // Inyectar mutaciones negativas:
        if let PlannedPageKind::Cover { book_title, sub_raw } = &mut plan.pages[0].kind {
            *book_title = "MRK".to_string();
            *sub_raw = "es · 1–18".to_string();
        }
        plan.pages.push(crate::evangelios_v2::plan::PlannedPage {
            folio_1based: 99,
            kind: PlannedPageKind::EncounterBody {
                encounter_id: "bad".to_string(),
                role: SideRole::Mono,
                geom,
                font_idx: 0,
                has_prose: false,
                blocks: vec![
                    PlanBlock::DropCap {
                        chapter: 1,
                        y_baseline: 700.0,
                        font_pt: 23.0,
                        hang_punct: None,
                        starts_at_verse_1: false,
                    },
                    PlanBlock::ClosingMarks {
                        y_pt: 10.0,
                        marks_mode: ActiveMarksMode::Ltr,
                    },
                ],
            },
        });
        let errs = audit_document_plan(&plan, &req, &out.pdf_bytes, 1)
            .expect_err("mutated plan must fail oracle");
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::RawOsisOrLanguageLeakInCover { .. })));
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::InvalidFolioSequence { .. })));
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::SoloClosingMarks { .. })));
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::InvalidMidChapterDropCap { .. })));
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::BottomMarginOverflow { .. })));
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::OrphanDropCap { .. })));
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::MissingGlyphsNotdef { .. })));

        // H31/H32/H42/D-E07: Sello numérico mudo pasa mientras palabras o rangos anidados fallan.
        assert!(!has_raw_osis_or_leak("18% · 5/24 · 1:1 – 6:12", "nay"));
        assert!(has_raw_osis_or_leak("1:1-20 – 4:21–5:20", "es"));
        assert!(has_raw_osis_or_leak("Porción 5/24", "nay"));
        assert!(has_raw_osis_or_leak("Portion 5/24", "nay"));

        // H136 / H147b: AABB CapProseOverlap + SoloHeadWithoutProse + stream checks (0.25 G / <0000> / Tr / Tm / >64p 4N).
        let mut overlap_plan = build_document_plan(
            &req,
            &req.encounters,
            None,
            geom,
            595.28,
            841.89,
            None,
            None,
            &slots,
            true,
            false,
        )
        .unwrap();
        overlap_plan.pages.push(crate::evangelios_v2::plan::PlannedPage {
            folio_1based: overlap_plan.pages.len() + 1,
            kind: PlannedPageKind::EncounterBody {
                encounter_id: "ov".to_string(),
                role: SideRole::Mono,
                geom,
                font_idx: 0,
                has_prose: true,
                blocks: vec![
                    PlanBlock::DropCap {
                        chapter: 2,
                        y_baseline: 700.0,
                        font_pt: 23.0,
                        hang_punct: None,
                        starts_at_verse_1: true,
                    },
                    PlanBlock::ProseLine {
                        segments: vec![],
                        x_off: 0.0,
                        width_pt: 500.0,
                        y_pt: 706.0,
                        has_anchor: false,
                    },
                ],
            },
        });
        while overlap_plan.pages.len() <= 64 {
            overlap_plan.pages.push(crate::evangelios_v2::plan::PlannedPage {
                folio_1based: overlap_plan.pages.len() + 1,
                kind: PlannedPageKind::PaddingBlank {
                    role: SideRole::Mono,
                    geom,
                    font_idx: 0,
                },
            });
        }
        let mut stream_errs = Vec::new();
        let mut sym_tmp = Vec::new();
        scan_content_stream_text("0.25 G BT /F1 11 Tf 1 0.2 0 1 0 0 Tm 1 Tr [<0000>] TJ ET", 1, &mut stream_errs, &mut sym_tmp);
        assert!(stream_errs.iter().any(|e| matches!(e, OracleViolation::NonBinaryGray { .. })));
        assert!(stream_errs.iter().any(|e| matches!(e, OracleViolation::LiteralNotdefCidInStream { .. })));
        assert!(stream_errs.iter().any(|e| matches!(e, OracleViolation::FauxItalicOrBold { .. })));
        let errs2 = audit_document_plan(&overlap_plan, &req, &out.pdf_bytes, 0).unwrap_err();
        assert!(errs2.iter().any(|e| matches!(e, OracleViolation::CapProseOverlap { chapter: 2, .. })));
        assert!(errs2.iter().any(|e| matches!(e, OracleViolation::Booklet4NExceededSheets { .. })));
    }

    #[test]
    fn test_oracle_rtl_mirror_and_typed_padding_blank_parity() {
        let mut req = sample_request_mrk02_mid_chapter();
        req.lang_code = "ar".to_string();
        req.guarda.is_rtl = true;
        let slots = [ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).unwrap()];
        let geom_rtl = LayoutGeometry {
            page_w_pt: 595.28,
            page_h_pt: 841.89,
            inner_margin_pt: 44.0,
            outer_margin_pt: 32.0,
            top_margin_pt: 44.0,
            bottom_margin_pt: 44.0,
            diglossic_bottom_air_pt: 0.0,
            font_pt: 11.5,
            leading_pt: 16.0,
            binding_is_rtl: true,
            is_rtl: true,
            script: "Arab",
            eastern_arabic_digits: false,
        };
        assert_eq!(geom_rtl.content_x(3), 32.0);
        assert_eq!(geom_rtl.content_x(4), 44.0);
        let mut plan = build_document_plan(
            &req,
            &req.encounters,
            None,
            geom_rtl,
            595.28,
            841.89,
            None,
            None,
            &slots,
            false,
            false,
        )
        .unwrap();
        // PaddingBlank(Mono) en folio par (ej. TOC de 2 páginas) seguido de EncounterBody en folio impar debe pasar paridad.
        let mono_pad = crate::evangelios_v2::plan::PlannedPage {
            folio_1based: plan.pages.len() + 1,
            kind: PlannedPageKind::PaddingBlank {
                role: SideRole::Mono,
                geom: geom_rtl,
                font_idx: 0,
            },
        };
        if mono_pad.folio_1based % 2 == 0 {
            plan.pages.push(mono_pad);
            let out = render_manual(&req).unwrap();
            assert!(audit_document_plan(&plan, &req, &out.pdf_bytes, 0).is_ok());
        } else {
            plan.pages.push(mono_pad);
            let out = render_manual(&req).unwrap();
            let err = audit_document_plan(&plan, &req, &out.pdf_bytes, 0).unwrap_err();
            assert!(err.iter().any(|e| matches!(e, OracleViolation::DiglossicParityMismatch { role: "PaddingBlankMono", .. })));
        }
    }

    #[test]
    fn test_oracle_rejects_over_32_pdf_pages_in_4n_and_reports_vehicular_free_ratio() {
        let mut req = sample_request_mrk02_mid_chapter();
        req.spec = EditionRenderSpec::from_edition_id(18).with_evangelios_options(false, false, false);
        req.vehicular_encounters = Some(req.encounters.clone());
        req.vehicular_lang_code = Some("en".to_string());
        req.vehicular_font_bytes = Some(TEST_TTF);
        let out = render_manual(&req).expect("diglossic sample");

        let slots = [ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).unwrap()];
        let geom = LayoutGeometry {
            page_w_pt: 595.28,
            page_h_pt: 841.89,
            inner_margin_pt: 44.0,
            outer_margin_pt: 32.0,
            top_margin_pt: 44.0,
            bottom_margin_pt: 44.0,
            diglossic_bottom_air_pt: 0.0,
            font_pt: 11.5,
            leading_pt: 16.0,
            binding_is_rtl: false,
            is_rtl: false,
            script: "Latn",
            eastern_arabic_digits: false,
        };
        let plan_dig = build_document_plan(
            &req,
            &req.encounters,
            req.vehicular_encounters.as_deref(),
            geom,
            595.28,
            841.89,
            Some(0),
            None,
            &slots,
            false,
            true,
        )
        .unwrap();
        let rep = audit_document_plan(&plan_dig, &req, &out.pdf_bytes, 0).expect("clean dig report");
        assert!(rep.diglossic_min_free_ratio_milli.is_some());

        // Simular PDF > 32 páginas reales bajo plan 4N con <= 64 páginas lógicas
        let dummy_stream = crate::streaming_pdf_serializer::zlib_compress_bytes(b"q Q\n").unwrap();
        let compressed_33 = vec![dummy_stream; 33];
        let refs_33 = vec![Vec::new(); 33];
        let pdf_33 = crate::streaming_pdf_serializer::assemble_single_fontfile2_pdf_with_outlines(
            841.89,
            595.28,
            420.94,
            595.28,
            &[],
            &[],
            &refs_33,
            &compressed_33,
            &[("Test".to_string(), 0)],
        );

        let req_4n = EvangeliosManualRequest {
            spec: EditionRenderSpec::from_edition_id(17).with_evangelios_options(true, false, false),
            ..sample_request_mrk02_mid_chapter()
        };
        let mut small_4n = build_document_plan(
            &req_4n,
            &req_4n.encounters,
            None,
            geom,
            841.89,
            595.28,
            None,
            None,
            &slots,
            true,
            false,
        )
        .unwrap();
        assert!(small_4n.pages.len() <= 64);
        small_4n.impose_4n = true;
        let errs = audit_document_plan(&small_4n, &req_4n, &pdf_33, 0).unwrap_err();
        assert!(errs.iter().any(|e| matches!(e, OracleViolation::Booklet4NExceededSheets { .. })));
    }

    #[test]
    fn test_oracle_rejects_below_35pct_free_air_allows_hyphen_titles_and_checks_ar_en_binding() {
        assert!(!has_raw_osis_or_leak("Evangelio-Según-San-Marcos", "es"));
        assert!(!has_raw_osis_or_leak("Surselvan-Romansh-2026-Edición", "roh"));
        assert!(has_raw_osis_or_leak("1:1-5 2:1-5 3:1-5", "es"));

        let mut req = sample_request_mrk02_mid_chapter();
        req.spec = EditionRenderSpec::from_edition_id(18).with_evangelios_options(false, false, false);
        req.vehicular_encounters = Some(req.encounters.clone());
        req.vehicular_lang_code = Some("en".to_string());
        req.vehicular_font_bytes = Some(TEST_TTF);
        let out = render_manual(&req).expect("diglossic sample");

        let slots = [ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).unwrap()];
        let geom = LayoutGeometry {
            page_w_pt: 595.28,
            page_h_pt: 841.89,
            inner_margin_pt: 44.0,
            outer_margin_pt: 32.0,
            top_margin_pt: 44.0,
            bottom_margin_pt: 44.0,
            diglossic_bottom_air_pt: 0.0,
            font_pt: 11.5,
            leading_pt: 16.0,
            binding_is_rtl: false,
            is_rtl: false,
            script: "Latn",
            eastern_arabic_digits: false,
        };
        let mut plan_low = build_document_plan(
            &req,
            &req.encounters,
            req.vehicular_encounters.as_deref(),
            geom,
            595.28,
            841.89,
            Some(0),
            None,
            &slots,
            false,
            true,
        )
        .unwrap();
        // Compactar artificialmente la página vehicular debajo del piso del 35% de aire libre (`y_min` + 10 pt).
        for pg in &mut plan_low.pages {
            if let PlannedPageKind::EncounterBody { role: SideRole::Vehicular, blocks, .. } = &mut pg.kind {
                blocks.push(PlanBlock::ClosingMarks {
                    y_pt: geom.y_min() + 10.0,
                    marks_mode: crate::evangelios_v2::script_and_sea::ActiveMarksMode::Ltr,
                });
            }
        }
        let errs = audit_document_plan(&plan_low, &req, &out.pdf_bytes, 0).unwrap_err();
        assert!(
            errs.iter().any(|e| matches!(e, OracleViolation::DiglossicFreeAirBelowFloor { min_free_milli } if *min_free_milli < 350)),
            "Expected DiglossicFreeAirBelowFloor, got {:?}",
            errs
        );

        // `ar|en` mixto: página impar vehicular LTR debe conservar `binding_is_rtl: true` igual que `plan.is_rtl`.
        let geom_ar = LayoutGeometry {
            binding_is_rtl: true,
            is_rtl: true,
            script: "Arab",
            ..geom
        };
        let mut plan_ar_en = build_document_plan(
            &req,
            &req.encounters,
            req.vehicular_encounters.as_deref(),
            geom_ar,
            595.28,
            841.89,
            Some(0),
            None,
            &slots,
            false,
            true,
        )
        .unwrap();
        assert!(plan_ar_en.is_rtl);
        assert!(plan_ar_en.pages.iter().any(|pg| matches!(
            pg.kind,
            PlannedPageKind::EncounterBody { role: SideRole::Vehicular, geom: vg, .. }
            if vg.binding_is_rtl && !vg.is_rtl
        )));
        for pg in &mut plan_ar_en.pages {
            if let PlannedPageKind::EncounterBody { role: SideRole::Vehicular, geom: vg, .. } = &mut pg.kind {
                vg.binding_is_rtl = false;
            }
        }
        let ar_errs = audit_document_plan(&plan_ar_en, &req, &out.pdf_bytes, 0).unwrap_err();
        assert!(ar_errs.iter().any(|e| matches!(e, OracleViolation::DiglossicParityMismatch { role: "RtlMirrorX", .. })));
    }
}
