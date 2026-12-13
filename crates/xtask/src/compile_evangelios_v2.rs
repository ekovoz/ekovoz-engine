//! Compilador determinista de Ekovoz Evangelios V2 (`SLICE-EVA-V2-01` & `SLICE-EVA-V2-02`).
//!
//! Valida las 3 semillas canónicas en `obras/evangelios/`:
//! - `evangelios_v2_seed.toml` (5 invariantes `D37` + `D49` intrabook disjunto)
//! - `evangelios_guarda_3.toml` (22 locales nativas + 3 alias `bn-BD`, `bn-IN`, `stp` <= 15 palabras + `book_titles` incl. `mag/mai`)
//! - `evangelios_symbols_src.toml` (23 glifos `M/L/C/Z`, `stroke >= 1.2 pt`)
//! y proyecta hacia `web/data/evangelios/*` (`<= 51 KB` total) y
//! `crates/editorial-typeset/src/evangelios_v2/symbols.rs` (`< 4 KB`).

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const MAX_PLAN_BYTES: usize = 35 * 1024;
pub const MAX_GUARDA_BYTES: usize = 8 * 1024;
pub const MAX_SVG_DEFS_BYTES: usize = 8 * 1024;
pub const MAX_TOTAL_V20_BYTES: usize = 51 * 1024;
pub const MAX_RUST_SYMBOLS_BYTES: usize = 4 * 1024;

#[derive(Debug, Deserialize)]
struct SeedFile {
    schema: String,
    total_canonical_verses: usize,
    total_encounters: usize,
    annual_weeks: usize,
    allowed_symbols: Vec<String>,
    encounters: Vec<EncounterSeed>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EncounterSeed {
    pub encounter_id: String,
    pub book: String,
    pub encounter_in_book: u16,
    pub station: u8,
    pub annual_week: u16,
    pub annual_primary: bool,
    pub start_osis: String,
    pub end_osis: String,
    pub verse_count: u16,
    pub symbol_id: String,
    pub echo_ot_range: String,
    pub echo_synoptic_fallback: String,
    pub anchor_verse_osis: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub echo_nt_at_quote: Option<String>,
    pub echo_intrabook_fallback: String,
}

#[derive(Debug, Serialize)]
struct CompiledEncounterJson<'a> {
    id: &'a str,
    b: &'a str,
    n: u16,
    st: u8,
    w: u16,
    #[serde(skip_serializing_if = "is_false")]
    ap: bool,
    s: &'a str,
    e: &'a str,
    vc: u16,
    sym: &'a str,
    anc: &'a str,
    ot: &'a str,
    syn: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    nt: Option<&'a str>,
    loc: &'a str,
}

#[inline]
fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Serialize)]
struct CompiledPlanJson<'a> {
    schema: &'static str,
    total_canonical_verses: usize,
    total_encounters: usize,
    annual_weeks: usize,
    encounters: Vec<CompiledEncounterJson<'a>>,
}

#[derive(Debug, Deserialize)]
struct GuardaFile {
    schema: String,
    max_words_per_locale: usize,
    max_compiled_json_bytes: usize,
    book_order: Vec<String>,
    #[serde(default)]
    bridges: Option<Vec<[String; 2]>>,
    locales: BTreeMap<String, GuardaLocaleSeed>,
    book_titles: BTreeMap<String, toml::Value>,
    #[serde(default)]
    book_titles_extra: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct GuardaLocaleSeed {
    script: String,
    rtl: bool,
    native: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alias_of: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bridge: Option<String>,
    marks: [String; 3],
    retell: String,
    shine: String,
    question: String,
    step: String,
}

#[derive(Debug, Serialize)]
struct CompiledLocaleJson<'a> {
    sc: &'a str,
    #[serde(skip_serializing_if = "is_false")]
    rtl: bool,
    #[serde(skip_serializing_if = "is_false")]
    nat: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    br: Option<&'a str>,
    m: &'a [String; 3],
    r: &'a str,
    sh: &'a str,
    q: &'a str,
    st: &'a str,
}

#[derive(Debug, Serialize)]
struct CompiledGuardaJson<'a> {
    schema: &'static str,
    max_words: usize,
    book_order: Vec<String>,
    locales: BTreeMap<String, CompiledLocaleJson<'a>>,
    locale_aliases: BTreeMap<String, &'a str>,
    book_titles: BTreeMap<String, Vec<String>>,
    book_title_aliases: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    book_titles_extra: BTreeMap<String, BTreeMap<String, String>>,
    bridges: Vec<[String; 2]>,
}

#[derive(Debug, Deserialize)]
struct SymbolsFile {
    schema: String,
    view_box: [u16; 4],
    allowed_primitives: Vec<String>,
    min_stroke_pt: f64,
    glyphs: Vec<SymbolGlyphSeed>,
}

#[derive(Debug, Deserialize)]
struct SymbolGlyphSeed {
    id: String,
    kind: String,
    stroke_width: f64,
    paths: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CompileOutputs {
    pub plan_json: String,
    pub guarda_json: String,
    pub svg_defs: String,
    pub rust_symbols: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct OsisCoord {
    chap: u16,
    verse: u16,
}

fn parse_osis_coord(raw: &str) -> Result<(String, OsisCoord), String> {
    let mut parts = raw.trim().split('.');
    let book = parts
        .next()
        .ok_or_else(|| format!("OSIS inválido: {}", raw))?
        .to_ascii_uppercase();
    let chap: u16 = parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("Capítulo OSIS inválido: {}", raw))?;
    let v_raw = parts
        .next()
        .ok_or_else(|| format!("Versículo OSIS inválido: {}", raw))?;
    let v_first = v_raw.split('-').next().unwrap_or(v_raw);
    let verse: u16 = v_first
        .parse()
        .map_err(|_| format!("Número de versículo OSIS inválido: {}", raw))?;
    Ok((book, OsisCoord { chap, verse }))
}

fn parse_osis_range(raw: &str) -> Result<(String, OsisCoord, OsisCoord), String> {
    if let Some((a, b)) = raw.trim().split_once('-') {
        let (ba, ca) = parse_osis_coord(a)?;
        let (bb, cb) = parse_osis_coord(b)?;
        if ba != bb {
            return Err(format!("Rango OSIS cruza libros: {}", raw));
        }
        if cb < ca {
            return Err(format!("Rango OSIS invertido: {}", raw));
        }
        Ok((ba, ca, cb))
    } else {
        let (b, c) = parse_osis_coord(raw)?;
        Ok((b, c, c))
    }
}

fn validate_seed(seed: &SeedFile) -> Result<(), String> {
    if seed.schema != "ekovoz.evangelios.seed.v2" {
        return Err(format!("Esquema inesperado en seed: {}", seed.schema));
    }
    if seed.encounters.len() != seed.total_encounters || seed.encounters.len() != 104 {
        return Err(format!(
            "Conteo de encuentros inválido: {} (esperado 104)",
            seed.encounters.len()
        ));
    }
    let allowed_syms: BTreeSet<&str> = seed.allowed_symbols.iter().map(|s| s.as_str()).collect();
    if allowed_syms.len() != 16 {
        return Err(format!(
            "allowed_symbols debe tener 16 entradas, tiene {}",
            allowed_syms.len()
        ));
    }

    let mut book_counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ot_per_book: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut weeks: BTreeMap<u16, (usize, usize, u16)> = BTreeMap::new();
    let mut total_verses = 0usize;

    for enc in &seed.encounters {
        total_verses += enc.verse_count as usize;
        if enc.verse_count == 0 || enc.verse_count > 52 {
            return Err(format!(
                "Encuentro {} fuera de cota verse_count={} (<= 52)",
                enc.encounter_id, enc.verse_count
            ));
        }
        if !(1..=4).contains(&enc.station) {
            return Err(format!(
                "Estación inválida {} en {}",
                enc.station, enc.encounter_id
            ));
        }
        if !allowed_syms.contains(enc.symbol_id.as_str()) {
            return Err(format!(
                "Símbolo no permitido `{}` en {}",
                enc.symbol_id, enc.encounter_id
            ));
        }
        *book_counts.entry(enc.book.as_str()).or_default() += 1;

        if !ot_per_book
            .entry(enc.book.as_str())
            .or_default()
            .insert(enc.echo_ot_range.as_str())
        {
            return Err(format!(
                "echo_ot_range duplicado `{}` dentro de {}",
                enc.echo_ot_range, enc.book
            ));
        }

        let (sb, sc) = parse_osis_coord(&enc.start_osis)?;
        let (eb, ec) = parse_osis_coord(&enc.end_osis)?;
        if sb != enc.book || eb != enc.book || ec < sc {
            return Err(format!("Rango principal inconsistente en {}", enc.encounter_id));
        }
        let (ib, ic0, ic1) = parse_osis_range(&enc.echo_intrabook_fallback)?;
        if ib != enc.book {
            return Err(format!(
                "echo_intrabook_fallback `{}` no pertenece a {}",
                enc.echo_intrabook_fallback, enc.book
            ));
        }
        let overlaps = !(ic1 < sc || ic0 > ec);
        if overlaps {
            return Err(format!(
                "echo_intrabook_fallback `{}` se solapa con `{}-{}` en {}",
                enc.echo_intrabook_fallback, enc.start_osis, enc.end_osis, enc.encounter_id
            ));
        }
        let _ = parse_osis_range(&enc.echo_ot_range)?;
        let _ = parse_osis_range(&enc.echo_synoptic_fallback)?;
        let _ = parse_osis_coord(&enc.anchor_verse_osis)?;
        if let Some(nt) = &enc.echo_nt_at_quote {
            let _ = parse_osis_range(nt)?;
        }

        let entry = weeks.entry(enc.annual_week).or_default();
        entry.0 += 1;
        if enc.annual_primary {
            entry.1 += 1;
        }
        entry.2 = entry.2.saturating_add(enc.verse_count);
    }

    if total_verses != seed.total_canonical_verses || total_verses != 3779 {
        return Err(format!("Suma de versículos {} != 3779", total_verses));
    }
    for (bk, expected) in [("MRK", 18usize), ("MAT", 30), ("LUK", 32), ("JHN", 24)] {
        let got = book_counts.get(bk).copied().unwrap_or(0);
        if got != expected {
            return Err(format!("Libro {} tiene {} encuentros (esperado {})", bk, got, expected));
        }
    }
    if weeks.len() != seed.annual_weeks || weeks.len() != 52 {
        return Err(format!("Semanas anuales {} != 52", weeks.len()));
    }
    for (wk, (cnt, prim, vsum)) in &weeks {
        if *cnt != 2 || *prim != 1 || *vsum > 90 {
            return Err(format!(
                "Semana {} inválida: count={} primary={} verses={}",
                wk, cnt, prim, vsum
            ));
        }
    }
    Ok(())
}

fn macro_region_bridges_table() -> Vec<[&'static str; 2]> {
    vec![
        ["es", "en"],
        ["es", "en"],
        ["es", "en"],
        ["fr", "en"],
        ["ru", "en"],
        ["ar", "en"],
        ["fr", "en"],
        ["en", "sw"],
        ["hi", "en"],
        ["zh-Hans", "en"],
        ["id", "en"],
        ["en", "fr"],
        ["pt", "es"],
        ["pt", "fr"],
        ["pt", "en"],
    ]
}

fn compile_guarda<'a>(guarda: &'a GuardaFile) -> Result<CompiledGuardaJson<'a>, String> {
    if guarda.schema != "ekovoz.evangelios.guarda3.v2" {
        return Err(format!("Esquema Guarda inesperado: {}", guarda.schema));
    }
    let mut locales = BTreeMap::new();
    let mut locale_aliases = BTreeMap::new();
    for (loc, g) in &guarda.locales {
        let words = g.retell.split_whitespace().count()
            + g.shine.split_whitespace().count()
            + g.question.split_whitespace().count()
            + g.step.split_whitespace().count();
        if words > guarda.max_words_per_locale {
            return Err(format!(
                "Local `{}` excede max_words_per_locale ({} > {})",
                loc, words, guarda.max_words_per_locale
            ));
        }
        if let Some(alias) = g.alias_of.as_deref() {
            locale_aliases.insert(loc.clone(), alias);
            continue;
        }
        locales.insert(
            loc.clone(),
            CompiledLocaleJson {
                sc: &g.script,
                rtl: g.rtl,
                nat: g.native,
                br: g.bridge.as_deref(),
                m: &g.marks,
                r: &g.retell,
                sh: &g.shine,
                q: &g.question,
                st: &g.step,
            },
        );
    }

    let mut book_titles: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut book_title_aliases: BTreeMap<String, String> = BTreeMap::new();
    for (lang, val) in &guarda.book_titles {
        let tbl = val
            .as_table()
            .ok_or_else(|| format!("book_titles.{lang} debe ser tabla TOML"))?;
        if let Some(alias) = tbl.get("alias_of").and_then(|v| v.as_str()) {
            book_title_aliases.insert(lang.clone(), alias.to_string());
        } else {
            let mut row = Vec::with_capacity(guarda.book_order.len());
            for bk in &guarda.book_order {
                let title = tbl
                    .get(bk)
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| format!("Falta título en book_titles.{lang}.{bk}"))?;
                row.push(title.to_string());
            }
            book_titles.insert(lang.clone(), row);
        }
    }

    let bridges = guarda.bridges.clone().unwrap_or_else(|| {
        macro_region_bridges_table()
            .into_iter()
            .map(|[a, b]| [a.to_string(), b.to_string()])
            .collect()
    });

    Ok(CompiledGuardaJson {
        schema: "ekovoz.evangelios.guarda3.compiled.v2",
        max_words: guarda.max_words_per_locale,
        book_order: guarda.book_order.clone(),
        locales,
        locale_aliases,
        book_titles,
        book_title_aliases,
        book_titles_extra: guarda.book_titles_extra.clone(),
        bridges,
    })
}

fn fmt_num(v: f64) -> String {
    let rounded = (v * 10.0).round() / 10.0;
    if (rounded - rounded.round()).abs() < 0.05 {
        format!("{}", rounded.round() as i32)
    } else {
        format!("{:.1}", rounded)
    }
}

fn svg_path_to_pdf_ops(d: &str) -> Result<String, String> {
    let tokens: Vec<&str> = d.split_whitespace().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    let parse_f = |tok: &str| -> Result<f64, String> {
        tok.parse::<f64>()
            .map_err(|_| format!("Número inválido en path SVG: `{tok}`"))
    };
    while i < tokens.len() {
        match tokens[i] {
            "M" => {
                if i + 2 >= tokens.len() {
                    return Err(format!("Comando M incompleto en `{d}`"));
                }
                let x = parse_f(tokens[i + 1])?;
                let y = 24.0 - parse_f(tokens[i + 2])?;
                out.push(format!("{} {} m", fmt_num(x), fmt_num(y)));
                i += 3;
            }
            "L" => {
                if i + 2 >= tokens.len() {
                    return Err(format!("Comando L incompleto en `{d}`"));
                }
                let x = parse_f(tokens[i + 1])?;
                let y = 24.0 - parse_f(tokens[i + 2])?;
                out.push(format!("{} {} l", fmt_num(x), fmt_num(y)));
                i += 3;
            }
            "C" => {
                if i + 6 >= tokens.len() {
                    return Err(format!("Comando C incompleto en `{d}`"));
                }
                let x1 = parse_f(tokens[i + 1])?;
                let y1 = 24.0 - parse_f(tokens[i + 2])?;
                let x2 = parse_f(tokens[i + 3])?;
                let y2 = 24.0 - parse_f(tokens[i + 4])?;
                let x3 = parse_f(tokens[i + 5])?;
                let y3 = 24.0 - parse_f(tokens[i + 6])?;
                out.push(format!(
                    "{} {} {} {} {} {} c",
                    fmt_num(x1),
                    fmt_num(y1),
                    fmt_num(x2),
                    fmt_num(y2),
                    fmt_num(x3),
                    fmt_num(y3)
                ));
                i += 7;
            }
            "Z" => {
                out.push("h".to_string());
                i += 1;
            }
            other => {
                return Err(format!(
                    "Primitiva SVG prohibida `{other}` en `{d}` (solo M/L/C/Z)"
                ));
            }
        }
    }
    Ok(out.join(" "))
}

fn to_pascal_sym_name(id: &str) -> String {
    let mut out = String::from("Sym");
    for part in id.split(['-', '_']) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.extend(chars);
        }
    }
    out
}

fn compile_symbols(syms: &SymbolsFile) -> Result<(String, String), String> {
    if syms.schema != "ekovoz.evangelios.symbols.v2" {
        return Err(format!("Esquema símbolos inesperado: {}", syms.schema));
    }
    if syms.view_box != [0, 0, 24, 24] {
        return Err(format!("view_box inválido: {:?}", syms.view_box));
    }
    if syms.glyphs.len() != 23 {
        return Err(format!(
            "Catálogo debe contener 23 glifos, encontrados {}",
            syms.glyphs.len()
        ));
    }
    let expected_prims: BTreeSet<&str> = ["M", "L", "C", "Z"].into_iter().collect();
    let got_prims: BTreeSet<&str> = syms.allowed_primitives.iter().map(|s| s.as_str()).collect();
    if got_prims != expected_prims {
        return Err(format!(
            "allowed_primitives inesperado: {:?}",
            syms.allowed_primitives
        ));
    }

    let mut svg = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" style=\"display:none\"><defs>");
    let mut rust = String::from(
        "pub struct PdfSymXObj{pub id:&'static str,pub name:&'static str,pub sw:&'static str,pub path_ops:&'static str}\nconst S:&[(&str,&str,&str,&str)]=&[\n",
    );

    for g in &syms.glyphs {
        if !matches!(g.kind.as_str(), "scene" | "ui" | "mark") {
            return Err(format!("kind inesperado `{}` en glifo `{}`", g.kind, g.id));
        }
        if g.stroke_width < syms.min_stroke_pt {
            return Err(format!(
                "Glifo `{}` stroke {} < {}",
                g.id, g.stroke_width, syms.min_stroke_pt
            ));
        }
        let sw = fmt_num(g.stroke_width);
        let mut svg_paths = String::new();
        let mut pdf_ops = String::new();
        for p in &g.paths {
            let trimmed = p.trim();
            svg_paths.push_str(&format!("<path d=\"{trimmed}\"/>"));
            let ops = svg_path_to_pdf_ops(trimmed)?;
            if !pdf_ops.is_empty() {
                pdf_ops.push(' ');
            }
            pdf_ops.push_str(&ops);
            pdf_ops.push_str(" S");
        }
        svg.push_str(&format!(
            "<symbol id=\"{}\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"{sw}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{svg_paths}</symbol>",
            g.id
        ));
        let pdf_name = to_pascal_sym_name(&g.id);
        rust.push_str(&format!(
            "(\"{}\",\"{}\",\"{sw}\",\"{pdf_ops}\"),\n",
            g.id, pdf_name
        ));
    }
    svg.push_str("</defs></svg>");
    rust.push_str(
        "];\npub fn lookup_symbol(id:&str)->Option<PdfSymXObj>{S.iter().find(|r|r.0==id).map(|r|PdfSymXObj{id:r.0,name:r.1,sw:r.2,path_ops:r.3})}\npub fn all_symbols()->impl Iterator<Item=PdfSymXObj>{S.iter().map(|r|PdfSymXObj{id:r.0,name:r.1,sw:r.2,path_ops:r.3})}\n",
    );
    Ok((svg, rust))
}

pub fn compile_from_root(root: &Path) -> Result<CompileOutputs, String> {
    let base = root.join("obras/evangelios");
    let seed_raw = fs::read_to_string(base.join("evangelios_v2_seed.toml"))
        .map_err(|e| format!("No se pudo leer evangelios_v2_seed.toml: {e}"))?;
    let guarda_raw = fs::read_to_string(base.join("evangelios_guarda_3.toml"))
        .map_err(|e| format!("No se pudo leer evangelios_guarda_3.toml: {e}"))?;
    let sym_raw = fs::read_to_string(base.join("evangelios_symbols_src.toml"))
        .map_err(|e| format!("No se pudo leer evangelios_symbols_src.toml: {e}"))?;

    let seed: SeedFile = toml::from_str(&seed_raw).map_err(|e| format!("TOML seed: {e}"))?;
    validate_seed(&seed)?;

    let guarda: GuardaFile =
        toml::from_str(&guarda_raw).map_err(|e| format!("TOML guarda: {e}"))?;
    let compiled_guarda = compile_guarda(&guarda)?;

    let syms: SymbolsFile = toml::from_str(&sym_raw).map_err(|e| format!("TOML symbols: {e}"))?;
    let (svg_defs, rust_symbols) = compile_symbols(&syms)?;

    let encounters_compact: Vec<CompiledEncounterJson<'_>> = seed
        .encounters
        .iter()
        .map(|enc| CompiledEncounterJson {
            id: &enc.encounter_id,
            b: &enc.book,
            n: enc.encounter_in_book,
            st: enc.station,
            w: enc.annual_week,
            ap: enc.annual_primary,
            s: &enc.start_osis,
            e: &enc.end_osis,
            vc: enc.verse_count,
            sym: &enc.symbol_id,
            anc: &enc.anchor_verse_osis,
            ot: &enc.echo_ot_range,
            syn: &enc.echo_synoptic_fallback,
            nt: enc.echo_nt_at_quote.as_deref(),
            loc: &enc.echo_intrabook_fallback,
        })
        .collect();
    let plan = CompiledPlanJson {
        schema: "ekovoz.evangelios.plan.v2",
        total_canonical_verses: seed.total_canonical_verses,
        total_encounters: seed.total_encounters,
        annual_weeks: seed.annual_weeks,
        encounters: encounters_compact,
    };
    let plan_json = serde_json::to_string(&plan).map_err(|e| e.to_string())?;
    let guarda_json = serde_json::to_string(&compiled_guarda).map_err(|e| e.to_string())?;

    if plan_json.len() > MAX_PLAN_BYTES {
        return Err(format!(
            "plan_evangelios_v2.json excede 35 KB: {} B",
            plan_json.len()
        ));
    }
    if guarda_json.len() > guarda.max_compiled_json_bytes.min(MAX_GUARDA_BYTES) {
        return Err(format!(
            "guarda_3_v2.json excede 8 KB: {} B",
            guarda_json.len()
        ));
    }
    if svg_defs.len() > MAX_SVG_DEFS_BYTES {
        return Err(format!(
            "symbols_defs_v2.svg excede 8 KB: {} B",
            svg_defs.len()
        ));
    }
    if rust_symbols.len() >= MAX_RUST_SYMBOLS_BYTES {
        return Err(format!(
            "symbols.rs excede < 4 KB: {} B",
            rust_symbols.len()
        ));
    }
    let total_v20 = plan_json.len() + guarda_json.len() + svg_defs.len();
    if total_v20 > MAX_TOTAL_V20_BYTES {
        return Err(format!(
            "Payload V2.0 total excede 51 KB: {} B",
            total_v20
        ));
    }

    Ok(CompileOutputs {
        plan_json,
        guarda_json,
        svg_defs,
        rust_symbols,
    })
}

pub fn run_cli(args: &[String]) {
    let check_only = args.iter().any(|a| a == "--check");
    let root = editorial_core::language::resolve_workspace_root();
    let out = compile_from_root(&root).unwrap_or_else(|e| {
        eprintln!("Error en compile-evangelios-v2: {e}");
        std::process::exit(1);
    });

    let total_web = out.plan_json.len() + out.guarda_json.len() + out.svg_defs.len();
    let data_dir = root.join("web/data/evangelios");
    let sym_rs_path = root.join("crates/editorial-typeset/src/evangelios_v2/symbols.rs");

    if check_only {
        let checks = [
            (data_dir.join("plan_evangelios_v2.json"), out.plan_json.as_str()),
            (data_dir.join("guarda_3_v2.json"), out.guarda_json.as_str()),
            (data_dir.join("symbols_defs_v2.svg"), out.svg_defs.as_str()),
            (sym_rs_path.clone(), out.rust_symbols.as_str()),
        ];
        for (path, expected) in checks {
            let actual = fs::read_to_string(&path).unwrap_or_else(|e| {
                eprintln!("Falta artefacto compilado {}: {e}", path.display());
                std::process::exit(1);
            });
            if actual != expected {
                eprintln!("Artefacto desincronizado (--check): {}", path.display());
                std::process::exit(1);
            }
        }
        println!(
            "=== compile-evangelios-v2 --check OK: plan={} B | guarda={} B | defs={} B | total_web={} B (<= 51 KB) | symbols.rs={} B (< 4 KB) ===",
            out.plan_json.len(),
            out.guarda_json.len(),
            out.svg_defs.len(),
            total_web,
            out.rust_symbols.len()
        );
        return;
    }

    fs::create_dir_all(&data_dir).expect("No se pudo crear web/data/evangelios");
    if let Some(parent) = sym_rs_path.parent() {
        fs::create_dir_all(parent).expect("No se pudo crear carpeta evangelios_v2");
    }
    fs::write(data_dir.join("plan_evangelios_v2.json"), &out.plan_json)
        .expect("No se pudo escribir plan_evangelios_v2.json");
    fs::write(data_dir.join("guarda_3_v2.json"), &out.guarda_json)
        .expect("No se pudo escribir guarda_3_v2.json");
    fs::write(data_dir.join("symbols_defs_v2.svg"), &out.svg_defs)
        .expect("No se pudo escribir symbols_defs_v2.svg");
    fs::write(&sym_rs_path, &out.rust_symbols)
        .expect("No se pudo escribir evangelios_v2/symbols.rs");

    println!(
        "=== compile-evangelios-v2 OK: plan={} B | guarda={} B | defs={} B | total_web={} B | symbols.rs={} B ===",
        out.plan_json.len(),
        out.guarda_json.len(),
        out.svg_defs.len(),
        total_web,
        out.rust_symbols.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evangelios_v2_seeds_compile_within_all_ceilings() {
        let root = editorial_core::language::resolve_workspace_root();
        let out = compile_from_root(&root).expect("compilación de semillas válida");
        assert!(out.plan_json.len() <= MAX_PLAN_BYTES);
        assert!(out.guarda_json.len() <= MAX_GUARDA_BYTES);
        assert!(out.svg_defs.len() <= MAX_SVG_DEFS_BYTES);
        assert!(out.rust_symbols.len() < MAX_RUST_SYMBOLS_BYTES);
        assert!(out.plan_json.len() + out.guarda_json.len() + out.svg_defs.len() <= MAX_TOTAL_V20_BYTES);
        assert!(out.rust_symbols.contains("SymBoatNet"));
        assert!(out.rust_symbols.contains("SymMarkStep"));
        assert!(out.svg_defs.contains("id=\"mark-shine\""));
    }

    #[test]
    fn evangelios_v2_seed_ot_echo_eng_to_org_shifts_match_ssot() {
        let root = editorial_core::language::resolve_workspace_root();
        let seed_raw = fs::read_to_string(root.join("obras/evangelios/evangelios_v2_seed.toml"))
            .expect("seed toml");
        let seed: SeedFile = toml::from_str(&seed_raw).expect("parse seed");
        let eng_org = editorial_core::versification_eng_org::EngOrgMap::canonical();
        let mut shifted_ids = Vec::new();
        for enc in &seed.encounters {
            let (bk, c1, c2) = parse_osis_range(&enc.echo_ot_range).expect("ot range");
            let v1 = editorial_core::versification_eng_org::VerseRef::new(&bk, c1.chap, c1.verse);
            let v2 = editorial_core::versification_eng_org::VerseRef::new(&bk, c2.chap, c2.verse);
            if eng_org.eng_to_org(&v1) != v1 || eng_org.eng_to_org(&v2) != v2 {
                shifted_ids.push(enc.encounter_id.clone());
            }
        }
        assert_eq!(
            shifted_ids,
            vec![
                "mrk-06", "mrk-18", "mat-27", "mat-29", "luk-03", "luk-10",
                "luk-14", "luk-22", "luk-26", "luk-28", "jhn-17", "jhn-19"
            ]
        );
    }
}
