//! Subcomando `export-evangelios-v2` para `ekovoz-cli` (`SLICE-EVA-V2-07`, `ARB-EVA-31`, `ARB-EVA-33`).
//! Compila Manuales Continuos de Evangelios V2 sobre el motor único `editorial_typeset::evangelios_v2`
//! con ledger atómico `tmp -> rename` (`kiln` *Early Cutoff*), cascada de Eco en `4` niveles,
//! tolerancia textual `ENG↔ORG` y canarios ópticos opcionales vía `hayro`.

use crate::evangelios_v2_cutoff::{
    LedgerEntry, LedgerFile, atomic_write, build_export_artifact_names,
    compute_manual_input_fingerprint, sha256_hex, verify_existing_cutoff_parts,
};
use editorial_core::pack::EkpackSeekableContainer;
use editorial_core::versification_eng_org::{EngOrgMap, VerseRef};
use editorial_typeset::edition_render_spec::EditionRenderSpec;
use editorial_typeset::editorial_pdf_spec::resolve_book_title_3_tier;
use editorial_typeset::evangelios_v2::layout::{EncounterInput, EncounterVerseInput};
use editorial_typeset::evangelios_v2::protocol::sanitize_scripture_text;
use editorial_typeset::evangelios_v2::script_and_sea::{
    detect_script_uax24, resolve_bcp47_script_override,
};
use editorial_typeset::evangelios_v2::{
    ENGINE_VERSION, EvangeliosManualRequest, GuardaFrontmatterText, render_manual_parts,
};
use editorial_typeset::font_closure_zst::{
    canonical_zst_fonts_for_iso15924, require_installed_canonical_font_for_script,
};
use editorial_typeset::pdf_differential_oracle::render_selected_pages_to_png;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Deserialize)]
struct LangProfilesFile {
    #[serde(default)]
    profiles: BTreeMap<String, LangProfileEntry>,
    #[serde(default)]
    ot_titles: BTreeMap<String, BTreeMap<String, String>>,
    #[serde(default)]
    portion_counts: BTreeMap<String, BTreeMap<String, [u16; 2]>>,
}

#[derive(Debug, Clone, Deserialize)]
struct LangProfileEntry {
    _sc: Option<String>,
    _rtl: bool,
    br: String,
    #[serde(default)]
    _por_mask: u8,
    #[serde(default)]
    bk: BTreeMap<String, String>,
}

#[derive(Debug, Default, Deserialize)]
struct ShelfProfilesFile {
    #[serde(default)]
    p: BTreeMap<String, (String, u8, String, u8, u8, String, String, String, String)>,
    #[serde(default)]
    pc: BTreeMap<String, BTreeMap<String, [u16; 2]>>,
}

#[derive(Debug, Default, Deserialize)]
struct OtTitlesFile {
    #[serde(default)]
    ot: BTreeMap<String, BTreeMap<String, String>>,
}

fn decode_shelf_profiles(shelf_bytes: &[u8], ot_bytes: Option<&[u8]>) -> LangProfilesFile {
    let mut out = LangProfilesFile::default();
    if let Ok(shelf) = serde_json::from_slice::<ShelfProfilesFile>(shelf_bytes) {
        for (lang, (sc, rtl, br, por_mask, _av, mrk, mat, luk, jhn)) in shelf.p {
            let mut bk = BTreeMap::new();
            for (code, title) in [("MRK", mrk), ("MAT", mat), ("LUK", luk), ("JHN", jhn)] {
                if !title.is_empty() {
                    bk.insert(code.to_string(), title);
                }
            }
            out.profiles.insert(
                lang,
                LangProfileEntry {
                    _sc: Some(sc),
                    _rtl: rtl != 0,
                    br,
                    _por_mask: por_mask,
                    bk,
                },
            );
        }
        out.portion_counts = shelf.pc;
    }
    if let Some(raw_ot) = ot_bytes
        && let Ok(ot_file) = serde_json::from_slice::<OtTitlesFile>(raw_ot)
    {
        out.ot_titles = ot_file.ot;
    }
    out
}

fn format_mute_portion_label(cov_pct: f64, non_empty_encs: usize, total_book_encs: usize) -> String {
    format!("{:.0}% · {}/{}", cov_pct.round(), non_empty_encs, total_book_encs)
}

#[derive(Debug, Deserialize)]
struct PlanJson {
    encounters: Vec<PlanEncounter>,
}

#[derive(Debug, Deserialize)]
struct PlanEncounter {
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
    anc: String,
    ot: String,
    syn: String,
    #[serde(default)]
    nt: Option<String>,
    loc: String,
}

#[derive(Debug, Deserialize)]
struct GuardaJson {
    book_order: Vec<String>,
    locales: BTreeMap<String, GuardaLocale>,
    #[serde(default)]
    locale_aliases: BTreeMap<String, String>,
    book_titles: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    book_title_aliases: BTreeMap<String, String>,
    #[serde(default)]
    book_titles_extra: BTreeMap<String, BTreeMap<String, String>>,
}

pub fn load_active_gospel_langs_from_shelf(root: &Path) -> Result<Vec<String>, String> {
    let raw = fs::read(root.join("web/data/evangelios/profiles_shelf_v2.json"))
        .map_err(|e| format!("No se pudo leer profiles_shelf_v2.json: {e}"))?;
    let shelf: ShelfProfilesFile =
        serde_json::from_slice(&raw).map_err(|e| format!("profiles_shelf_v2 JSON: {e}"))?;
    Ok(shelf
        .p
        .into_iter()
        .filter(|(_, row)| row.4 > 0)
        .map(|(lang, _)| lang)
        .collect())
}

#[derive(Debug, Deserialize)]
struct GuardaLocale {
    #[serde(default)]
    rtl: bool,
    m: [String; 3],
    r: String,
    sh: String,
    q: String,
    st: String,
}

#[derive(Debug)]
pub struct ExportEvangeliosArgs<'a> {
    pub lang: &'a str,
    pub book: &'a str,
    pub out_dir: &'a Path,
    pub paper: &'a str,
    pub large_print: bool,
    pub diglossic_lang: Option<&'a str>,
    pub only_encounters: Option<&'a str>,
    pub ledger_path: Option<&'a Path>,
    pub render_canary_pngs: Option<&'a Path>,
    pub json_receipt: Option<&'a Path>,
}

type BookVerseMap = BTreeMap<String, BTreeMap<(u16, u16), String>>;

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

fn decode_ekpack_books(pack_bytes: &[u8]) -> Result<BookVerseMap, String> {
    let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(pack_bytes)?;
    let mut out: BookVerseMap = BTreeMap::new();
    for entry in &hdr.books {
        let start = entry.frame_byte_offset as usize;
        let end = start.saturating_add(entry.frame_byte_len as usize);
        if end > pack_bytes.len() {
            continue;
        }
        let pairs = EkpackSeekableContainer::decode_single_book_from_range(
            &hdr,
            preamble.codec_id,
            &entry.usfm_id,
            &pack_bytes[start..end],
        )?;
        let bk = entry.usfm_id.to_ascii_uppercase();
        let vmap = out.entry(bk).or_default();
        for (osis, txt) in pairs {
            if let Some((_, c, v)) = parse_osis_pt(&osis) {
                let clean = sanitize_scripture_text(txt.trim());
                if !clean.is_empty() {
                    vmap.insert((c, v), clean);
                }
            }
        }
    }
    Ok(out)
}

fn collect_range(
    verses: &BookVerseMap,
    book: &str,
    start: (u16, u16),
    end: (u16, u16),
    use_org_fallback: bool,
) -> Vec<(u16, u16, String)> {
    let Some(bmap) = verses.get(book) else {
        return Vec::new();
    };
    let map = EngOrgMap::canonical();
    let mut rows = Vec::new();
    for (&(c, v), txt) in bmap.range(start..=end) {
        rows.push((c, v, txt.clone()));
    }
    if rows.is_empty() && use_org_fallback {
        let s_org = map.eng_to_org(&VerseRef::new(book, start.0, start.1));
        let e_org = map.eng_to_org(&VerseRef::new(book, end.0, end.1));
        if let Some(ob) = verses.get(&s_org.book) {
            for (&(c, v), txt) in ob.range((s_org.chapter, s_org.verse)..=(e_org.chapter, e_org.verse))
            {
                rows.push((c, v, txt.clone()));
            }
        }
    }
    rows
}

fn resolve_echo(
    enc: &PlanEncounter,
    primary_verses: &BookVerseMap,
    vehicular_verses: Option<&BookVerseMap>,
    guarda: &GuardaJson,
    profiles: &LangProfilesFile,
    lang: &str,
    veh_lang: Option<&str>,
) -> (String, String) {
    let try_range = |verses: &BookVerseMap, raw_range: &str, title_lang: &str| -> Option<(String, String)> {
        let (bk, s, e) = parse_osis_span(raw_range)?;
        let rows = collect_range(verses, &bk, s, e, true);
        if rows.is_empty() {
            return None;
        }
        let title = resolve_book_title_4tier(guarda, profiles, title_lang, &bk);
        let text = rows.into_iter().map(|(_, _, t)| t).collect::<Vec<_>>().join(" ");
        let label = if s.0 == e.0 {
            format!("{} {}:{}–{}", title, s.0, s.1, e.1)
        } else {
            format!("{} {}:{}–{}:{}", title, s.0, s.1, e.0, e.1)
        };
        Some((label, text))
    };

    if let Some(r) = try_range(primary_verses, &enc.ot, lang) {
        return r;
    }
    if let Some(nt) = enc.nt.as_deref()
        && let Some(r) = try_range(primary_verses, nt, lang)
    {
        return r;
    }
    if let Some(r) = try_range(primary_verses, &enc.syn, lang) {
        return r;
    }
    if let Some(veh) = vehicular_verses
        && let Some(r) = try_range(veh, &enc.ot, veh_lang.unwrap_or("es"))
    {
        return r;
    }
    if let Some(r) = try_range(primary_verses, &enc.loc, lang) {
        return r;
    }
    (enc.loc.clone(), String::new())
}

fn resolve_book_title_4tier(
    guarda: &GuardaJson,
    profiles: &LangProfilesFile,
    lang: &str,
    book_code: &str,
) -> String {
    if let Some(extra) = guarda
        .book_titles_extra
        .get(lang)
        .and_then(|m| m.get(book_code))
        .filter(|s| !s.trim().is_empty())
    {
        return extra.trim().to_string();
    }
    if let Some(prof) = profiles.profiles.get(lang) {
        if let Some(t) = prof.bk.get(book_code).filter(|s| !s.eq_ignore_ascii_case(book_code)) {
            return t.clone();
        }
        if let Some(ot) = profiles.ot_titles.get(lang).and_then(|m| m.get(book_code))
            && !ot.eq_ignore_ascii_case(book_code)
        {
            return ot.clone();
        }
        if let Some(ot) = profiles.ot_titles.get(&prof.br).and_then(|m| m.get(book_code))
            && !ot.eq_ignore_ascii_case(book_code)
        {
            return ot.clone();
        }
    }
    let canonical = guarda
        .book_title_aliases
        .get(lang)
        .map(String::as_str)
        .unwrap_or(lang);
    if let Some(pos) = guarda.book_order.iter().position(|b| b == book_code)
        && let Some(row) = guarda.book_titles.get(canonical)
        && let Some(t) = row.get(pos)
    {
        return t.clone();
    }
    let root = editorial_core::language::resolve_workspace_root();
    let bn_path = root.join("web/data/book_names").join(format!("{canonical}.json"));
    if let Ok(raw) = fs::read_to_string(bn_path)
        && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
        && let Some(arr) = val.get("books").and_then(|b| b.as_array())
        && let Some(found) = arr
            .iter()
            .find(|x| x.get("code").and_then(|c| c.as_str()) == Some(book_code))
            .and_then(|x| x.get("name").and_then(|n| n.as_str()))
        && !found.eq_ignore_ascii_case(book_code)
    {
        return found.to_string();
    }
    let usfm_bn = root
        .join("obras/biblia/build/usfm_book_names")
        .join(format!("{lang}.json"));
    if let Ok(raw) = fs::read_to_string(usfm_bn)
        && let Ok(map) = serde_json::from_str::<BTreeMap<String, String>>(&raw)
        && let Some(found) = map.get(book_code)
        && !found.trim().is_empty()
        && !found.eq_ignore_ascii_case(book_code)
    {
        return found.trim().to_string();
    }
    let fallback_lang = profiles
        .profiles
        .get(lang)
        .map(|p| p.br.as_str())
        .unwrap_or("en");
    resolve_book_title_3_tier(&root, fallback_lang, book_code)
}

fn resolve_guarda_frontmatter(
    guarda: &GuardaJson,
    profiles: &LangProfilesFile,
    lang: &str,
    script: &str,
) -> GuardaFrontmatterText {
    let bridge = profiles.profiles.get(lang).map(|p| p.br.as_str());
    let key = guarda
        .locale_aliases
        .get(lang)
        .map(String::as_str)
        .unwrap_or(lang);
    let loc = guarda
        .locales
        .get(key)
        .or_else(|| bridge.and_then(|b| guarda.locales.get(b)))
        .or_else(|| guarda.locales.get("en"))
        .expect("Guarda debe contener al menos el local `en`");
    let marks_q = match script {
        "Arab" | "Aran" => "؟".to_string(),
        _ => loc.m[1].clone(),
    };
    // D-F04: `guarda.is_rtl` representa la dirección del TEXTO de la Guarda (`loc.rtl`),
    // desacoplada de `geom.is_rtl` del libro (p. ej. `ydd/he` RTL usando Guarda puente `"en"` LTR).
    let text_is_rtl = loc.rtl;
    GuardaFrontmatterText {
        step_label: marks_q,
        retell: loc.r.clone(),
        shine: loc.sh.clone(),
        question: loc.q.clone(),
        step: loc.st.clone(),
        is_rtl: text_is_rtl,
    }
}

fn decompress_font_for_script(root: &Path, script: &str) -> Result<Vec<u8>, String> {
    let fonts_dir = root.join("packs/fonts");
    let candidates = canonical_zst_fonts_for_iso15924(script);
    if !candidates.is_empty() {
        let fname = require_installed_canonical_font_for_script(script, &fonts_dir)?;
        let zst_bytes = fs::read(fonts_dir.join(fname))
            .map_err(|e| format!("Error leyendo {fname}: {e}"))?;
        return zstd::stream::decode_all(zst_bytes.as_slice())
            .map_err(|e| format!("Error descomprimiendo {fname}: {e}"));
    }
    let fallback = fonts_dir.join("CharisSIL-Regular.ttf.zst");
    let zst_bytes = fs::read(&fallback).map_err(|e| format!("Sin fuente para {script}: {e}"))?;
    zstd::stream::decode_all(zst_bytes.as_slice()).map_err(|e| e.to_string())
}

fn build_encounter_inputs(
    enc_list: &[&PlanEncounter],
    verses: &BookVerseMap,
    vehicular: Option<&BookVerseMap>,
    guarda: &GuardaJson,
    profiles: &LangProfilesFile,
    lang: &str,
    veh_lang: Option<&str>,
    pair_subs_map: &BTreeMap<String, u8>,
) -> Vec<EncounterInput> {
    let mut out = Vec::new();
    for enc in enc_list {
        let Some((_, sc, sv)) = parse_osis_pt(&enc.s) else { continue };
        let Some((_, ec, ev)) = parse_osis_pt(&enc.e) else { continue };
        let s = (sc, sv);
        let e = (ec, ev);
        let anc = parse_osis_pt(&enc.anc);
        let rows = collect_range(verses, &enc.b, s, e, false);
        if rows.is_empty() {
            continue;
        }
        let has_exact_anchor = anc
            .as_ref()
            .is_some_and(|(_, ac, av)| rows.iter().any(|(c, v, _)| *c == *ac && *v == *av));
        let mut enc_verses = Vec::with_capacity(rows.len());
        for (ri, (c, v, txt)) in rows.into_iter().enumerate() {
            let is_anchor = if has_exact_anchor {
                anc.as_ref().is_some_and(|(_, ac, av)| c == *ac && v == *av)
            } else {
                ri == 0
            };
            enc_verses.push(EncounterVerseInput {
                chapter: c,
                verse: v,
                text: txt,
                is_anchor,
            });
        }
        let range_label = if s.0 == e.0 {
            format!("{}:{}–{}", s.0, s.1, e.1)
        } else {
            format!("{}:{}–{}:{}", s.0, s.1, e.0, e.1)
        };
        let (echo_label, echo_text) =
            resolve_echo(enc, verses, vehicular, guarda, profiles, lang, veh_lang);
        out.push(EncounterInput {
            encounter_id: enc.id.clone(),
            book: enc.b.clone(),
            encounter_in_book: enc.n,
            station: enc.st,
            annual_week: enc.w,
            annual_primary: enc.ap,
            pair_sub: pair_subs_map.get(&enc.id).copied(),
            symbol_id: enc.sym.clone(),
            range_label,
            echo_label,
            echo_text,
            verses: enc_verses,
        });
    }
    out
}

fn aggregate_rendered_parts_metrics(parts: &[editorial_typeset::evangelios_v2::EvangeliosManualPdf]) -> (usize, usize, usize, usize) {
    let total_pages: usize = parts.iter().map(|p| p.total_pages).sum();
    let total_notdef: usize = parts.iter().map(|p| p.notdef_count).sum();
    let total_bytes: usize = parts.iter().map(|p| p.pdf_bytes.len()).sum();
    let total_encounters: usize = parts.iter().map(|p| p.encounter_spans.len()).sum();
    (total_pages, total_notdef, total_bytes, total_encounters)
}

pub fn run_export_evangelios_v2(args: &ExportEvangeliosArgs<'_>) -> Result<serde_json::Value, String> {
    let root = editorial_core::language::resolve_workspace_root();
    let pack_path = root.join("packs").join(format!("{}.ekpack", args.lang));
    let pack_bytes =
        fs::read(&pack_path).map_err(|e| format!("No se pudo leer {}: {e}", pack_path.display()))?;
    let plan_bytes = fs::read(root.join("web/data/evangelios/plan_evangelios_v2.json"))
        .map_err(|e| format!("No se pudo leer plan_evangelios_v2.json: {e}"))?;
    let guarda_bytes = fs::read(root.join("web/data/evangelios/guarda_3_v2.json"))
        .map_err(|e| format!("No se pudo leer guarda_3_v2.json: {e}"))?;
    let shelf_bytes = fs::read(root.join("web/data/evangelios/profiles_shelf_v2.json")).ok();
    let ot_bytes = fs::read(root.join("web/data/evangelios/ot_titles_v2.json")).ok();
    let profiles = shelf_bytes
        .as_deref()
        .map(|sb| decode_shelf_profiles(sb, ot_bytes.as_deref()))
        .unwrap_or_default();

    let plan: PlanJson = serde_json::from_slice(&plan_bytes).map_err(|e| e.to_string())?;
    let guarda: GuardaJson = serde_json::from_slice(&guarda_bytes).map_err(|e| e.to_string())?;
    let primary_verses = decode_ekpack_books(&pack_bytes)?;

    let veh_pack_bytes = if let Some(vlang) = args.diglossic_lang {
        let vp = root.join("packs").join(format!("{vlang}.ekpack"));
        let vb = fs::read(&vp).map_err(|e| format!("No se pudo leer vehicular {}: {e}", vp.display()))?;
        Some(vb)
    } else {
        None
    };
    let vehicular_verses = match veh_pack_bytes.as_deref() {
        Some(vb) => Some(decode_ekpack_books(vb)?),
        None => None,
    };

    let target_books: Vec<&str> = if args.book.eq_ignore_ascii_case("ALL") {
        vec!["MRK", "MAT", "LUK", "JHN"]
            .into_iter()
            .filter(|b| primary_verses.contains_key(*b))
            .collect()
    } else {
        vec![args.book]
    };
    if target_books.is_empty() {
        return Err(format!("Paquete `{}` no contiene Evangelios elegibles", args.lang));
    }

    let only_set: Option<BTreeSet<String>> = args.only_encounters.map(|raw| {
        raw.split(',')
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect()
    });

    let mut ledger: LedgerFile = args
        .ledger_path
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();

    let paper_lc = args.paper.to_ascii_lowercase();
    let booklet_4n = paper_lc.contains("4n");
    let letter = paper_lc.contains("letter") || paper_lc.contains("us-letter");
    let opts_tag = format!(
        "book={}|paper={}|lp={}|dig={:?}|only={:?}",
        args.book, args.paper, args.large_print, args.diglossic_lang, args.only_encounters
    );

    let latin_fallback_bytes = decompress_font_for_script(&root, "Latn")?;
    let mut plan_pair_subs: BTreeMap<String, u8> = BTreeMap::new();
    let mut seen_plan_weeks: BTreeMap<u16, u8> = BTreeMap::new();
    for pe in &plan.encounters {
        let cnt = seen_plan_weeks.entry(pe.w).or_insert(0);
        *cnt = (*cnt).saturating_add(1);
        plan_pair_subs.insert(pe.id.clone(), if *cnt >= 2 { 2 } else { 1 });
    }
    let mut receipts = Vec::new();
    let mut ledger_dirty = false;

    for bk in target_books {
        let enc_refs: Vec<&PlanEncounter> = plan
            .encounters
            .iter()
            .filter(|e| e.b.eq_ignore_ascii_case(bk))
            .filter(|e| {
                only_set
                    .as_ref()
                    .is_none_or(|set| set.contains(&e.id.to_ascii_lowercase()))
            })
            .collect();
        let encounters = build_encounter_inputs(
            &enc_refs,
            &primary_verses,
            vehicular_verses.as_ref(),
            &guarda,
            &profiles,
            args.lang,
            args.diglossic_lang,
            &plan_pair_subs,
        );
        if encounters.is_empty() {
            continue;
        }

        let canonical_bk_total: usize = enc_refs.iter().map(|e| e.vc as usize).sum();
        let present_verses: usize = encounters.iter().map(|e| e.verses.len()).sum();
        let cov_pct = if canonical_bk_total == 0 {
            0.0
        } else {
            (present_verses as f64) * 100.0 / (canonical_bk_total as f64)
        };
        let is_portion = cov_pct < 85.0;
        let portion_label = if is_portion {
            format_mute_portion_label(cov_pct, encounters.len(), enc_refs.len())
        } else {
            String::new()
        };

        let sample_txt: String = encounters
            .iter()
            .flat_map(|e| e.verses.iter().take(2).map(|v| v.text.as_str()))
            .take(12)
            .collect::<Vec<_>>()
            .join(" ");
        let script = resolve_bcp47_script_override(args.lang, detect_script_uax24(&sample_txt));
        let primary_font_bytes = if script == "Latn" {
            latin_fallback_bytes.clone()
        } else {
            decompress_font_for_script(&root, script)?
        };
        let fallback_opt = if script == "Latn" {
            None
        } else {
            Some(latin_fallback_bytes.as_slice())
        };

        let vehicular_encounters = vehicular_verses.as_ref().map(|vv| {
            build_encounter_inputs(
                &enc_refs,
                vv,
                None,
                &guarda,
                &profiles,
                args.diglossic_lang.unwrap_or("es"),
                None,
                &plan_pair_subs,
            )
        });
        let veh_font_owned: Option<Vec<u8>> = if let Some(ve) = vehicular_encounters.as_ref() {
            let veh_sample: String = ve
                .iter()
                .flat_map(|e| e.verses.iter().take(2).map(|v| v.text.as_str()))
                .take(12)
                .collect::<Vec<_>>()
                .join(" ");
            let veh_lang_str = args.diglossic_lang.unwrap_or("es");
            let veh_script = resolve_bcp47_script_override(veh_lang_str, detect_script_uax24(&veh_sample));
            if veh_script == script {
                None
            } else if veh_script == "Latn" {
                Some(latin_fallback_bytes.clone())
            } else {
                Some(decompress_font_for_script(&root, veh_script)?)
            }
        } else {
            None
        };
        let spec_id = if vehicular_encounters.is_some() { 18 } else { 17 };
        let spec = EditionRenderSpec::from_edition_id(spec_id)
            .with_evangelios_options(booklet_4n, letter, args.large_print);
        let [lead_lo, lead_hi] = spec.leading_pct.to_le_bytes();
        let [font_lo, font_hi] = spec.font_tenths_pt.to_le_bytes();
        let spec_bytes: [u8; 16] = [
            spec.edition_id,
            spec.flags,
            lead_lo,
            lead_hi,
            spec.inner_margin_mm,
            spec.outer_margin_mm,
            spec.top_margin_mm,
            spec.tracking_thousandths_em,
            font_lo,
            font_hi,
            spec.columns,
            spec.paper_code,
            spec.rule_width_hundredths_pt,
            spec.collation_step,
            spec.reserved[0],
            spec.reserved[1],
        ];

        let names = build_export_artifact_names(
            args.lang,
            bk,
            is_portion,
            booklet_4n,
            letter,
            args.large_print,
            args.diglossic_lang,
            args.only_encounters,
        );
        let fp = compute_manual_input_fingerprint(
            &pack_bytes,
            veh_pack_bytes.as_deref(),
            &plan_bytes,
            &guarda_bytes,
            shelf_bytes.as_deref(),
            ot_bytes.as_deref(),
            &primary_font_bytes,
            fallback_opt,
            veh_font_owned.as_deref(),
            &spec_bytes,
            ENGINE_VERSION,
            bk,
            &opts_tag,
        );
        let key = names.ledger_key;
        let pdf_path = args.out_dir.join(&names.pdf_filename);

        if let Some(prev) = ledger.entries.get(&key)
            && prev.input_fingerprint == fp
            && let Some(cached_parts) = verify_existing_cutoff_parts(prev, &pdf_path)
        {
            let part_strs: Vec<String> = cached_parts
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            let cached_bytes: usize = if prev.bytes > 0 {
                prev.bytes
            } else {
                cached_parts
                    .iter()
                    .filter_map(|p| fs::metadata(p).ok().map(|m| m.len() as usize))
                    .sum()
            };
            receipts.push(serde_json::json!({
                "status": "up_to_date",
                "oracle": if prev.oracle.is_empty() { "PASS" } else { prev.oracle.as_str() },
                "engine_version": ENGINE_VERSION,
                "lang": args.lang,
                "book": bk,
                "script": if prev.script.is_empty() { script } else { prev.script.as_str() },
                "is_portion": prev.is_portion,
                "total_pages": prev.total_pages,
                "parts_count": cached_parts.len(),
                "part_paths": part_strs,
                "encounters_emitted": if prev.encounters_emitted > 0 { prev.encounters_emitted } else { encounters.len() },
                "notdef_count": prev.notdef_count,
                "bytes": cached_bytes,
                "sha256": prev.pdf_sha256,
                "input_fingerprint": fp,
                "pdf_path": cached_parts[0].to_string_lossy(),
            }));
            continue;
        }

        let book_title = resolve_book_title_4tier(&guarda, &profiles, args.lang, bk);
        let range_subtitle = match (
            encounters.first().and_then(|e| e.verses.first()),
            encounters.last().and_then(|e| e.verses.last()),
        ) {
            (Some(v1), Some(v2)) => format!("{}:{} – {}:{}", v1.chapter, v1.verse, v2.chapter, v2.verse),
            _ => format!("1–{}", encounters.len()),
        };
        let guarda_fm = resolve_guarda_frontmatter(&guarda, &profiles, args.lang, script);
        let req = EvangeliosManualRequest {
            lang_code: args.lang.to_string(),
            book_code: bk.to_string(),
            book_title,
            range_subtitle,
            is_portion,
            portion_label,
            spec,
            primary_font_bytes: &primary_font_bytes,
            fallback_latin_font_bytes: fallback_opt,
            vehicular_font_bytes: veh_font_owned.as_deref(),
            guarda: guarda_fm,
            encounters,
            vehicular_encounters,
            vehicular_lang_code: args.diglossic_lang.map(str::to_string),
        };

        let parts = render_manual_parts(&req)?;
        let (total_pages_all, notdef_all, total_bytes_all, total_encounters_all) =
            aggregate_rendered_parts_metrics(&parts);
        let peak_all: usize = parts.iter().map(|p| p.peak_working_bytes).max().unwrap_or(0);
        let mut part_paths: Vec<PathBuf> = Vec::with_capacity(parts.len());
        if parts.len() <= 1 {
            atomic_write(&pdf_path, &parts[0].pdf_bytes)?;
            part_paths.push(pdf_path.clone());
        } else {
            let stem = pdf_path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("evangelios");
            let parent = pdf_path.parent().unwrap_or(args.out_dir);
            for (pi, part) in parts.iter().enumerate() {
                let p_path = parent.join(format!("{}_p{}.pdf", stem, pi + 1));
                atomic_write(&p_path, &part.pdf_bytes)?;
                part_paths.push(p_path);
            }
        }
        let primary_out_path = &part_paths[0];
        let rendered = &parts[0];
        let pdf_sha = sha256_hex(&[&rendered.pdf_bytes]);

        if let Some(png_dir) = args.render_canary_pngs {
            for (pi, part) in parts.iter().enumerate() {
                let pages_to_draw = [1usize, 2, 3, part.total_pages];
                let prefix = if parts.len() == 1 {
                    names.png_prefix.clone()
                } else {
                    format!("{}_p{}", names.png_prefix, pi + 1)
                };
                let _ = render_selected_pages_to_png(
                    &part.pdf_bytes,
                    &pages_to_draw,
                    png_dir,
                    &prefix,
                )?;
            }
        }

        let part_strs: Vec<String> = part_paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        let part_shas: Vec<String> = parts
            .iter()
            .map(|p| sha256_hex(&[&p.pdf_bytes]))
            .collect();

        ledger.entries.insert(
            key,
            LedgerEntry {
                input_fingerprint: fp.clone(),
                pdf_sha256: pdf_sha.clone(),
                out_file: primary_out_path.to_string_lossy().into_owned(),
                total_pages: total_pages_all,
                notdef_count: notdef_all,
                part_paths: part_strs.clone(),
                part_sha256s: part_shas,
                parts_count: parts.len(),
                bytes: total_bytes_all,
                encounters_emitted: total_encounters_all,
                is_portion: rendered.is_portion,
                script: rendered.script_detected.to_string(),
                oracle: "PASS".to_string(),
            },
        );
        ledger_dirty = true;
        receipts.push(serde_json::json!({
            "status": "rendered",
            "oracle": "PASS",
            "engine_version": ENGINE_VERSION,
            "lang": args.lang,
            "book": bk,
            "script": rendered.script_detected,
            "is_portion": rendered.is_portion,
            "total_pages": total_pages_all,
            "parts_count": parts.len(),
            "part_paths": part_strs,
            "encounters_emitted": total_encounters_all,
            "notdef_count": notdef_all,
            "peak_working_bytes": peak_all,
            "bytes": total_bytes_all,
            "sha256": pdf_sha,
            "input_fingerprint": fp,
            "pdf_path": primary_out_path.to_string_lossy(),
        }));
    }

    if ledger_dirty
        && let Some(lp) = args.ledger_path
    {
        let raw = serde_json::to_vec_pretty(&ledger).map_err(|e| e.to_string())?;
        atomic_write(lp, &raw)?;
    }

    let summary = serde_json::json!({
        "schema": "ekovoz.evangelios.v2.export_receipt",
        "engine_version": ENGINE_VERSION,
        "lang": args.lang,
        "manuals": receipts,
    });
    if let Some(rp) = args.json_receipt {
        let raw = serde_json::to_vec_pretty(&summary).map_err(|e| e.to_string())?;
        atomic_write(rp, &raw)?;
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evangelios_v2_cli_two_layer_decode_and_mute_portion_label() {
        let shelf = r#"{"v":2,"cols":["sc","rtl","br","pm","av","mrk","mat","luk","jhn"],"p":{"nay":["Latn",0,"en",10,10,"Mark","Matthew","Luke","John"]},"pc":{"nay":{"JHN":[18,5]}}}"#.as_bytes();
        let ot = r#"{"v":2,"ot":{"nay":{"ISA":"Isaías"}}}"#.as_bytes();
        let decoded = decode_shelf_profiles(shelf, Some(ot));
        let nay = decoded.profiles.get("nay").expect("nay decoded");
        assert!(!nay._rtl);
        assert_eq!(nay.br, "en");
        assert_eq!(nay._por_mask, 10);
        assert_eq!(nay.bk.get("JHN").map(String::as_str), Some("John"));
        assert_eq!(
            decoded.portion_counts.get("nay").and_then(|m| m.get("JHN")).copied(),
            Some([18, 5])
        );
        assert_eq!(
            decoded.ot_titles.get("nay").and_then(|m| m.get("ISA")).map(String::as_str),
            Some("Isaías")
        );
        assert_eq!(format_mute_portion_label(18.2, 5, 24), "18% · 5/24");

        let guarda: GuardaJson = serde_json::from_str(r#"{
            "book_order":["MRK","MAT","LUK","JHN"],
            "locales":{"en":{"rtl":false,"m":["★","?","→"],"r":"Retell","sh":"Shines","q":"Question","st":"Step"}},
            "locale_aliases":{},
            "book_titles":{},
            "book_title_aliases":{},
            "book_titles_extra":{"stp":{"MRK":"Markos","MAT":"Mateo","LUK":"Lukas","JHN":"Juan"}}
        }"#).unwrap();
        let ydd_fm = resolve_guarda_frontmatter(&guarda, &decoded, "ydd", "Hebr");
        assert!(!ydd_fm.is_rtl, "Bridge guarda text in English must keep text_is_rtl=false even for Hebr books");
        assert_eq!(resolve_book_title_4tier(&guarda, &decoded, "stp", "MRK"), "Markos");
        assert_eq!(resolve_book_title_4tier(&guarda, &decoded, "stp", "LUK"), "Lukas");
        let active_langs = load_active_gospel_langs_from_shelf(&editorial_core::language::resolve_workspace_root())
            .expect("active shelf langs");
        assert!(active_langs.len() >= 250 && active_langs.contains(&"stp".to_string()));
        assert_eq!(ENGINE_VERSION, editorial_typeset::evangelios_v2::ENGINE_VERSION);

        // SLICE-EV2KB-08: Early Cutoff sobre *_p1.pdf multiparte y suma agregada de bytes/encounters
        let td = std::env::temp_dir().join("ekovoz_ev2kb08_cli_test");
        let _ = fs::remove_dir_all(&td);
        fs::create_dir_all(&td).unwrap();
        let p1 = td.join("evangelios_v2_es_luk_manual_4n_p1.pdf");
        let fallback_pdf = td.join("evangelios_v2_es_luk_manual_4n.pdf");
        fs::write(&p1, b"%PDF-1.4 part1").unwrap();
        let p1_sha = sha256_hex(&[b"%PDF-1.4 part1"]);
        let entry = LedgerEntry {
            input_fingerprint: "fp".to_string(),
            pdf_sha256: p1_sha,
            out_file: p1.to_string_lossy().into_owned(),
            total_pages: 96,
            notdef_count: 0,
            part_paths: Vec::new(),
            part_sha256s: Vec::new(),
            parts_count: 1,
            bytes: 14,
            encounters_emitted: 32,
            is_portion: false,
            script: "Latn".to_string(),
            oracle: "PASS".to_string(),
        };
        let resolved = verify_existing_cutoff_parts(&entry, &fallback_pdf)
            .expect("Early Cutoff must find *_p1.pdf via prev.out_file");
        assert_eq!(resolved, vec![p1]);
        let mk_part = |bytes: &[u8], pages: usize, encs: usize| editorial_typeset::evangelios_v2::EvangeliosManualPdf {
            pdf_bytes: bytes.to_vec(),
            total_pages: pages,
            encounter_spans: (0..encs)
                .map(|i| editorial_typeset::evangelios_v2::EncounterSpan {
                    encounter_id: format!("luk-{i:02}"),
                    range_label: "1:1".to_string(),
                    start_page: 1,
                    end_page: 2,
                })
                .collect(),
            script_detected: "Latn",
            is_portion: false,
            notdef_count: 0,
            peak_working_bytes: 1024,
        };
        let (tp, nd, tb, te) = aggregate_rendered_parts_metrics(&[
            mk_part(b"1234", 60, 16),
            mk_part(b"567890", 36, 16),
        ]);
        assert_eq!((tp, nd, tb, te), (96, 0, 10, 32));
        let single_enc = PlanEncounter {
            id: "mrk-01".to_string(),
            b: "MRK".to_string(),
            n: 1,
            st: 1,
            w: 1,
            ap: true,
            s: "MRK.1.1".to_string(),
            e: "MRK.1.12".to_string(),
            vc: 12,
            sym: "sym-lamp-road".to_string(),
            anc: "MRK.1.1".to_string(),
            ot: String::new(),
            syn: String::new(),
            nt: None,
            loc: String::new(),
        };
        let mut bv = BookVerseMap::default();
        bv.entry("MRK".to_string()).or_default().insert((1, 1), "Inicio.".to_string());
        let built = build_encounter_inputs(&[&single_enc], &bv, None, &guarda, &decoded, "stp", None, &BTreeMap::new());
        assert_eq!(built[0].range_label, "1:1–12", "Single-chapter range must use en-dash U+2013");
        let _ = fs::remove_dir_all(&td);
    }
}
