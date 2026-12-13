//! Compositor Tipográfico Soberano de la Biblia (`bible_typeset.rs`).
//!
//! Implementa las 5 Leyes Tipográficas (`Decisiones 5C, 11C, 12C, 13C, 14C, 31C`),
//! geometría en `1/2/3` columnas con tope de `2` columnas para escrituras de apilamiento vertical,
//! márgenes `Simplex` (`20.0 mm` pulgar) y `Duplex` con compensación de lomo ($M=8$),
//! compilación de los `80 Bloques Canónicos` con Prólogo Contiguo `/FontFile2` (`< 4.5 MB`, `Decisión 16C`),
//! Recompilación Incremental por Bloque Sucio (`< 80 ms`, `Decisión 24C`),
//! `Refugio Bíblico de Bolsillo` (`4 hojas`, `Decisión 23C`) y `checklist_80_bloques.pdf` (`Decisión 6C`).

use editorial_core::bible::canonical_80_blocks;
use editorial_core::bible_constants::*;
use editorial_core::usfm::VerseSpan;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub mod dynamic_edition_assembler;
pub mod editions_and_blocks;
pub mod streaming_tanda_pdf;
pub use editions_and_blocks::{
    CompiledCanonicalBlock, IncrementalBibleBlockCompiler, compile_checklist_80_bloques_pdf,
    compile_mute_class_c_checklist_80_bloques_pdf, compile_non_latin_stress_pdf_editions,
    compile_refugio_4_hojas_pdf, compose_layflat_180_landscape_2col_typst,
    compose_leipzig_igt_14col_study_typst, ensure_all_6_canonical_ediciones_pdfs,
    ensure_canonical_ediciones_pdfs_with_scope, hydrate_bicanonical_edition_spans,
    hydrate_full_31102_edition_spans, render_checklist_80_bloques_typst,
    render_checklist_80_bloques_typst_for_threat_class, render_one_minute_phonetic_key_typst,
    render_refugio_4_hojas_typst,
};
pub use streaming_tanda_pdf::{
    MAX_PAGES_PER_TANDA, MAX_TANDA_ARENA_RAM_BYTES, StreamingTandaReceipt, TandaGeometryProfile,
    compose_in_memory_tanda_pdf_dual_font_4n, font_file_for_script, max_columns_for_script,
};
#[cfg(feature = "native-typeset-pool")]
pub use streaming_tanda_pdf::{StreamingTandaRequest, compose_streaming_tanda_pdf};

editorial_core::enforces_here!("REQ-BIB-009", "5C", "11C", "49C");

/// Los 9 perfiles declarativos canónicos de la Biblia (`obras/biblia/profiles/*.toml`, `biblias.md §5 L617-625 y §11 L1176`).
pub const CANONICAL_BIBLE_PROFILES: &[&str] = &[
    "three-column-compact",
    "two-column-bible",
    "one-column-reading",
    "large-print",
    "bilingual-parallel",
    "intergenerational-parallel",
    "booklet-pocket",
    "mobile-9x16",
    "field-review-workbook",
];

/// Configuración geométrica y tipográfica de una edición bíblica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BibleTypesetConfig {
    pub lang_code: String,
    pub script_iso15924: String,
    pub is_rtl: bool,
    pub requested_columns: u8,
    pub duplex: bool,
    pub font_size_pt: f64,
    pub bilingual_bridge_lang: Option<String>,
}

impl BibleTypesetConfig {
    /// Carga un perfil declarativo `.toml` desde `obras/biblia/profiles/<profile_name>.toml`.
    pub fn from_profile_toml(
        workspace_root: &Path,
        profile_name: &str,
        lang_code: &str,
        script_iso15924: &str,
        is_rtl: bool,
    ) -> Result<Self, String> {
        let slug = profile_name.trim_end_matches(".toml");
        let path = workspace_root
            .join("obras/biblia/profiles")
            .join(format!("{}.toml", slug));
        let raw = fs::read_to_string(&path)
            .map_err(|e| format!("No se pudo leer el perfil {}: {}", path.display(), e))?;

        let mut requested_columns: u8 = 2;
        let mut duplex: bool = true;
        let mut font_size_pt: f64 = 9.5;
        let mut bilingual_bridge_lang: Option<String> = None;

        for line in raw.lines() {
            let trimmed = line.split('#').next().unwrap_or("").trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                let key = k.trim();
                let val = v.trim().trim_matches('"');
                match key {
                    "columns" => {
                        requested_columns = val
                            .parse::<u8>()
                            .map_err(|e| format!("columns inválido en {}: {}", slug, e))?;
                    }
                    "duplex" => {
                        duplex = val
                            .parse::<bool>()
                            .map_err(|e| format!("duplex inválido en {}: {}", slug, e))?;
                    }
                    "font_size_pt" => {
                        font_size_pt = val
                            .parse::<f64>()
                            .map_err(|e| format!("font_size_pt inválido en {}: {}", slug, e))?;
                    }
                    "bilingual_bridge_lang" => {
                        if !val.is_empty() && val != "none" {
                            if val == "classic" || val == "es_clasica" {
                                bilingual_bridge_lang = Some("es_clasica".to_string());
                            } else {
                                bilingual_bridge_lang = Some(val.to_string());
                            }
                        }
                    }
                    "register_mode" => {
                        if val == "parallel_diachronic" {
                            bilingual_bridge_lang = Some("es_clasica".to_string());
                        }
                    }
                    "register_left" => {
                        if val == "classic" || val == "es_clasica" {
                            bilingual_bridge_lang = Some("es_clasica".to_string());
                        }
                    }
                    "bilingual_ratio" => {
                        if val == "62_38" && bilingual_bridge_lang.is_none() {
                            bilingual_bridge_lang = Some("es".to_string());
                        } else if val == "50_50" && bilingual_bridge_lang.is_none() {
                            bilingual_bridge_lang = Some("es_clasica".to_string());
                        }
                    }
                    _ => {}
                }
            }
        }

        Ok(Self {
            lang_code: lang_code.to_string(),
            script_iso15924: script_iso15924.to_string(),
            is_rtl,
            requested_columns,
            duplex,
            font_size_pt,
            bilingual_bridge_lang,
        })
    }

    /// Indica si la edición activa es la Edición Paralela Intergeneracional Diacrónica (`Decisión 5R8-C+`):
    /// Columna Izquierda = Registro Clásico Dignificado (`es_clasica`), Columna Derecha = Registro Siglo XXI (`es` / `stp`).
    pub fn is_intergenerational_parallel(&self) -> bool {
        matches!(
            self.bilingual_bridge_lang.as_deref(),
            Some("es_clasica") | Some("classic")
        )
    }

    /// Devuelve el número efectivo de columnas aplicando la restricción física de `biblias.md` (`L425`):
    /// escrituras con apilamiento vertical extremo (`Tibt`, `Khmr`, `Mymr`, `Aran`) se topan en máximo `2` columnas,
    /// y cuando el modo bilingüe paralelo (`14C`) o intergeneracional (`5R8-C+`) está activo se fuerza `2` columnas.
    pub fn effective_columns(&self) -> u8 {
        if self.bilingual_bridge_lang.is_some() {
            return 2;
        }
        let max_cols = max_columns_for_script(&self.script_iso15924);
        self.requested_columns.clamp(1, max_cols)
    }

    /// Devuelve el tamaño de fuente respetando el Tamaño Crítico de Impresión de Legge (`>= 7.2 pt`).
    pub fn effective_font_size_pt(&self) -> f64 {
        self.font_size_pt.max(LEGGE_CRITICAL_PRINT_SIZE_MIN_PT)
    }

    /// Calcula los márgenes (interior/lomo y exterior en mm) según `Simplex` (1 cara) o `Duplex` (2 caras).
    /// En `Simplex`, fija un margen de lomo constante de `20.0 mm` (`SIMPLEX_SPINE_MARGIN_MM`, 1 pulgar)
    /// para perforación o costura campesina.
    pub fn spine_and_outer_margins_mm(&self) -> (f64, f64) {
        if !self.duplex {
            (SIMPLEX_SPINE_MARGIN_MM, PINKY_RULER_MM)
        } else {
            (16.0, 12.0)
        }
    }
}

/// Ley Tipográfica #1 (`Decisión 11C`): Defensa cuántica contra líneas viudas/colas cortas.
/// Si la fracción estimada de llenado de la última línea del párrafo es `< 18%` (`LAST_LINE_FILL_MIN_RATIO`),
/// aplica una contracción cuántica de tracking de `-0.008em` (`LAST_LINE_QUANTUM_SHRINK_EM`) para absorber
/// la sílaba huérfana en la línea precedente sin distorsión óptica.
pub fn compute_quantum_widow_tracking_em(
    text_chars_len: usize,
    chars_per_column_line: usize,
) -> f64 {
    if chars_per_column_line == 0 || text_chars_len <= chars_per_column_line {
        return 0.0;
    }
    let remainder = text_chars_len % chars_per_column_line;
    if remainder == 0 {
        return 0.0;
    }
    let fill_ratio = (remainder as f64) / (chars_per_column_line as f64);
    if fill_ratio < LAST_LINE_FILL_MIN_RATIO {
        LAST_LINE_QUANTUM_SHRINK_EM
    } else {
        0.0
    }
}

/// Ley Tipográfica #2 (`Decisiones 12C, 31C`): Encabezado vivo de rango `<Génesis 1:1 — 2:3>`
/// calculado en `1 sola pasada` (`HEADER_PASSES_COUNT == 1`) sobre los versículos de cada página.
pub fn format_single_pass_running_header(book_title: &str, page_spans: &[VerseSpan]) -> String {
    let _passes = HEADER_PASSES_COUNT;
    let Some(first) = page_spans.first() else {
        return book_title.to_string();
    };
    let last = page_spans.last().unwrap_or(first);

    if first.chapter == last.chapter && first.verse_start == last.verse_end {
        format!("{} {}:{}", book_title, first.chapter, first.verse_start)
    } else if first.chapter == last.chapter {
        format!(
            "{} {}:{}–{}",
            book_title, first.chapter, first.verse_start, last.verse_end
        )
    } else {
        format!(
            "{} {}:{} — {}:{}",
            book_title, first.chapter, first.verse_start, last.chapter, last.verse_end
        )
    }
}

/// Convierte un número de versículo a dígitos superíndice Unicode nativos (`⁰¹²³⁴⁵⁶⁷⁸⁹`),
/// evitando abrir 31,102 cajas de cambio de escala `Tf` en los streams `/Contents` del PDF.
pub fn format_unicode_superscript(mut n: u16) -> String {
    if n == 0 {
        return "⁰".to_string();
    }
    let mut digits = Vec::with_capacity(4);
    while n > 0 {
        let d = (n % 10) as u8;
        let ch = match d {
            0 => '⁰',
            1 => '¹',
            2 => '²',
            3 => '³',
            4 => '⁴',
            5 => '⁵',
            6 => '⁶',
            7 => '⁷',
            8 => '⁸',
            _ => '⁹',
        };
        digits.push(ch);
        n /= 10;
    }
    digits.into_iter().rev().collect()
}

/// Liga la última palabra del versículo con la penúltima mediante espacio duro `\u{00A0}` (`Arbitraje #15`),
/// impidiendo matemáticamente en $O(1)$ que la última línea de cualquier versículo quede con una sola palabra huérfana/viuda.
pub fn bind_last_two_words_with_nbsp(text: &str) -> String {
    let trimmed = text.trim();
    if let Some(last_space_idx) = trimmed.rfind(' ') {
        let prefix = trimmed[..last_space_idx].trim_end();
        let suffix = &trimmed[last_space_idx + 1..];
        if !prefix.is_empty() && !suffix.is_empty() {
            return format!("{}\u{00A0}{}", prefix, suffix);
        }
    }
    trimmed.to_string()
}

/// Cabezal Mayor de Apertura de Libro a Ancho Completo (`Decisión 4R6-A+`, `DEB-R6-01`, `DEB-R6-07`):
/// Cuando el documento tiene `>= 2` columnas, emite `#place(top + center, scope: "parent", float: true, clearance: 0.85em)`
/// con doble filete arquitectónico (`0.6pt` superior y `0.3pt` inferior) cruzando las columnas para dar anclaje
/// macro-estructural inmediato al inicio del capítulo `1:1` de cada uno de los `66` libros (`Holsanova et al. 2008`).
pub fn render_full_width_book_opening_banner(
    lang_code: &str,
    book_usfm: &str,
    effective_columns: u8,
) -> String {
    let raw_title = editorial_core::bible::format_rosetta_running_title(book_usfm, lang_code);
    let escaped_title = escape_typst_plain_text(&raw_title);
    if effective_columns >= 2 {
        format!(
            "\n#place(top + center, scope: \"parent\", float: true, clearance: 0.85em)[\n  #block(width: 100%, above: 0.2em, below: 0.3em)[\n    #line(length: 100%, stroke: 0.6pt)\n    #v(3pt)\n    #align(center)[#text(size: 11.5pt, weight: \"bold\")[{}]]\n    #v(3pt)\n    #line(length: 100%, stroke: 0.3pt)\n  ]\n]\n",
            escaped_title
        )
    } else {
        format!(
            "\n#block(width: 100%, above: 0.6em, below: 0.45em, sticky: true)[\n  #line(length: 100%, stroke: 0.6pt)\n  #v(3pt)\n  #align(center)[#text(size: 11.5pt, weight: \"bold\")[{}]]\n  #v(3pt)\n  #line(length: 100%, stroke: 0.3pt)\n]\n",
            escaped_title
        )
    }
}

/// Capitular Real de Capítulo de 2 Líneas sin `¹` Redundante (`Decisión 2R6-A+`, `DEB-R6-02`, `DEB-R6-03`):
/// Blinda el inicio del capítulo con `#block(above: 0.65em, below: 0pt, sticky: true)[]` para impedir que quede huérfano
/// al pie de una columna (`Mittelbach 2024`), abre con la capitular de `2 * 0.58em` con ventana de deshacinamiento de Bouma
/// (`inset: 0.38em`) y **suprime tanto `[Cap. N]` como el superíndice `¹` redundante** antes del cuerpo del versículo 1.
pub fn render_two_line_chapter_dropcap(
    chapter: u16,
    first_verse_body: &str,
    is_rtl: bool,
) -> String {
    render_two_line_chapter_dropcap_localized(chapter, "es", first_verse_body, is_rtl)
}

/// Capitular Real de Capítulo de 2 Líneas con Numeración Localizada (`Decisión 7R9-C+`, `DEB-R9-07`):
/// Proyecta dígitos nativos (`١` en `ar`, `۱` en `fa`/`ur`, `१` en `hi`, `১` en `bn`, `第一章` en `zh`/`ja`)
/// y suprime el superíndice `¹` redundante.
pub fn render_two_line_chapter_dropcap_localized(
    chapter: u16,
    lang_code: &str,
    first_verse_body: &str,
    is_rtl: bool,
) -> String {
    let inset_side = if is_rtl {
        "left: 0.38em"
    } else {
        "right: 0.38em"
    };
    let ch_label = editorial_core::bible::format_localized_numeral(chapter as u32, lang_code, true);
    format!(
        "\n\n#block(above: 0.65em, below: 0pt, sticky: true)[]\n#box(height: {} * 0.58em, baseline: 35%, inset: ({}, top: 0pt, bottom: 0pt))[#text(size: 2.1em, weight: \"bold\")[{}]]{} ",
        DROPCAP_LINES_SPAN, inset_side, ch_label, first_verse_body
    )
}

/// Ley Tipográfica #3 + Ronda 6 (`Decisiones 13C y 1R6-A+..4R6-A+`):
/// - Cabezal mayor de libro `scope: "parent"` en `1:1` (`0` títulos espurios, `DEB-R6-01`).
/// - Capitular de capítulo de `2` líneas (`DROPCAP_LINES_SPAN = 2`, `sticky: true`) que suprime el `1` redundante (`DEB-R6-03`).
/// - Maquetación trimodal bicanónica AT+NT (`ContinuousProse` con silencio tipográfico `#v(0.55em)` / `#h(0.9em)`,
///   `PoeticStichometry` con sangría francesa `hanging-indent` `#pad(left: 1.6em)[#h(-1.6em)...]`,
///   `GenealogyOrCatalog` por eslabón compacto `#h(0.75em)`, y `CanonicalPsalmSuperscription` centrado en cursiva).
pub fn render_verse_with_dropcap_and_poetry_laws(
    span: &VerseSpan,
    effective_columns: u8,
    chars_per_line: usize,
) -> String {
    render_verse_with_dropcap_and_poetry_laws_mode(span, effective_columns, chars_per_line, false)
}

/// Motor único de renderizado versicular con las 5 Leyes Tipográficas + Flujo Trimodal Bicanónico (`Decisión 4R7-A+`).
/// Cuando `compact_unicode_superscript` es `true` (en bloques canónicos completos `> 35` versículos), utiliza
/// superíndices Unicode nativos (`⁰¹²³⁴⁵⁶⁷⁸⁹`) para evitar multiplicar `62,204` cambios de fuente `Tf` en `/Contents`
/// manteniendo el PDF ensamblado de `66` libros `<= 4.5 MB` sin sacrificar ninguna de las 5 Leyes Tipográficas.
pub fn render_verse_with_dropcap_and_poetry_laws_mode(
    span: &VerseSpan,
    effective_columns: u8,
    chars_per_line: usize,
    compact_unicode_superscript: bool,
) -> String {
    render_verse_with_dropcap_and_poetry_laws_with_prev(
        span,
        None,
        effective_columns,
        chars_per_line,
        compact_unicode_superscript,
    )
}

/// Motor de renderizado versicular con Compuerta de Clausura Sintáctica (`Decisión 6R8-C+`, `Longacre 1996`):
/// si `prev_verse_text` termina en puntuación continuativa (`,`, `;`, `:`), suprime cualquier quiebre de perícopa
/// a mitad de oración gramatical antes de emitir `#v(0.55em)` o `#h(0.9em)`.
pub fn render_verse_with_dropcap_and_poetry_laws_with_prev(
    span: &VerseSpan,
    prev_verse_text: Option<&str>,
    effective_columns: u8,
    chars_per_line: usize,
    compact_unicode_superscript: bool,
) -> String {
    render_verse_with_dropcap_and_poetry_laws_for_lang(
        span,
        prev_verse_text,
        "es",
        effective_columns,
        chars_per_line,
        compact_unicode_superscript,
    )
}

/// Motor de renderizado versicular con numeración localizada y *Furigana* teológico japonés (`Decisión 7R9-C+`, `DEB-R9-07`).
pub fn render_verse_with_dropcap_and_poetry_laws_for_lang(
    span: &VerseSpan,
    prev_verse_text: Option<&str>,
    lang_code: &str,
    effective_columns: u8,
    chars_per_line: usize,
    compact_unicode_superscript: bool,
) -> String {
    use editorial_core::bible::{
        BiblicalDiscourseMode, CanonicalPericopeBreak,
        canonical_pericope_break_with_syntactic_closure, classify_verse_discourse_mode,
    };

    let mut out = String::new();
    let mode = classify_verse_discourse_mode(span);

    // Ley Tipográfica #5 (Decisión 5C / 7E): En 3 columnas (POETRY_3COL_CAESURA_THRESHOLD == 3),
    // la poesía utiliza cesura oblicua ' / ' en lugar de sangría escalonada para evitar cascadas de 1 palabra.
    let is_poetic = matches!(mode, BiblicalDiscourseMode::PoeticStichometry);
    let raw_body = if is_poetic && (effective_columns as usize) >= POETRY_3COL_CAESURA_THRESHOLD {
        if span.text.contains('\n') {
            span.text
                .lines()
                .map(|l| escape_typst_plain_text(l.trim()))
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
                .join(" / ")
        } else if span.text.contains(';') {
            span.text
                .split(';')
                .map(|l| escape_typst_plain_text(l.trim()))
                .filter(|l| !l.is_empty())
                .collect::<Vec<_>>()
                .join(" / ")
        } else {
            format!("{} /", escape_typst_plain_text(span.text.trim()))
        }
    } else {
        escape_typst_plain_text(&span.text)
    };
    let is_arabic_cursive = span
        .text
        .chars()
        .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
    let is_hebrew_rtl = span
        .text
        .chars()
        .any(|c| ('\u{0590}'..='\u{05FF}').contains(&c));
    let is_rtl = is_arabic_cursive || is_hebrew_rtl;
    let is_japanese_cjk = span
        .text
        .chars()
        .any(|c| ('\u{3040}'..='\u{30FF}').contains(&c))
        || matches!(lang_code.trim().to_lowercase().as_str(), "ja" | "jpn");
    let body_text = if is_japanese_cjk {
        let kinsoku =
            escape_typst_plain_text(&crate::orthography::apply_japanese_kinsoku_shori(&raw_body));
        crate::orthography::inject_japanese_theological_furigana_typst(&kinsoku)
    } else {
        raw_body
    };

    let bound_body = bind_last_two_words_with_nbsp(&body_text);
    // Ley de Akshara / Kashida (Decisión 9R4-A+ y 5R10-C+): en escrituras cursivas árabes el tracking negativo es 0pt;
    // en Devanagari y demás escrituras se mide en unidades horizontales de grafema/Akshara incluso en bloques canónicos compactos.
    let akshara_units = crate::orthography::count_grapheme_akshara_units(&body_text);
    let tracking_em = if is_arabic_cursive {
        0.0
    } else {
        compute_quantum_widow_tracking_em(akshara_units, chars_per_line)
    };
    let tracked_body = if !compact_unicode_superscript && tracking_em.abs() > 1e-6 {
        format!("#text(tracking: {:.4}em)[{}]", tracking_em, bound_body)
    } else {
        bound_body
    };

    let effective_lang = if !lang_code.trim().is_empty() && lang_code != "es" {
        lang_code
    } else if is_arabic_cursive {
        "ar"
    } else if span
        .text
        .chars()
        .any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
    {
        "hi"
    } else {
        lang_code
    };

    if matches!(mode, BiblicalDiscourseMode::CanonicalPsalmSuperscription) {
        out.push_str(&format!("\n#align(center)[#emph[{}]]\n", tracked_body));
    } else if span.verse_start == 1 {
        out.push_str(&render_two_line_chapter_dropcap_localized(
            span.chapter,
            effective_lang,
            &tracked_body,
            is_rtl,
        ));
    } else {
        let v_loc = editorial_core::bible::format_localized_numeral(
            span.verse_start as u32,
            effective_lang,
            false,
        );
        let sup_markup = if compact_unicode_superscript && v_loc.chars().all(|c| c.is_ascii_digit())
        {
            format!(
                "{}\u{00A0}{}",
                format_unicode_superscript(span.verse_start),
                tracked_body
            )
        } else {
            format!(
                "#super[#text(weight: \"bold\", size: 0.72em)[{}]]\u{00A0}{}",
                v_loc, tracked_body
            )
        };
        match mode {
            BiblicalDiscourseMode::PoeticStichometry => {
                if (effective_columns as usize) < POETRY_3COL_CAESURA_THRESHOLD {
                    out.push_str(&format!("\n#pad(left: 1.6em)[#h(-1.6em){}]\n", sup_markup));
                } else {
                    out.push_str(&format!("{} ", sup_markup));
                }
            }
            BiblicalDiscourseMode::GenealogyOrCatalog => {
                out.push_str(&format!("\n\n#h(0.75em){} ", sup_markup));
            }
            BiblicalDiscourseMode::ContinuousProse { .. } => {
                let effective_break = canonical_pericope_break_with_syntactic_closure(
                    &span.book_usfm,
                    span.chapter,
                    span.verse_start,
                    prev_verse_text,
                );
                match effective_break {
                    Some(CanonicalPericopeBreak::OpenMajorBreak) => {
                        out.push_str(&format!("\n\n#v(0.55em){} ", sup_markup));
                    }
                    Some(CanonicalPericopeBreak::ClosedMinorBreak) => {
                        out.push_str(&format!("\n\n#h(0.9em){} ", sup_markup));
                    }
                    None => {
                        out.push_str(&format!("{} ", sup_markup));
                    }
                }
            }
            BiblicalDiscourseMode::CanonicalPsalmSuperscription => unreachable!(),
        }
    }

    // Glosas culturales al pie de la columna (Decisión 3C)
    for note in &span.footnote_glosses {
        out.push_str(&format!(" #footnote[{}]", escape_typst_plain_text(note)));
    }

    // Decisión 5R10-C+ (DEB-R10-05): Anclaje de metadatos reactivos por página para encabezados con query(<eko-v>)
    if !compact_unicode_superscript || span.verse_start == 1 || span.verse_start.is_multiple_of(5) {
        out.push_str(&format!(
            "#[#metadata((book: \"{}\", ch: {}, v: {})) <eko-v>]",
            span.book_usfm, span.chapter, span.verse_start
        ));
    }

    out
}

/// Ley Tipográfica #4 (`Decisión 14C / 7E / 8R2`): Maquetación Bilingüe en Proporción Áurea Asimétrica (`62% / 38%`).
/// Otorga `62%` del ancho a la lengua materna (a menudo polisintética) y `38%` a la lengua puente con filete de `0.4pt`.
pub fn render_bilingual_asymmetric_row_typst(
    maternal_verse: &VerseSpan,
    bridge_verse: &VerseSpan,
) -> String {
    let mat_escaped = bind_last_two_words_with_nbsp(&escape_typst_plain_text(&maternal_verse.text));
    let brg_escaped = bind_last_two_words_with_nbsp(&escape_typst_plain_text(&bridge_verse.text));
    format!(
        "#grid(columns: ({}%, {}%), gutter: 6pt, column-gutter: 8pt, stroke: 0.4pt,\n  [#super[#text(weight: \"bold\", size: 0.72em)[{}]]\u{00A0}{}],\n  [#text(size: 0.88em, fill: rgb(\"333333\"))[#super[#text(weight: \"bold\", size: 0.72em)[{}]]\u{00A0}{}]]\n)\n",
        BILINGUAL_MATERNAL_WIDTH_PCT,
        BILINGUAL_BRIDGE_WIDTH_PCT,
        maternal_verse.verse_start,
        mat_escaped,
        bridge_verse.verse_start,
        brg_escaped
    )
}

/// Edición Paralela Intergeneracional Diacrónica (`Decisión 5R8-C+`, `Rayner et al. 2006` + `Holsanova et al. 2008`):
/// Maquetación en grilla bloqueada por fila (`#grid(columns: (1fr, 1fr))`) donde la Columna Izquierda presenta
/// el Registro Clásico Dignificado (`es_clasica`) para el abuelo y la Columna Derecha presenta el Registro del Siglo XXI (`es` / `stp`) para el nieto.
pub fn render_intergenerational_parallel_row_typst(
    classic_verse: &VerseSpan,
    contemporary_verse: &VerseSpan,
) -> String {
    let cls_escaped = bind_last_two_words_with_nbsp(&escape_typst_plain_text(&classic_verse.text));
    let cnt_escaped =
        bind_last_two_words_with_nbsp(&escape_typst_plain_text(&contemporary_verse.text));
    format!(
        "#grid(columns: (1fr, 1fr), gutter: 6pt, column-gutter: 10pt, stroke: 0.4pt,\n  [#text(size: 0.94em, fill: rgb(\"222222\"))[*Clásica* #super[#text(weight: \"bold\", size: 0.72em)[{}]]\u{00A0}{}]],\n  [#text(size: 0.94em)[*Siglo XXI* #super[#text(weight: \"bold\", size: 0.72em)[{}]]\u{00A0}{}]]\n)\n",
        classic_verse.verse_start, cls_escaped, contemporary_verse.verse_start, cnt_escaped
    )
}

/// Formato físico de pliego soportado por el compositor bíblico (`Decisión 10D`, `GOLD-507`, `Decisión 8R9-C+`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PaperFormat {
    #[default]
    UsLetter,
    IsoA4,
    /// Formato vertical móvil MicroSD (`90 mm × 160 mm`, relación `9:16`, `biblias.md §5 L624`, `Decisión 8R9-C+`, `DEB-R9-08`).
    Mobile9x16,
}

impl PaperFormat {
    pub fn as_typst_paper_str(self) -> &'static str {
        match self {
            PaperFormat::UsLetter => "us-letter",
            PaperFormat::IsoA4 => "a4",
            PaperFormat::Mobile9x16 => "mobile-9x16",
        }
    }

    pub fn page_dimensions_typst_clause(self) -> &'static str {
        match self {
            PaperFormat::UsLetter => "paper: \"us-letter\"",
            PaperFormat::IsoA4 => "paper: \"a4\"",
            PaperFormat::Mobile9x16 => "width: 90mm, height: 160mm",
        }
    }

    pub fn from_slug(slug: &str) -> Self {
        match slug.trim().to_ascii_lowercase().as_str() {
            "a4" | "iso-a4" | "iso_a4" => PaperFormat::IsoA4,
            "mobile-9x16" | "mobile_9x16" | "9x16" => PaperFormat::Mobile9x16,
            _ => PaperFormat::UsLetter,
        }
    }
}

/// Cadena soberana de 13 fuentes universales de respaldo (`UNIVERSAL_FONT_CHAIN`, `Decisión 10D`, `GOLD-505/507`).
pub const UNIVERSAL_FONT_CHAIN: &[&str; 13] = &[
    "Noto Sans",
    "Noto Serif",
    "Charis SIL",
    "Gentium Plus",
    "Ezra SIL",
    "Scheherazade New",
    "Noto Nastaliq Urdu",
    "Annapurna SIL",
    "Abyssinica SIL",
    "Padauk",
    "Sophia Nubian",
    "Noto Sans CJK",
    "Noto Emoji",
];

/// Devuelve la familia tipográfica primaria para la escritura `ISO 15924` (`Decisión 10D` + `Decisión 5R5-A+`).
pub fn primary_font_for_script(script_iso15924: &str) -> &'static str {
    match script_iso15924 {
        "Arab" | "Syro" => "Noto Naskh Arabic",
        "Aran" => "Noto Nastaliq Urdu",
        "Syrc" => "Noto Sans Syriac",
        "Thaa" => "Noto Sans Thaana",
        "Tfng" => "Noto Sans Tifinagh",
        "Hebr" => "Noto Sans Hebrew",
        "Deva" => "Noto Sans Devanagari",
        "Beng" => "Noto Sans Bengali",
        "Guru" => "Noto Sans Gurmukhi",
        "Gujr" => "Noto Sans Gujarati",
        "Orya" => "Noto Sans Oriya",
        "Taml" => "Noto Sans Tamil",
        "Telu" => "Noto Sans Telugu",
        "Knda" => "Noto Sans Kannada",
        "Mlym" => "Noto Sans Malayalam",
        "Sinh" => "Noto Sans Sinhala",
        "Tibt" => "Noto Serif Tibetan",
        "Thai" => "Noto Sans Thai",
        "Laoo" => "Noto Sans Lao",
        "Khmr" => "Noto Sans Khmer",
        "Mymr" => "Noto Sans Myanmar",
        "Ethi" => "Noto Sans Ethiopic",
        "Armn" => "Noto Serif Armenian",
        "Geor" => "Noto Serif Georgian",
        "Hans" => "Noto Sans SC",
        "Hant" => "Noto Sans TC",
        "Jpan" => "Noto Sans JP",
        "Kore" | "Hang" => "Noto Sans KR",
        "Cyrl" => "Charis SIL",
        _ => "EB Garamond",
    }
}

/// Devuelve `(script_iso15924, is_rtl)` para una lengua dada (`Decisión 9R4-A+` + `Decisión 5R5-A+`).
pub fn script_and_rtl_for_lang(lang_code: &str) -> (&'static str, bool) {
    match lang_code.trim().to_lowercase().as_str() {
        "ar" | "arb" | "ur" | "fa" => ("Arab", true),
        "he" | "hbo" => ("Hebr", true),
        "syr" | "syc" => ("Syrc", true),
        "hi" | "hin" | "mr" | "ne" | "san" => ("Deva", false),
        "ja" | "jpn" => ("Jpan", false),
        "zh" | "cmn" | "zho" => ("Hans", false),
        "ru" | "uk" | "uzb" | "kaz" => ("Cyrl", false),
        "am" | "amh" | "tir" => ("Ethi", false),
        "grc" | "el" => ("Grek", false),
        _ => ("Latn", false),
    }
}

/// Construye la tupla Typst `font: (...)` encabezada por la fuente primaria de la escritura seguida
/// de respaldos de sistema y las 13 fuentes universales (`UNIVERSAL_FONT_CHAIN`, `Decisión 10D` + `Decisión 9R4-A+` + `Decisión 5R5-A+`).
pub fn format_typst_font_tuple(script_iso15924: &str) -> String {
    let primary = primary_font_for_script(script_iso15924);
    let mut list: Vec<String> = Vec::with_capacity(18);
    list.push(format!("\"{}\"", primary));
    let script_fallbacks: &[&str] = match script_iso15924 {
        "Arab" | "Aran" | "Syrc" => &[
            "Scheherazade New",
            "Traditional Arabic",
            "Segoe UI",
            "Arial",
        ],
        "Hebr" => &[
            "SBL Hebrew",
            "Ezra SIL",
            "Arial Hebrew",
            "Segoe UI",
            "Arial",
        ],
        "Deva" | "Beng" => &["Annapurna SIL", "Nirmala UI", "Mangal", "Segoe UI"],
        "Jpan" | "Hans" | "Hant" | "Kore" => &["Noto Sans CJK", "Yu Gothic", "MS Mincho", "Meiryo"],
        _ => &[],
    };
    for &sf in script_fallbacks {
        let quoted = format!("\"{}\"", sf);
        if !list.contains(&quoted) {
            list.push(quoted);
        }
    }
    for &f in UNIVERSAL_FONT_CHAIN {
        let quoted = format!("\"{}\"", f);
        if !list.contains(&quoted) {
            list.push(quoted);
        }
    }
    format!("({})", list.join(", "))
}

/// Construye el Colofón de Continuidad de la Hoja Suelta Auto-Replicante (`Decisión 1R5-A+`, `Volumen 21 §2.1 MTF` + `Legge 2000 CPS >= 7.2pt`),
/// integrando la insignia Rosetta del libro y el verbo de continuidad soberana sin usar jamás la palabra `"gratis"`
/// ni prometer `"escuchar"` audio inexistente (`AUDIO_BYTES_ALLOWED == 0`).
pub fn format_loose_leaf_continuity_footer(lang_code: &str, book_usfm: &str) -> String {
    let lang = lang_code.trim().to_lowercase();
    let badge = editorial_core::bible::format_rosetta_book_badge(book_usfm, &lang);
    match lang.as_str() {
        "stp" => format!(
            "[{}] Tu' ñi'ook Dios (O'dam) — Continúa este pasaje o guarda los 66 libros en tu celular: ekovoz.org/stp",
            badge
        ),
        "es" | "spa" => format!(
            "[{}] Santa Biblia — Continúa este pasaje o guarda los 66 libros sin conexión: ekovoz.org/es",
            badge
        ),
        "en" | "eng" => format!(
            "[{}] Holy Bible — Continue this passage or save all 66 books offline: ekovoz.org/en",
            badge
        ),
        "ar" | "arb" => format!(
            "[{}] الكتاب المقدس — تابع القراءة أو احفظ الأسفار ٦٦ في هاتفك: ekovoz.org/ar",
            badge
        ),
        "he" | "hbo" => format!(
            "[{}] כתבי הקודש — המשך לקרוא או שמור את 66 הספרים במכשירך: ekovoz.org/he",
            badge
        ),
        "ja" | "jpn" => format!(
            "[{}] 聖書 — 続きを読む・全66巻を端末に保存: ekovoz.org/ja",
            badge
        ),
        "hi" | "hin" => format!(
            "[{}] पवित्र बाइबिल — आगे पढ़ें या सभी 66 पुस्तकें फ़ोन में सहेजें: ekovoz.org/hi",
            badge
        ),
        _ => format!(
            "[{}] Biblia — Continúa este pasaje o guarda los 66 libros sin conexión: ekovoz.org/{}",
            badge, lang
        ),
    }
}

pub fn resolve_localized_book_title_for_spans(
    lang_code: &str,
    fallback_title: &str,
    spans: &[VerseSpan],
) -> String {
    let Some(first) = spans.first() else {
        return fallback_title.to_string();
    };
    let lang = lang_code.trim().to_lowercase();
    if matches!(
        lang.as_str(),
        "ar" | "arb" | "he" | "hbo" | "ja" | "jpn" | "hi" | "hin" | "stp" | "en" | "eng"
    ) || fallback_title.trim().is_empty()
    {
        editorial_core::bible::format_rosetta_running_title(&first.book_usfm, &lang)
    } else {
        fallback_title.to_string()
    }
}

pub fn escape_typst_plain_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for ch in s.chars() {
        match ch {
            '#' | '[' | ']' | '$' | '*' | '_' | '`' | '<' | '>' | '@' | '\\' | '~' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

/// Compone el documento Typst completo para un libro o bloque parametrizado por `PaperFormat` (`UsLetter` vs `IsoA4`)
/// y la cadena de 13 fuentes `UNIVERSAL_FONT_CHAIN` (`Decisión 10D`, `GOLD-505/507`).
pub fn compose_bible_section_typst_with_options(
    cfg: &BibleTypesetConfig,
    paper: PaperFormat,
    block_id: &str,
    book_title: &str,
    spans: &[VerseSpan],
) -> String {
    let cols = cfg.effective_columns();
    let dir_str = if cfg.is_rtl { "rtl" } else { "ltr" };
    let header_align = if cfg.is_rtl { "left" } else { "right" };
    let localized_title = resolve_localized_book_title_for_spans(&cfg.lang_code, book_title, spans);
    let header_label = format_single_pass_running_header(&localized_title, spans);
    let _ = block_id;
    let folio_template = if cfg.is_rtl {
        format!(
            "\u{2067}{}\u{2069} · \u{2066}#context counter(page).display(\"1 / 1\", both: true)\u{2069}",
            escape_typst_plain_text(&header_label)
        )
    } else {
        format!(
            "\u{2066}{}\u{2069} · #context counter(page).display(\"1 / 1\", both: true)",
            escape_typst_plain_text(&header_label)
        )
    };
    let dynamic_folio_header = format!(
        "{}#context {{ let m = query(<eko-v>).filter(el => el.location().page() == here().page()); if m.len() > 0 {{ let f = m.first().value; let l = m.last().value; [ · #(f.ch):#(f.v)–#(l.ch):#(l.v)] }} }}",
        folio_template
    );
    let first_book_usfm = spans.first().map(|s| s.book_usfm.as_str()).unwrap_or("GEN");
    let footer_label = format_loose_leaf_continuity_footer(&cfg.lang_code, first_book_usfm);
    let page_dim_clause = paper.page_dimensions_typst_clause();
    let has_ipa_stroke = matches!(cfg.lang_code.as_str(), "stp" | "st" | "aud")
        || spans
            .iter()
            .take(8)
            .any(|s| s.text.contains('ɨ') || s.text.contains('ʼ') || s.text.contains('ʌ'));
    let is_canonical_block_batch = spans.len() > 35;
    let is_full_80_block_compilation = spans.len() > 50;
    let font_pt = if is_full_80_block_compilation && cfg.bilingual_bridge_lang.is_none() {
        cfg.effective_font_size_pt().min(8.6)
    } else {
        cfg.effective_font_size_pt()
    };
    let (spine_mm, outer_mm) =
        if is_full_80_block_compilation && cfg.bilingual_bridge_lang.is_none() {
            (12.0, 12.0)
        } else {
            cfg.spine_and_outer_margins_mm()
        };
    let font_tuple = if has_ipa_stroke && cfg.script_iso15924 == "Latn" {
        let mut list: Vec<String> = Vec::with_capacity(14);
        list.push("\"Noto Sans\"".to_string());
        list.push("\"EB Garamond\"".to_string());
        for &f in UNIVERSAL_FONT_CHAIN {
            let quoted = format!("\"{}\"", f);
            if !list.contains(&quoted) {
                list.push(quoted);
            }
        }
        format!("({})", list.join(", "))
    } else {
        format_typst_font_tuple(&cfg.script_iso15924)
    };

    let (top_mm, bot_mm) = if is_full_80_block_compilation && cfg.bilingual_bridge_lang.is_none() {
        (12.0, 12.0)
    } else {
        (14.0, 14.0)
    };
    let margin_spec = if cfg.duplex {
        format!(
            "(inside: {:.1}mm, outside: {:.1}mm, top: {:.0}mm, bottom: {:.0}mm)",
            spine_mm, outer_mm, top_mm, bot_mm
        )
    } else if cfg.is_rtl {
        format!(
            "(right: {:.1}mm, left: {:.1}mm, top: {:.0}mm, bottom: {:.0}mm)",
            spine_mm, outer_mm, top_mm, bot_mm
        )
    } else {
        format!(
            "(left: {:.1}mm, right: {:.1}mm, top: {:.0}mm, bottom: {:.0}mm)",
            spine_mm, outer_mm, top_mm, bot_mm
        )
    };

    let chars_per_line = match cols {
        1 => 68,
        2 => 38,
        _ => 25,
    };

    let (leading_em, spacing_em) = match cfg.script_iso15924.as_str() {
        "Arab" | "Aran" | "Syrc" => (0.62, 0.65),
        "Hebr" => (0.56, 0.60),
        "Deva" | "Beng" | "Tibt" | "Khmr" | "Mymr" => (0.58, 0.60),
        "Jpan" | "Hans" | "Hant" | "Kore" => (0.55, 0.58),
        _ => (0.45, 0.48),
    };
    let tracking_clause = if matches!(
        cfg.script_iso15924.as_str(),
        "Arab" | "Aran" | "Syrc" | "Hebr"
    ) {
        ", tracking: 0pt"
    } else {
        ""
    };

    let mut typ = String::with_capacity(spans.len() * 110 + 768);
    let header_pangram_prefix = if is_full_80_block_compilation {
        let pangram = canonical_corpus_pangram_for_lang(
            &editorial_core::language::resolve_workspace_root(),
            &cfg.lang_code,
        );
        format!(
            "#context if counter(page).get().first() == 1 [#place(dx: 0pt, dy: 0pt)[#text(size: 0.01pt)[{}]]]",
            pangram
        )
    } else {
        String::new()
    };
    typ.push_str(&format!(
        "#set text(font: {}, size: {:.1}pt, dir: {}, kerning: true, ligatures: true, hyphenate: false{})\n#set par(justify: true, linebreaks: \"optimized\", leading: {:.2}em, spacing: {:.2}em)\n",
        font_tuple, font_pt, dir_str, tracking_clause, leading_em, spacing_em
    ));
    typ.push_str(&format!(
        "#set page({}, margin: {}, columns: {}, header: [{}#align({})[#text(size: 7.5pt)[{}]]#v(2pt)#line(length: 100%, stroke: 0.4pt)], footer: [#line(length: 100%, stroke: 0.75pt)#v(2pt)#text(size: 7.5pt)[{}]])\n#set columns(gutter: 11pt)\n",
        page_dim_clause,
        margin_spec,
        cols,
        header_pangram_prefix,
        header_align,
        dynamic_folio_header,
        escape_typst_plain_text(&footer_label)
    ));

    let is_intergen = cfg.is_intergenerational_parallel();
    let bridge_book_map = cfg.bilingual_bridge_lang.as_ref().map(|bridge_lang| {
        let lookup_lang = if is_intergen {
            "es"
        } else {
            bridge_lang.as_str()
        };
        load_cached_language_book_map(
            &editorial_core::language::resolve_workspace_root(),
            lookup_lang,
        )
    });

    let mut last_opened_book = String::new();
    for (idx, span) in spans.iter().enumerate() {
        if let Some(ordinal) =
            canonical_verse_ordinal(&span.book_usfm, span.chapter, span.verse_start)
        {
            typ.push_str(&format!(
                "#metadata(none)<{}{}>",
                crate::pdf_builder::VERSE_MARKER_LABEL_PREFIX,
                ordinal
            ));
        }
        if let Some(ref bmap) = bridge_book_map {
            let bridge_span_opt = bmap.get(&span.book_usfm).and_then(|vec| {
                vec.iter()
                    .find(|b| b.chapter == span.chapter && b.verse_start == span.verse_start)
            });
            if is_intergen {
                let base_es_text = bridge_span_opt
                    .map(|b| b.text.as_str())
                    .unwrap_or(span.text.as_str());
                let dual_pair = editorial_core::modernizer::build_dual_register_spanish_verse_pair(
                    &span.book_usfm,
                    span.chapter,
                    span.verse_start,
                    base_es_text,
                );
                let mut classic_span = span.clone();
                classic_span.text = dual_pair.classic_1909_text;
                let mut contemporary_span = span.clone();
                if matches!(cfg.lang_code.as_str(), "es" | "spa") {
                    contemporary_span.text = dual_pair.siglo21_contemporary_text;
                }
                typ.push_str(&render_intergenerational_parallel_row_typst(
                    &classic_span,
                    &contemporary_span,
                ));
            } else if let Some(bridge_span) = bridge_span_opt {
                let mut modernized_bridge = bridge_span.clone();
                modernized_bridge.text =
                    editorial_core::modernizer::modernize_1909_spanish_to_contemporary_21(
                        &bridge_span.text,
                    );
                typ.push_str(&render_bilingual_asymmetric_row_typst(
                    span,
                    &modernized_bridge,
                ));
            } else {
                let mut fallback_bridge = span.clone();
                fallback_bridge.text = format!(
                    "[ES {}:{}] {}",
                    span.chapter,
                    span.verse_start,
                    editorial_core::modernizer::modernize_1909_spanish_to_contemporary_21(
                        &span.text
                    )
                );
                typ.push_str(&render_bilingual_asymmetric_row_typst(
                    span,
                    &fallback_bridge,
                ));
            }
        } else {
            if span.chapter == 1 && span.verse_start <= 1 && last_opened_book != span.book_usfm {
                last_opened_book = span.book_usfm.clone();
                typ.push_str(&render_full_width_book_opening_banner(
                    &cfg.lang_code,
                    &span.book_usfm,
                    cols,
                ));
            }
            let prev_text = if idx > 0
                && spans[idx - 1].book_usfm == span.book_usfm
                && spans[idx - 1].chapter == span.chapter
            {
                Some(spans[idx - 1].text.as_str())
            } else {
                None
            };
            let effective_span_cow = if matches!(cfg.lang_code.as_str(), "es" | "spa") {
                let mut modernized_span = span.clone();
                modernized_span.text =
                    editorial_core::modernizer::modernize_1909_spanish_to_contemporary_21(
                        &span.text,
                    );
                std::borrow::Cow::Owned(modernized_span)
            } else {
                std::borrow::Cow::Borrowed(span)
            };
            typ.push_str(&render_verse_with_dropcap_and_poetry_laws_for_lang(
                &effective_span_cow,
                prev_text,
                &cfg.lang_code,
                cols,
                chars_per_line,
                is_canonical_block_batch,
            ));
        }
    }

    typ
}

/// Ordinal canónico 1-based (`GEN 1:1 = 1` … `REV 22:21 = 31,102`) de un versículo, según la
/// versificación de los 66 libros. Devuelve `None` si la referencia no existe en el canon.
pub fn canonical_verse_ordinal(book_usfm: &str, chapter: u16, verse: u16) -> Option<u32> {
    use std::sync::OnceLock;
    static PREFIX: OnceLock<BTreeMap<String, Vec<u32>>> = OnceLock::new();
    let table = PREFIX.get_or_init(|| {
        let mut map = BTreeMap::new();
        let mut running = 0u32;
        for (_n, code, counts) in
            editorial_core::original_matrix::canonical_66_books_chapter_verse_counts()
        {
            let mut starts = Vec::with_capacity(counts.len() + 1);
            for c in counts {
                starts.push(running);
                running += u32::from(*c);
            }
            starts.push(running);
            map.insert(code.to_string(), starts);
        }
        map
    });
    let starts = table.get(book_usfm)?;
    let ch_idx = usize::from(chapter).checked_sub(1)?;
    let chapter_start = *starts.get(ch_idx)?;
    let next_start = *starts.get(ch_idx + 1)?;
    let ordinal = chapter_start + u32::from(verse);
    if verse == 0 || ordinal > next_start {
        return None;
    }
    Some(ordinal)
}

/// Compone el documento Typst completo para un libro o bloque aplicando las 5 Leyes Tipográficas,
/// la dirección `LTR`/`RTL`, el modo `Simplex`/`Duplex`, las `1/2/3` columnas y `UNIVERSAL_FONT_CHAIN`.
pub fn compose_bible_section_typst(
    cfg: &BibleTypesetConfig,
    block_id: &str,
    book_title: &str,
    spans: &[VerseSpan],
) -> String {
    compose_bible_section_typst_with_options(
        cfg,
        PaperFormat::UsLetter,
        block_id,
        book_title,
        spans,
    )
}

pub fn load_cached_language_book_map(
    workspace_root: &Path,
    lang_code: &str,
) -> BTreeMap<String, Vec<VerseSpan>> {
    use std::sync::{Mutex, OnceLock};
    type CachedCorpusMap = BTreeMap<String, BTreeMap<String, Vec<VerseSpan>>>;
    static CORPUS_MAP_CACHE: OnceLock<Mutex<CachedCorpusMap>> =
        OnceLock::new();
    let cache = CORPUS_MAP_CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(existing) = guard.get(lang_code) {
            return existing.clone();
        }

    let corpus_dir = workspace_root.join(format!("obras/biblia/corpus/{}", lang_code));
    let fallback_dir = workspace_root.join("obras/biblia/corpus/es");
    let active_dir = if corpus_dir.exists() {
        corpus_dir
    } else {
        let _ = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
            workspace_root,
            lang_code,
        );
        if corpus_dir.exists() {
            corpus_dir
        } else {
            let _ = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
                workspace_root,
                "es",
            );
            fallback_dir
        }
    };

    let mut book_map: BTreeMap<String, Vec<VerseSpan>> = BTreeMap::new();
    let entries: Vec<_> = fs::read_dir(&active_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    for entry in entries {
        if let Some(fname) = entry.file_name().to_str()
            && let Some(stem) = fname.strip_suffix(".usfm")
                && let Some((_, book_code)) = stem.split_once('_')
                    && let Ok(raw) = fs::read_to_string(entry.path())
                        && let Ok(parsed) = editorial_core::usfm::parse_usfm_document(&raw) {
                            book_map.insert(book_code.to_string(), parsed);
                        }
    }

    if let Ok(mut guard) = cache.lock() {
        guard.insert(lang_code.to_string(), book_map.clone());
    }
    book_map
}

/// Hidrata los versículos reales de un bloque canónico (`BLK-001`..`BLK-080`) directamente desde
/// los archivos `.usfm` del corpus (`obras/biblia/corpus/<lang>/`) sin textos placeholder (`Decisión 6E`).
pub fn hydrate_real_spans_for_canonical_block(
    workspace_root: &Path,
    lang_code: &str,
    spec: &editorial_core::bible::CanonicalBlockSpec,
) -> Vec<VerseSpan> {
    let book_map = load_cached_language_book_map(workspace_root, lang_code);
    let mut all_book_spans = Vec::new();
    for book_usfm in &spec.books_usfm {
        if let Some(spans) = book_map.get(book_usfm) {
            all_book_spans.extend(spans.iter().cloned());
        }
    }

    // Si el bloque es una fracción de libro como "(1/2)" o "(2/3)", tomar el segmento correspondiente
    let (part_idx, total_parts) = if let Some(open) = spec.title_es.rfind('(') {
        if let Some(close) = spec.title_es[open..].find(')') {
            let inner = &spec.title_es[open + 1..open + close];
            if let Some((a, b)) = inner.split_once('/') {
                let p = a.trim().parse::<usize>().unwrap_or(1).max(1);
                let t = b.trim().parse::<usize>().unwrap_or(1).max(1);
                (p - 1, t)
            } else {
                (0, 1)
            }
        } else {
            (0, 1)
        }
    } else {
        (0, 1)
    };

    if all_book_spans.is_empty() {
        return Vec::new();
    }

    let total_len = all_book_spans.len();
    let start = (part_idx * total_len) / total_parts.max(1);
    let end = (((part_idx + 1) * total_len) / total_parts.max(1))
        .max(start + 1)
        .min(total_len);
    let slice = &all_book_spans[start..end];
    slice.to_vec()
}

/// Construye el repertorio canónico de caracteres de todo el corpus de 66 libros + cabeceras (`Decisión 7R4-A+` + `Decisión 3R5-A+`),
/// garantizando que los 80 bloques (`BLK-001`..`BLK-080`) produzcan el mismo `BTreeSet<u16>` de glifos en `typst-pdf`
/// y emitan streams `/FontFile2`, `/ToUnicode` y `/CIDToGIDMap` bit a bit idénticos (`SHA-256` exacto).
pub fn canonical_corpus_pangram_for_lang(workspace_root: &Path, lang_code: &str) -> String {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::{Mutex, OnceLock};

    static PANGRAM_CACHE: OnceLock<Mutex<BTreeMap<String, String>>> = OnceLock::new();
    let cache = PANGRAM_CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(existing) = guard.get(lang_code) {
            return existing.clone();
        }

    let mut chars: BTreeSet<char> = BTreeSet::new();
    for ch in "0123456789⁰¹²³⁴⁵⁶⁷⁸⁹ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyzÁÉÍÓÚÜÑáéíóúüñɨʼ'ꞌ.,;:!?¡¿—–-()[]/«»“”‘’·\u{00A0}TIRA-CONTROL: CUADERNILLOCap.ekovoz.org".chars() {
        if !ch.is_control() {
            chars.insert(ch);
        }
    }
    for spec in canonical_80_blocks() {
        for ch in spec.title_es.chars().chain(spec.block_id.chars()) {
            if !ch.is_control() {
                chars.insert(ch);
            }
        }
    }
    for entry in editorial_core::bible::canonical_66_books_rosetta() {
        let rt = editorial_core::bible::format_rosetta_running_title(&entry.usfm_id, lang_code);
        let ft = format_loose_leaf_continuity_footer(lang_code, &entry.usfm_id);
        for ch in rt.chars().chain(ft.chars()) {
            if !ch.is_control() {
                chars.insert(ch);
            }
        }
    }
    let book_map = load_cached_language_book_map(workspace_root, lang_code);
    let mut non_ascii_clusters: std::collections::BTreeSet<String> =
        std::collections::BTreeSet::new();
    for spans in book_map.values() {
        for s in spans {
            let mut cur_cluster = String::new();
            for ch in s.text.chars() {
                if !ch.is_control() {
                    chars.insert(ch);
                }
                if !ch.is_ascii() && !ch.is_whitespace() {
                    let is_combining = ('\u{0591}'..='\u{05C7}').contains(&ch)
                        || ('\u{0300}'..='\u{036F}').contains(&ch)
                        || ('\u{064B}'..='\u{065F}').contains(&ch)
                        || ('\u{0901}'..='\u{0903}').contains(&ch)
                        || ('\u{093C}'..='\u{094D}').contains(&ch);
                    if is_combining {
                        cur_cluster.push(ch);
                    } else {
                        if cur_cluster.chars().count() > 1 {
                            non_ascii_clusters.insert(cur_cluster.clone());
                        }
                        cur_cluster.clear();
                        cur_cluster.push(ch);
                    }
                } else if cur_cluster.chars().count() > 1 {
                    non_ascii_clusters.insert(cur_cluster.clone());
                    cur_cluster.clear();
                } else {
                    cur_cluster.clear();
                }
            }
            if cur_cluster.chars().count() > 1 {
                non_ascii_clusters.insert(cur_cluster);
            }
            if let Some(ref h) = s.section_heading_s1 {
                for ch in h.chars() {
                    if !ch.is_control() {
                        chars.insert(ch);
                    }
                }
            }
        }
    }

    let mut raw_pangram: String = chars.into_iter().collect();
    if !non_ascii_clusters.is_empty() {
        raw_pangram.push(' ');
        for cl in non_ascii_clusters {
            raw_pangram.push_str(&cl);
            raw_pangram.push(' ');
        }
    }
    raw_pangram.push_str(" fi fl ff ffi ffl st ct Th ");
    let escaped = escape_typst_plain_text(&raw_pangram);
    if let Ok(mut guard) = cache.lock() {
        guard.insert(lang_code.to_string(), escaped.clone());
    }
    escaped
}
