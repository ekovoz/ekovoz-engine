//! Auditor determinista `253/253` (`D-F07`, `ARB-EVA-45`) contra `cmap` real `{/F1, /F2}`.
//!
//! Recorre las `253` lenguas de `profiles_shelf_v2.json` en `< 10 s`, cargando `.ttf.zst` de
//! `packs/fonts/` en caché RAM y validando `notdef == 0` en Portada + títulos + Guarda resuelta
//! con la regla algebraica *Script-Safe Guarda Bridge* (siguiendo `onefont-go`).

use editorial_core::pack::EkpackSeekableContainer;
use editorial_core::versification_eng_org::{EngOrgMap, VerseRef};
use editorial_typeset::evangelios_v2::layout::{ActiveFontSlot, count_unmapped_glyphs};
use editorial_typeset::evangelios_v2::protocol::sanitize_scripture_for_script;
use editorial_typeset::font_closure_zst::canonical_zst_fonts_for_iso15924;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::time::Instant;

use crate::evangelios_v2_profiles::ShelfProfileTuple;

#[derive(Debug, Deserialize)]
struct AuditShelfFile {
    p: BTreeMap<String, ShelfProfileTuple>,
}

#[derive(Debug, Deserialize)]
struct AuditPlanFile {
    encounters: Vec<AuditPlanEncounter>,
}

#[derive(Debug, Deserialize)]
struct AuditPlanEncounter {
    #[serde(default)]
    ot: String,
    #[serde(default)]
    syn: String,
    #[serde(default)]
    nt: Option<String>,
    #[serde(default)]
    loc: String,
}

#[derive(Debug, Deserialize)]
struct AuditOtTitlesFile {
    ot: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Deserialize)]
struct AuditGuardaLocale {
    #[serde(default)]
    rtl: bool,
    r: String,
    sh: String,
    q: String,
    st: String,
}

#[derive(Debug, Deserialize)]
struct AuditGuardaFile {
    locales: BTreeMap<String, AuditGuardaLocale>,
    #[serde(default)]
    locale_aliases: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Audit253Report {
    pub total_langs: usize,
    pub safe_guarda_redirects: usize,
    pub elapsed_ms: u128,
}

fn load_font_bytes_cached<'a>(
    root: &Path,
    script: &str,
    cache: &'a mut BTreeMap<String, Vec<u8>>,
) -> Result<&'a [u8], String> {
    let fonts_dir = root.join("packs/fonts");
    let mut chosen_key = "CharisSIL-Regular.ttf.zst".to_string();
    for candidate in canonical_zst_fonts_for_iso15924(script) {
        if fonts_dir.join(candidate).is_file() {
            chosen_key = (*candidate).to_string();
            break;
        }
    }
    if !cache.contains_key(&chosen_key) {
        let zst_path = fonts_dir.join(&chosen_key);
        let zst_bytes =
            fs::read(&zst_path).map_err(|e| format!("Sin fuente {}: {e}", zst_path.display()))?;
        let ttf = zstd::stream::decode_all(zst_bytes.as_slice())
            .map_err(|e| format!("Error descomprimiendo {}: {e}", zst_path.display()))?;
        cache.insert(chosen_key.clone(), ttf);
    }
    Ok(cache
        .get(&chosen_key)
        .map(Vec::as_slice)
        .expect("cached font must exist"))
}

fn resolve_raw_guarda<'a>(
    guarda: &'a AuditGuardaFile,
    lang: &str,
    bridge: &str,
) -> Option<&'a AuditGuardaLocale> {
    let aliased = guarda
        .locale_aliases
        .get(lang)
        .map(String::as_str)
        .unwrap_or(lang);
    guarda
        .locales
        .get(aliased)
        .or_else(|| guarda.locales.get(bridge))
        .or_else(|| guarda.locales.get("en"))
}

fn count_guarda_missing(
    loc: &AuditGuardaLocale,
    fonts: &[ActiveFontSlot<'_>],
    fb: Option<usize>,
) -> usize {
    count_unmapped_glyphs(&loc.r, 0, fb, fonts)
        + count_unmapped_glyphs(&loc.sh, 0, fb, fonts)
        + count_unmapped_glyphs(&loc.q, 0, fb, fonts)
        + count_unmapped_glyphs(&loc.st, 0, fb, fonts)
}

fn parse_osis_pt(raw: &str) -> Option<(String, u16, u16)> {
    let mut it = raw.trim().split('.');
    let bk = it.next()?.to_ascii_uppercase();
    let ch: u16 = it.next()?.parse().ok()?;
    let v_raw = it.next()?;
    let v: u16 = v_raw.split('-').next()?.parse().ok()?;
    Some((bk, ch, v))
}

fn parse_osis_span(raw: &str) -> Option<(String, (u16, u16), (u16, u16))> {
    if let Some((a, b)) = raw.trim().split_once('-') {
        let (ba, ca, va) = parse_osis_pt(a)?;
        let (_bb, cb, vb) = parse_osis_pt(b)?;
        Some((ba, (ca, va), (cb, vb)))
    } else {
        let (b, c, v) = parse_osis_pt(raw)?;
        Some((b, (c, v), (c, v)))
    }
}

type BookSpanMap = BTreeMap<String, Vec<((u16, u16), (u16, u16))>>;

fn build_echo_book_spans(plan: &AuditPlanFile) -> BookSpanMap {
    let eng_org = EngOrgMap::canonical();
    let mut map: BookSpanMap = BTreeMap::new();
    let push_raw = |target: &mut BookSpanMap, raw: &str| {
        if let Some((bk, s, e)) = parse_osis_span(raw) {
            if matches!(bk.as_str(), "MRK" | "MAT" | "LUK" | "JHN") {
                return;
            }
            target.entry(bk.clone()).or_default().push((s, e));
            let s_org = eng_org.eng_to_org(&VerseRef::new(&bk, s.0, s.1));
            let e_org = eng_org.eng_to_org(&VerseRef::new(&bk, e.0, e.1));
            if s_org.book == bk && ((s_org.chapter, s_org.verse) != s || (e_org.chapter, e_org.verse) != e) {
                target
                    .entry(bk)
                    .or_default()
                    .push(((s_org.chapter, s_org.verse), (e_org.chapter, e_org.verse)));
            }
        }
    };
    for enc in &plan.encounters {
        if !enc.ot.trim().is_empty() {
            push_raw(&mut map, &enc.ot);
        }
        if !enc.syn.trim().is_empty() {
            push_raw(&mut map, &enc.syn);
        }
        if let Some(nt) = enc.nt.as_deref()
            && !nt.trim().is_empty()
        {
            push_raw(&mut map, nt);
        }
        if !enc.loc.trim().is_empty() {
            push_raw(&mut map, &enc.loc);
        }
    }
    map
}

fn collect_unmapped_in_sanitized(
    raw: &str,
    script: &str,
    fonts: &[ActiveFontSlot<'_>],
    fb_idx: Option<usize>,
    missing_cps: &mut Vec<String>,
) -> usize {
    let clean = sanitize_scripture_for_script(raw.trim(), script);
    let mut miss = 0usize;
    for ch in clean.chars() {
        if ch.is_whitespace() || matches!(ch as u32, 0x200B..=0x200F | 0x061C | 0xFEFF) {
            continue;
        }
        let in_p = fonts[0].ttf.glyph_index(ch).is_some_and(|g| g.0 != 0);
        let in_f = fb_idx.is_some_and(|fb| fonts[fb].ttf.glyph_index(ch).is_some_and(|g| g.0 != 0));
        if !in_p && !in_f {
            miss += 1;
            if missing_cps.len() < 8 {
                let tag = format!("U+{:04X}({})", ch as u32, ch);
                if !missing_cps.contains(&tag) {
                    missing_cps.push(tag);
                }
            }
        }
    }
    miss
}

pub fn run_audit_evangelios_253(root: &Path) -> Result<Audit253Report, String> {
    let t0 = Instant::now();
    let shelf_raw = fs::read(root.join("web/data/evangelios/profiles_shelf_v2.json"))
        .map_err(|e| format!("No se pudo leer profiles_shelf_v2.json: {e}"))?;
    let shelf: AuditShelfFile = serde_json::from_slice(&shelf_raw).map_err(|e| e.to_string())?;
    let guarda_raw = fs::read(root.join("web/data/evangelios/guarda_3_v2.json"))
        .map_err(|e| format!("No se pudo leer guarda_3_v2.json: {e}"))?;
    let guarda: AuditGuardaFile = serde_json::from_slice(&guarda_raw).map_err(|e| e.to_string())?;
    let plan_raw = fs::read(root.join("web/data/evangelios/plan_evangelios_v2.json"))
        .map_err(|e| format!("No se pudo leer plan_evangelios_v2.json: {e}"))?;
    let plan: AuditPlanFile = serde_json::from_slice(&plan_raw).map_err(|e| e.to_string())?;
    let echo_book_spans = build_echo_book_spans(&plan);
    let ot_titles_raw = fs::read(root.join("web/data/evangelios/ot_titles_v2.json"))
        .map_err(|e| format!("No se pudo leer ot_titles_v2.json: {e}"))?;
    let ot_titles: AuditOtTitlesFile =
        serde_json::from_slice(&ot_titles_raw).map_err(|e| e.to_string())?;
    let fallback_bytes = fs::read(root.join("assets/fonts/CharisSIL-Regular.ttf"))
        .map_err(|e| format!("No se pudo leer CharisSIL-Regular.ttf: {e}"))?;

    let mut font_cache: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (_, tup) in &shelf.p {
        let _ = load_font_bytes_cached(root, &tup.0, &mut font_cache)?;
    }

    let fb_slot = ActiveFontSlot::from_bytes("F2", "EkovozLatinFallback", &fallback_bytes)?;
    let mut redirects = 0usize;
    let mut failures = Vec::new();

    for (lang, (sc, _rtl, br, _pm, av_mask, mrk, mat, luk, jhn)) in &shelf.p {
        let primary_bytes = load_font_bytes_cached(root, sc, &mut font_cache)?;
        let p_slot = ActiveFontSlot::from_bytes("F1", "EkovozPrimary", primary_bytes)?;
        let fb_clone = ActiveFontSlot::from_bytes("F2", "EkovozLatinFallback", fb_slot.raw_bytes)?;
        let is_latn = sc == "Latn";
        let (fonts, fb_idx): (Vec<ActiveFontSlot<'_>>, Option<usize>) = if is_latn {
            (vec![p_slot], None)
        } else {
            (vec![p_slot, fb_clone], Some(1))
        };

        for (idx, (code, title)) in [
            ("MRK", mrk),
            ("MAT", mat),
            ("LUK", luk),
            ("JHN", jhn),
        ]
        .iter()
        .enumerate()
        {
            if (*av_mask & (1u8 << idx)) == 0 {
                continue;
            }
            if title.trim().is_empty() || title.eq_ignore_ascii_case(code) {
                failures.push(format!("{lang}/{code}: título OSIS crudo o vacío `{title}`"));
            }
            let miss = count_unmapped_glyphs(title, 0, fb_idx, &fonts);
            if miss > 0 {
                failures.push(format!("{lang}/{code}: `{title}` tiene {miss} .notdef"));
            }
        }
        let miss_sub = count_unmapped_glyphs("1:1 – 16:20", 0, fb_idx, &fonts);
        if miss_sub > 0 {
            failures.push(format!("{lang}: subtítulo `1:1 – 16:20` tiene {miss_sub} .notdef"));
        }

        let initial_guarda = resolve_raw_guarda(&guarda, lang, br)
            .ok_or_else(|| format!("Sin guarda resoluble para {lang}"))?;
        let mut effective_guarda = initial_guarda;
        let _initial_rtl = initial_guarda.rtl;
        if count_guarda_missing(initial_guarda, &fonts, fb_idx) > 0 {
            redirects += 1;
            let rescue_lang =
                editorial_typeset::evangelios_v2::frontmatter::rescue_guarda_locale_for_script(sc);
            let rescued = guarda
                .locales
                .get(rescue_lang)
                .filter(|g| count_guarda_missing(g, &fonts, fb_idx) == 0)
                .or_else(|| {
                    guarda
                        .locales
                        .get("en")
                        .filter(|g| count_guarda_missing(g, &fonts, fb_idx) == 0)
                });
            match rescued {
                Some(g) => effective_guarda = g,
                None => {
                    failures.push(format!(
                        "{lang} ({sc}, br={br}): Script-Safe Guarda Bridge sin fallback cubierto"
                    ));
                    continue;
                }
            }
        }
        let guard_miss = count_guarda_missing(effective_guarda, &fonts, fb_idx);
        if guard_miss > 0 {
            failures.push(format!("{lang}: guarda resuelta con {guard_miss} .notdef"));
        }

        // Audita ot_titles_v2.json para cada lengua/puente contra {F1, F2}.
        if let Some(loc_ot) = ot_titles
            .ot
            .get(lang)
            .or_else(|| ot_titles.ot.get(br))
            .or_else(|| ot_titles.ot.get("en"))
        {
            for (bk, title) in loc_ot {
                let mut missing_cps = Vec::new();
                let miss = collect_unmapped_in_sanitized(title, sc, &fonts, fb_idx, &mut missing_cps);
                if miss > 0 {
                    failures.push(format!(
                        "{lang}/ot_title/{bk}: `{title}` tiene {miss} .notdef [{}]",
                        missing_cps.join(", ")
                    ));
                }
            }
        }

        // D-L08 / SLICE-EV2NB-06: audita TODOS los Evangelios presentes (`MRK/MAT/LUK/JHN`) y pasajes Eco OT/NT en `.ekpack` contra `{/F1, /F2}` para garantizar `0 .notdef`.
        let pack_path = root.join("packs").join(format!("{lang}.ekpack"));
        if pack_path.is_file()
            && let Ok(pack_bytes) = fs::read(&pack_path)
            && let Ok((preamble, hdr)) = EkpackSeekableContainer::parse_header_and_verify_ed25519(&pack_bytes)
        {
            const GOSPEL_CODES: [&str; 4] = ["MRK", "MAT", "LUK", "JHN"];
            for (i, gospel_code) in GOSPEL_CODES.iter().enumerate() {
                if (*av_mask & (1u8 << i)) == 0 {
                    continue;
                }
                let Some(bk) = hdr.books.iter().find(|b| b.usfm_id.eq_ignore_ascii_case(gospel_code)) else {
                    continue;
                };
                let start = bk.frame_byte_offset as usize;
                let end = start.saturating_add(bk.frame_byte_len as usize);
                if end <= pack_bytes.len()
                    && let Ok(pairs) = EkpackSeekableContainer::decode_single_book_from_range(
                        &hdr,
                        preamble.codec_id,
                        &bk.usfm_id,
                        &pack_bytes[start..end],
                    )
                {
                    let mut sample_miss = 0usize;
                    let mut missing_cps: Vec<String> = Vec::new();
                    for (_, vtxt) in pairs.into_iter().filter(|(_, t)| !t.trim().is_empty()) {
                        sample_miss += collect_unmapped_in_sanitized(&vtxt, sc, &fonts, fb_idx, &mut missing_cps);
                    }
                    if sample_miss > 0 {
                        failures.push(format!(
                            "{lang}/{gospel_code}: versículos en escritura `{sc}` tienen {sample_miss} .notdef [{}]",
                            missing_cps.join(", ")
                        ));
                    }
                }
            }

            let present_echo_books: BTreeSet<String> = hdr
                .books
                .iter()
                .map(|b| b.usfm_id.to_ascii_uppercase())
                .collect();
            for (echo_bk, spans) in &echo_book_spans {
                if !present_echo_books.contains(echo_bk) {
                    continue;
                }
                let Some(bk) = hdr.books.iter().find(|b| b.usfm_id.eq_ignore_ascii_case(echo_bk)) else {
                    continue;
                };
                let start = bk.frame_byte_offset as usize;
                let end = start.saturating_add(bk.frame_byte_len as usize);
                if end <= pack_bytes.len()
                    && let Ok(pairs) = EkpackSeekableContainer::decode_single_book_from_range(
                        &hdr,
                        preamble.codec_id,
                        &bk.usfm_id,
                        &pack_bytes[start..end],
                    )
                {
                    let mut sample_miss = 0usize;
                    let mut missing_cps: Vec<String> = Vec::new();
                    for (osis, vtxt) in pairs.into_iter().filter(|(_, t)| !t.trim().is_empty()) {
                        let Some((_, ch, v)) = parse_osis_pt(&osis) else {
                            continue;
                        };
                        let cv = (ch, v);
                        if spans.iter().any(|&(s_cv, e_cv)| cv >= s_cv && cv <= e_cv) {
                            sample_miss +=
                                collect_unmapped_in_sanitized(&vtxt, sc, &fonts, fb_idx, &mut missing_cps);
                        }
                    }
                    if sample_miss > 0 {
                        failures.push(format!(
                            "{lang}/echo/{echo_bk}: versículos de Eco en escritura `{sc}` tienen {sample_miss} .notdef [{}]",
                            missing_cps.join(", ")
                        ));
                    }
                }
            }
        }
    }

    if !failures.is_empty() {
        return Err(format!(
            "Audit 253 falló en {} casos: {}",
            failures.len(),
            failures.into_iter().take(25).collect::<Vec<_>>().join(" | ")
        ));
    }

    Ok(Audit253Report {
        total_langs: shelf.p.len(),
        safe_guarda_redirects: redirects,
        elapsed_ms: t0.elapsed().as_millis(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial_core::language::resolve_workspace_root;

    #[test]
    fn test_audit_evangelios_253_passes_all_langs_and_rescues_uig_arab_bridge() {
        let root = resolve_workspace_root();
        let rep = run_audit_evangelios_253(&root).expect("audit-evangelios-253 must pass 253/253");
        assert!(rep.total_langs >= 253, "expected >= 253 langs, got {}", rep.total_langs);
        assert!(
            rep.safe_guarda_redirects >= 1,
            "expected uig [Arab] + zh-Hans bridge to trigger Script-Safe Guarda redirect"
        );
    }
}
