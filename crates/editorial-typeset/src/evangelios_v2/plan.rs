//! Planificador `Layout IR` en Pasada 1 para Evangelios V2 (`SLICE-EV2D-05..07`, `ARB-EVA-38`).
//!
//! Separa 100% la planificación espacial, paginación `D31`, sincronización diglósica `[mat[i], veh[i]]`,
//! páginas de relleno foliadas y desborde automático de TOC (`+2`) respecto a la emisión PDF en Pasada 2.

use crate::evangelios_v2::layout::{
    ActiveFontSlot, EncounterInput, LayoutGeometry,
};
use crate::evangelios_v2::prose_runs::ProseSegment;
use crate::evangelios_v2::script_and_sea::{
    ActiveMarksMode, detect_script_uax24, is_rtl_script,
    resolve_bcp47_script_override, uses_eastern_arabic_digits,
};
use crate::evangelios_v2::{EncounterSpan, EvangeliosManualRequest, compute_chronological_pair_subs};
use std::collections::BTreeMap;

pub use crate::evangelios_v2::encounter_layout::plan_encounter_side;

const TOC_MIN_ROW_HEIGHT_PT: f64 = 13.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideRole {
    Mono,
    Maternal,
    Vehicular,
}

#[derive(Debug, Clone)]
pub enum PlanBlock {
    EncounterHeader {
        symbol_id: String,
        station: u8,
        title_label: String,
        marker_label: String,
        y_top: f64,
    },
    EchoBlock {
        header_line: Option<String>,
        lines: Vec<String>,
        bar_top: f64,
        bar_bot: f64,
        text_y_start: f64,
        lead_pt: f64,
        font_pt: f64,
    },
    DropCap {
        chapter: u16,
        y_baseline: f64,
        font_pt: f64,
        hang_punct: Option<char>,
        starts_at_verse_1: bool,
    },
    ChapterBadge {
        chapter: u16,
        y_baseline: f64,
        font_pt: f64,
        starts_at_verse_1: bool,
    },
    AnchorRule {
        y_pt: f64,
    },
    ProseLine {
        segments: Vec<ProseSegment>,
        x_off: f64,
        width_pt: f64,
        y_pt: f64,
        has_anchor: bool,
    },
    ClosingMarks {
        y_pt: f64,
        marks_mode: ActiveMarksMode,
    },
}

impl PlanBlock {
    pub fn min_y_pt(&self) -> f64 {
        match self {
            Self::EncounterHeader { y_top, .. } => y_top - 28.0,
            Self::EchoBlock { bar_bot, .. } => *bar_bot,
            Self::DropCap { y_baseline, .. } => *y_baseline,
            Self::ChapterBadge { y_baseline, .. } => *y_baseline - 3.5,
            Self::AnchorRule { y_pt } => *y_pt,
            Self::ProseLine { y_pt, .. } => *y_pt,
            Self::ClosingMarks { y_pt, .. } => *y_pt,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SidePagePlan {
    pub blocks: Vec<PlanBlock>,
    pub has_prose: bool,
    pub num_marker: String,
}

#[derive(Debug, Clone)]
pub enum PlannedPageKind {
    Cover {
        book_title: String,
        sub_raw: String,
    },
    FrontmatterToc {
        span_start_idx: usize,
        span_end_idx: usize,
        show_guarda: bool,
        two_cols: bool,
        row_h: f64,
        row_pt: f64,
    },
    DiglossicHomeBlank {
        geom: LayoutGeometry,
    },
    EncounterBody {
        encounter_id: String,
        role: SideRole,
        geom: LayoutGeometry,
        font_idx: usize,
        blocks: Vec<PlanBlock>,
        has_prose: bool,
    },
    PaddingBlank {
        role: SideRole,
        geom: LayoutGeometry,
        font_idx: usize,
    },
    NotesBack {
        encounter_id: String,
        num_marker: String,
        geom: LayoutGeometry,
        font_idx: usize,
    },
}

#[derive(Debug, Clone)]
pub struct PlannedPage {
    pub folio_1based: usize,
    pub kind: PlannedPageKind,
}

#[derive(Debug, Clone)]
pub struct DocumentPlan {
    pub physical_w_pt: f64,
    pub physical_h_pt: f64,
    pub impose_4n: bool,
    pub is_diglossic: bool,
    pub is_rtl: bool,
    pub primary_script: &'static str,
    pub book_title: String,
    pub geom: LayoutGeometry,
    pub pages: Vec<PlannedPage>,
    pub spans: Vec<EncounterSpan>,
    pub pair_subs: BTreeMap<String, u8>,
}

pub fn compute_toc_slices(enc_count: usize, geom: LayoutGeometry) -> Vec<(usize, usize, bool, f64, f64)> {
    if enc_count == 0 {
        return vec![(0, 0, false, 18.0, 10.5)];
    }
    let min_row_h = if geom.font_pt >= 12.5 {
        16.0
    } else {
        TOC_MIN_ROW_HEIGHT_PT
    };
    let two_cols = enc_count > 18;
    let guard_top_used = 104.0;
    let avail_p1 = ((geom.y_top() - guard_top_used) - (geom.y_min() + 18.0)).max(80.0);
    let rows_needed = if two_cols { enc_count.div_ceil(2) } else { enc_count };
    let row_h_single = avail_p1 / (rows_needed.max(1) as f64);

    if row_h_single >= min_row_h {
        let row_h = row_h_single.clamp(min_row_h, 22.0);
        let row_pt = if two_cols { 9.5 } else { 10.5 };
        return vec![(0, enc_count, two_cols, row_h, row_pt)];
    }

    let cols_mult = if two_cols { 2 } else { 1 };
    let max_rows_p1 = (avail_p1 / min_row_h).floor().max(4.0) as usize;
    let p1_items = (max_rows_p1 * cols_mult).min(enc_count);
    let rem = enc_count.saturating_sub(p1_items);
    let avail_p2 = (geom.y_top() - (geom.y_min() + 18.0)).max(120.0);
    let p2_two_cols = rem > 18 || two_cols;
    let p2_rows = if p2_two_cols { rem.div_ceil(2) } else { rem }.max(1);
    let row_h_p2 = (avail_p2 / (p2_rows as f64)).clamp(min_row_h, 22.0);
    let row_pt_p2 = if p2_two_cols { 9.5 } else { 10.5 };
    let row_pt_p1 = if two_cols { 9.5 } else { 10.5 };

    if rem == 0 {
        vec![(0, enc_count, two_cols, min_row_h, row_pt_p1)]
    } else {
        vec![
            (0, p1_items, two_cols, min_row_h, row_pt_p1),
            (p1_items, enc_count, p2_two_cols, row_h_p2, row_pt_p2),
        ]
    }
}

#[allow(clippy::too_many_arguments)]
pub fn build_document_plan<'a>(
    req: &EvangeliosManualRequest<'a>,
    encounters: &[EncounterInput],
    vehicular_encounters: Option<&[EncounterInput]>,
    geom: LayoutGeometry,
    physical_w_pt: f64,
    physical_h_pt: f64,
    vehicular_font: Option<usize>,
    fallback_font: Option<usize>,
    fonts: &[ActiveFontSlot<'a>],
    impose_4n: bool,
    emit_notes_back_if_odd: bool,
) -> Result<DocumentPlan, String> {
    if encounters.is_empty() {
        return Err(format!("Manual {}/{} sin encuentros", req.lang_code, req.book_code));
    }
    let is_diglossic = req.spec.edition_id == 18 && vehicular_encounters.is_some();
    let veh_lang_str = req.vehicular_lang_code.as_deref().unwrap_or("");
    let veh_geom_opt = vehicular_encounters.map(|ve| {
        let raw_v_sc = detect_script_uax24(
            &ve.iter()
                .flat_map(|e| e.verses.iter().take(2).map(|v| v.text.as_str()))
                .take(12)
                .collect::<Vec<_>>()
                .join(" "),
        );
        let v_sc = resolve_bcp47_script_override(veh_lang_str, raw_v_sc);
        geom.for_vehicular_side(
            v_sc,
            is_rtl_script(v_sc),
            uses_eastern_arabic_digits(veh_lang_str),
        )
    });
    let pair_subs = compute_chronological_pair_subs(&req.encounters);

    let toc_slices = compute_toc_slices(encounters.len(), geom);
    let mut pages: Vec<PlannedPage> = Vec::with_capacity(encounters.len() * 3 + 6);
    let mut folio = 1usize;

    pages.push(PlannedPage {
        folio_1based: folio,
        kind: PlannedPageKind::Cover {
            book_title: req.book_title.clone(),
            sub_raw: if req.is_portion && !req.portion_label.trim().is_empty() {
                format!("{} · {}", req.portion_label, req.range_subtitle)
            } else {
                req.range_subtitle.clone()
            },
        },
    });
    folio += 1;

    for (ti, &(s_idx, e_idx, two_cols, row_h, row_pt)) in toc_slices.iter().enumerate() {
        pages.push(PlannedPage {
            folio_1based: folio,
            kind: PlannedPageKind::FrontmatterToc {
                span_start_idx: s_idx,
                span_end_idx: e_idx,
                show_guarda: ti == 0,
                two_cols,
                row_h,
                row_pt,
            },
        });
        folio += 1;
    }

    if is_diglossic && folio % 2 == 1 {
        pages.push(PlannedPage {
            folio_1based: folio,
            kind: PlannedPageKind::DiglossicHomeBlank { geom },
        });
        folio += 1;
    } else if !is_diglossic && folio % 2 == 0 {
        pages.push(PlannedPage {
            folio_1based: folio,
            kind: PlannedPageKind::PaddingBlank {
                role: SideRole::Mono,
                geom,
                font_idx: 0,
            },
        });
        folio += 1;
    }

    let veh_by_id: BTreeMap<&str, &EncounterInput> = vehicular_encounters
        .map(|vl| vl.iter().map(|e| (e.encounter_id.as_str(), e)).collect())
        .unwrap_or_default();
    let mut spans = Vec::with_capacity(encounters.len());
    for enc in encounters {
        let enc_start = folio;
        let pair_sub = *pair_subs.get(&enc.encounter_id).unwrap_or(&1);
        let mat_side = plan_encounter_side(enc, &req.book_title, pair_sub, geom, fonts, 0, fallback_font);
        let veh_enc_opt = if is_diglossic {
            veh_by_id
                .get(enc.encounter_id.as_str())
                .copied()
                .filter(|ve| !ve.verses.is_empty())
        } else {
            None
        };

        if let Some(veh_enc) = veh_enc_opt
            && let Some(veh_geom) = veh_geom_opt
        {
            let v_font = vehicular_font.unwrap_or(0);
            let veh_side = plan_encounter_side(veh_enc, "", pair_sub, veh_geom, fonts, v_font, fallback_font);
            let pair_cnt = mat_side.len().max(veh_side.len());
            for pi in 0..pair_cnt {
                if let Some(mp) = mat_side.get(pi) {
                    pages.push(PlannedPage {
                        folio_1based: folio,
                        kind: PlannedPageKind::EncounterBody {
                            encounter_id: enc.encounter_id.clone(),
                            role: SideRole::Maternal,
                            geom,
                            font_idx: 0,
                            blocks: mp.blocks.clone(),
                            has_prose: mp.has_prose,
                        },
                    });
                } else {
                    pages.push(PlannedPage {
                        folio_1based: folio,
                        kind: PlannedPageKind::PaddingBlank {
                            role: SideRole::Maternal,
                            geom,
                            font_idx: 0,
                        },
                    });
                }
                folio += 1;

                if let Some(vp) = veh_side.get(pi) {
                    pages.push(PlannedPage {
                        folio_1based: folio,
                        kind: PlannedPageKind::EncounterBody {
                            encounter_id: veh_enc.encounter_id.clone(),
                            role: SideRole::Vehicular,
                            geom: veh_geom,
                            font_idx: v_font,
                            blocks: vp.blocks.clone(),
                            has_prose: vp.has_prose,
                        },
                    });
                } else {
                    pages.push(PlannedPage {
                        folio_1based: folio,
                        kind: PlannedPageKind::PaddingBlank {
                            role: SideRole::Vehicular,
                            geom: veh_geom,
                            font_idx: v_font,
                        },
                    });
                }
                folio += 1;
            }
        } else if is_diglossic {
            let veh_geom = veh_geom_opt.unwrap_or(geom);
            let v_font = vehicular_font.unwrap_or(0);
            for mp in mat_side {
                pages.push(PlannedPage {
                    folio_1based: folio,
                    kind: PlannedPageKind::EncounterBody {
                        encounter_id: enc.encounter_id.clone(),
                        role: SideRole::Maternal,
                        geom,
                        font_idx: 0,
                        blocks: mp.blocks,
                        has_prose: mp.has_prose,
                    },
                });
                folio += 1;
                pages.push(PlannedPage {
                    folio_1based: folio,
                    kind: PlannedPageKind::PaddingBlank {
                        role: SideRole::Vehicular,
                        geom: veh_geom,
                        font_idx: v_font,
                    },
                });
                folio += 1;
            }
        } else {
            let last_marker = mat_side
                .last()
                .map(|p| p.num_marker.clone())
                .unwrap_or_else(|| enc.range_label.clone());
            for mp in mat_side {
                pages.push(PlannedPage {
                    folio_1based: folio,
                    kind: PlannedPageKind::EncounterBody {
                        encounter_id: enc.encounter_id.clone(),
                        role: SideRole::Mono,
                        geom,
                        font_idx: 0,
                        blocks: mp.blocks,
                        has_prose: mp.has_prose,
                    },
                });
                folio += 1;
            }
            if emit_notes_back_if_odd && folio % 2 == 0 {
                pages.push(PlannedPage {
                    folio_1based: folio,
                    kind: PlannedPageKind::NotesBack {
                        encounter_id: enc.encounter_id.clone(),
                        num_marker: last_marker,
                        geom,
                        font_idx: 0,
                    },
                });
                folio += 1;
            }
        }

        spans.push(EncounterSpan {
            encounter_id: enc.encounter_id.clone(),
            range_label: enc.range_label.clone(),
            start_page: enc_start,
            end_page: folio - 1,
        });
    }

    Ok(DocumentPlan {
        physical_w_pt,
        physical_h_pt,
        impose_4n,
        is_diglossic,
        is_rtl: geom.is_rtl,
        primary_script: geom.script,
        book_title: req.book_title.clone(),
        geom,
        pages,
        spans,
        pair_subs,
    })
}

#[allow(clippy::too_many_arguments)]
pub fn estimate_encounter_logical_pages<'a>(
    enc: &EncounterInput,
    veh_enc: Option<&EncounterInput>,
    book_title: &str,
    pair_sub: u8,
    geom: LayoutGeometry,
    veh_geom_opt: Option<LayoutGeometry>,
    fonts: &[ActiveFontSlot<'a>],
    vehicular_font: Option<usize>,
    fallback_font: Option<usize>,
    is_diglossic: bool,
    emit_notes_back_if_odd: bool,
) -> usize {
    let mp = plan_encounter_side(enc, book_title, pair_sub, geom, fonts, 0, fallback_font);
    if let (Some(ve), Some(vg)) = (veh_enc, veh_geom_opt) {
        let vp = plan_encounter_side(ve, "", pair_sub, vg, fonts, vehicular_font.unwrap_or(0), fallback_font);
        mp.len().max(vp.len()) * 2
    } else if is_diglossic {
        mp.len() * 2
    } else {
        mp.len() + usize::from(emit_notes_back_if_odd && mp.len() % 2 == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evangelios_v2::GuardaFrontmatterText;
    use crate::evangelios_v2::layout::EncounterVerseInput;
    use crate::edition_render_spec::EditionRenderSpec;

    static TEST_TTF: &[u8] = include_bytes!("../../../../web/assets/fonts/CharisSIL-Regular.ttf");

    fn test_geom(booklet: bool) -> LayoutGeometry {
        LayoutGeometry {
            page_w_pt: if booklet { 421.0 } else { 595.28 },
            page_h_pt: if booklet { 595.28 } else { 841.89 },
            inner_margin_pt: 38.0,
            outer_margin_pt: 28.0,
            top_margin_pt: 44.0,
            bottom_margin_pt: if booklet { 32.0 } else { 44.0 },
            diglossic_bottom_air_pt: 0.0,
            font_pt: 11.5,
            leading_pt: 16.0,
            binding_is_rtl: false,
            is_rtl: false,
            script: "Latn",
            eastern_arabic_digits: false,
        }
    }

    #[test]
    fn test_plan_d31_migrates_4_to_5_line_paragraph_and_zero_solo_closing() {
        let slot = ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).expect("ttf");
        let fonts = [slot];
        let mut verses = Vec::new();
        for i in 1..=26u16 {
            verses.push(EncounterVerseInput {
                chapter: 1,
                verse: i,
                text: "En el principio Dios envio su palabra con misericordia verdad y justicia sobre todas las familias de la tierra.".to_string(),
                is_anchor: i == 5,
            });
        }
        let enc = EncounterInput {
            encounter_id: "mrk-01".to_string(),
            book: "MRK".to_string(),
            encounter_in_book: 1,
            station: 1,
            annual_week: 1,
            annual_primary: true,
            pair_sub: None,
            symbol_id: "sym-boat-net".to_string(),
            range_label: "1:1-26".to_string(),
            echo_label: "Isaias 40:3".to_string(),
            echo_text: "Voz que clama en el desierto preparad el camino.".to_string(),
            verses,
        };
        let geom = test_geom(true);
        let side = plan_encounter_side(&enc, "Marcos", 1, geom, &fonts, 0, None);
        assert!(side.len() >= 2);
        for pg in &side {
            for blk in &pg.blocks {
                assert!(
                    blk.min_y_pt() >= geom.y_min() - 0.1,
                    "Block overflow min_y={} < y_min={}",
                    blk.min_y_pt(),
                    geom.y_min()
                );
            }
            let has_close = pg.blocks.iter().any(|b| matches!(b, PlanBlock::ClosingMarks { .. }));
            if has_close {
                assert!(pg.has_prose, "soloClosing must NEVER happen");
            }
        }
    }

    #[test]
    fn test_plan_diglossic_interleave_strict_folios_and_padded_parity() {
        let slot = ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).expect("ttf");
        let fonts = [slot];
        let mut long_verses = Vec::new();
        let mut short_verses = Vec::new();
        for i in 1..=22u16 {
            long_verses.push(EncounterVerseInput {
                chapter: 1,
                verse: i,
                text: "Palabra muy extensa en lengua materna para forzar dos paginas completas sin desbordar margen alguno.".to_string(),
                is_anchor: i == 1,
            });
        }
        for i in 1..=4u16 {
            short_verses.push(EncounterVerseInput {
                chapter: 1,
                verse: i,
                text: "Texto breve vehicular.".to_string(),
                is_anchor: i == 1,
            });
        }
        let enc_m = EncounterInput {
            encounter_id: "mrk-01".to_string(),
            book: "MRK".to_string(),
            encounter_in_book: 1,
            station: 1,
            annual_week: 1,
            annual_primary: true,
            pair_sub: None,
            symbol_id: "sym-boat-net".to_string(),
            range_label: "1:1-22".to_string(),
            echo_label: "Isaias 40:3".to_string(),
            echo_text: "Voz en el desierto.".to_string(),
            verses: long_verses,
        };
        let enc_v = EncounterInput { verses: short_verses, ..enc_m.clone() };
        let req = EvangeliosManualRequest {
            lang_code: "stp".to_string(),
            book_code: "MRK".to_string(),
            book_title: "Marcos".to_string(),
            range_subtitle: "1:1 – 1:22".to_string(),
            is_portion: false,
            portion_label: String::new(),
            spec: EditionRenderSpec::from_edition_id(18),
            primary_font_bytes: TEST_TTF,
            fallback_latin_font_bytes: None,
            vehicular_font_bytes: Some(TEST_TTF),
            guarda: GuardaFrontmatterText {
                step_label: "?".to_string(),
                retell: "Recontar".to_string(),
                shine: "Brilla".to_string(),
                question: "Pregunta".to_string(),
                step: "Paso".to_string(),
                is_rtl: false,
            },
            encounters: vec![enc_m.clone()],
            vehicular_encounters: Some(vec![enc_v.clone()]),
            vehicular_lang_code: Some("es".to_string()),
        };
        let plan = build_document_plan(
            &req,
            &[enc_m],
            Some(&[enc_v]),
            test_geom(true),
            841.89,
            595.28,
            Some(0),
            None,
            &fonts,
            true,
            false,
        )
        .expect("plan");

        for (i, pg) in plan.pages.iter().enumerate() {
            assert_eq!(pg.folio_1based, i + 1);
            match &pg.kind {
                PlannedPageKind::EncounterBody { role: SideRole::Maternal, .. } => {
                    assert_eq!(pg.folio_1based % 2, 0, "Maternal must land on EVEN page");
                }
                PlannedPageKind::EncounterBody { role: SideRole::Vehicular, .. }
                | PlannedPageKind::PaddingBlank { role: SideRole::Vehicular, .. } => {
                    assert_eq!(pg.folio_1based % 2, 1, "Vehicular and Vehicular PaddingBlank must land on ODD page");
                }
                PlannedPageKind::PaddingBlank { role: SideRole::Maternal, .. } => {
                    assert_eq!(pg.folio_1based % 2, 0, "Maternal PaddingBlank must land on EVEN page");
                }
                _ => {}
            }
        }
    }

    #[test]
    fn test_plan_toc_overflow_luk_in_4n() {
        let mut g = test_geom(true);
        g.page_h_pt = 420.0;
        g.font_pt = 13.0;
        let slices = compute_toc_slices(32, g);
        assert_eq!(slices.len(), 2, "LUK 32 in compact 13pt 4N must overflow to 2 TOC pages");
        assert_eq!(slices[0].0, 0);
        assert_eq!(slices[1].1, 32);

        let slot = ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).expect("ttf");
        let fonts = [slot];
        let mut encs = Vec::with_capacity(32);
        for i in 1..=32u16 {
            encs.push(EncounterInput {
                encounter_id: format!("luk-{i:02}"),
                book: "LUK".to_string(),
                encounter_in_book: i,
                station: ((i - 1) % 4 + 1) as u8,
                annual_week: i,
                annual_primary: true,
                pair_sub: None,
                symbol_id: "sym-lamp-road".to_string(),
                range_label: format!("{i}:1-4"),
                echo_label: String::new(),
                echo_text: String::new(),
                verses: vec![EncounterVerseInput {
                    chapter: i,
                    verse: 1,
                    text: "Muchos han intentado narrar en orden las cosas cumplidas entre nosotros.".to_string(),
                    is_anchor: true,
                }],
            });
        }
        let req = EvangeliosManualRequest {
            lang_code: "es".to_string(),
            book_code: "LUK".to_string(),
            book_title: "Lucas".to_string(),
            range_subtitle: "1:1 – 24:53".to_string(),
            is_portion: false,
            portion_label: String::new(),
            spec: EditionRenderSpec::from_edition_id(17).with_evangelios_options(false, false, true),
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
            encounters: encs.clone(),
            vehicular_encounters: None,
            vehicular_lang_code: None,
        };
        let plan = build_document_plan(
            &req,
            &encs,
            None,
            g,
            421.0,
            420.0,
            None,
            None,
            &fonts,
            false,
            false,
        )
        .expect("luk 32 plan");
        assert!(matches!(
            plan.pages.get(3).map(|p| &p.kind),
            Some(PlannedPageKind::PaddingBlank { role: SideRole::Mono, .. })
        ));
        assert_eq!(plan.spans[0].start_page, 5, "Encounter 1 MUST start on ODD folio 5 after 2-page TOC");
    }

    #[test]
    fn test_plan_d31_chapter_badge_single_line_indent_and_widows_three() {
        let slot = ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).expect("ttf");
        let fonts = [slot];
        let mut verses = Vec::new();
        for v in 1..=6u16 {
            verses.push(EncounterVerseInput {
                chapter: 1,
                verse: v,
                text: "Palabra abundante para extender el bloque continuo en multiples lineas limpias dentro de la caja editorial.".to_string(),
                is_anchor: false,
            });
        }
        let enc = EncounterInput {
            encounter_id: "mrk-01".to_string(),
            book: "MRK".to_string(),
            encounter_in_book: 1,
            station: 1,
            annual_week: 1,
            annual_primary: true,
            pair_sub: None,
            symbol_id: "sym-boat-net".to_string(),
            range_label: "1:1-6".to_string(),
            echo_label: String::new(),
            echo_text: String::new(),
            verses,
        };
        let mut geom_complex = test_geom(true);
        geom_complex.script = "Deva";
        let side = plan_encounter_side(&enc, "", 1, geom_complex, &fonts, 0, None);
        let prose_lines: Vec<(f64, f64)> = side
            .iter()
            .flat_map(|p| p.blocks.iter())
            .filter_map(|b| match b {
                PlanBlock::ProseLine { x_off, width_pt, .. } => Some((*x_off, *width_pt)),
                _ => None,
            })
            .collect();
        assert!(prose_lines.len() >= 3);
        assert!(prose_lines[0].0 > 20.0, "Line 0 under ChapterBadge must indent");
        assert_eq!(prose_lines[1].0, 0.0, "Line 1 under ChapterBadge must NOT indent");
    }

    #[test]
    fn test_h136_post_flush_dropcap_indents_first_two_lines_and_h149_rewrap_degraded_badge() {
        let slot = ActiveFontSlot::from_bytes("F1", "Test", TEST_TTF).expect("ttf");
        let fonts = [slot];
        // Capítulo 1 ocupa casi toda la página 1, forzando flush de Capítulo 2 en nueva página (`cap_page_idx`).
        let mut verses = Vec::new();
        for v in 1..=14u16 {
            verses.push(EncounterVerseInput {
                chapter: 1,
                verse: v,
                text: "En aquel tiempo enseñaba Jesús a la multitud junto al mar con parábolas claras y vivas.".to_string(),
                is_anchor: false,
            });
        }
        for v in 1..=8u16 {
            verses.push(EncounterVerseInput {
                chapter: 2,
                verse: v,
                text: if v == 1 {
                    "«Verdaderamente cuando volvió a Capernaúm se oyó en toda la casa que estaba allí con muchos.".to_string()
                } else {
                    "Y reunió a muchos junto a la puerta para anunciarles la palabra del reino sin reserva.".to_string()
                },
                is_anchor: false,
            });
        }
        let enc = EncounterInput {
            encounter_id: "mrk-h136".to_string(),
            book: "MRK".to_string(),
            encounter_in_book: 1,
            station: 1,
            annual_week: 1,
            annual_primary: true,
            pair_sub: Some(1),
            symbol_id: "sym-boat-net".to_string(),
            range_label: "1:1-2:8".to_string(),
            echo_label: String::new(),
            echo_text: String::new(),
            verses,
        };
        let geom = test_geom(true);
        let side = plan_encounter_side(&enc, "Marcos", 1, geom, &fonts, 0, None);
        assert!(side.len() >= 2, "Debe flushear capítulo 2 a segunda página");
        assert!(side.iter().all(|p| p.has_prose), "Zero páginas SoloHeadWithoutProse");

        // Verificar que la página que contiene DropCap(chapter: 2) indenta sus primeras 2 ProseLine (`H136`).
        let page_with_ch2 = side
            .iter()
            .find(|p| p.blocks.iter().any(|b| matches!(b, PlanBlock::DropCap { chapter: 2, .. } | PlanBlock::ChapterBadge { chapter: 2, .. })))
            .expect("Debe existir página con capítulo 2");
        let ch2_pos = page_with_ch2
            .blocks
            .iter()
            .position(|b| matches!(b, PlanBlock::DropCap { chapter: 2, .. } | PlanBlock::ChapterBadge { chapter: 2, .. }))
            .unwrap();
        let after_ch2_lines: Vec<f64> = page_with_ch2.blocks[ch2_pos + 1..]
            .iter()
            .filter_map(|b| match b {
                PlanBlock::ProseLine { x_off, .. } => Some(*x_off),
                _ => None,
            })
            .collect();
        assert!(after_ch2_lines.len() >= 2);
        assert!(after_ch2_lines[0] > 20.0, "H136: línea 0 tras DropCap en nueva página DEBE indentar");
        if matches!(page_with_ch2.blocks[ch2_pos], PlanBlock::DropCap { .. }) {
            assert!(after_ch2_lines[1] > 20.0, "H136: línea 1 tras DropCap en nueva página DEBE indentar");
        }
    }
}
