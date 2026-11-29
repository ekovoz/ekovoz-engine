//! Los 8 Candados Deterministas de la Biblia Soberana ($\mathcal{P}_1..\mathcal{P}_8$, `@req[BIB-V2-03]`, `D8-V2`).
//! Incluye la reparación de raíz de `Lock P8 MACULA` eliminando la guarda defectuosa `if ag_pos < pat_pos` (`DEB-V2-03`).

use std::path::Path;

editorial_core::enforces_here!(
    "REQ-BIB-016",
    "9C",
    "20C",
    "21C",
    "26C",
    "40C",
    "43C",
    "44C",
    "D8-V2"
);

/// Ámbito de auditoría para el filtro `Anti-Leak` ($\mathcal{P}_5$, `Decisión 44C`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditScope {
    VerseText,
    PackageEnvelope,
}

/// Reporte de los 8 Candados Deterministas de la Biblia ($\mathcal{P}_1..\mathcal{P}_8$).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BibleEightLocksReport {
    pub p1_cardinality_and_license: bool,
    pub p2_zero_truncation_and_pda_quotes: bool,
    pub p3_intergenerational_core_readability: bool,
    pub p4_strong_onomasticon_and_realia: bool,
    pub p5_scope_aware_anti_leak: bool,
    pub p6_opentype_shaping_zero_notdef: bool,
    pub p7_quotient_q31_sauvola_ink_density: bool,
    pub p8_two_stage_agent_patient_macula: bool,
}

impl BibleEightLocksReport {
    pub fn all_passed(&self) -> bool {
        self.p1_cardinality_and_license
            && self.p2_zero_truncation_and_pda_quotes
            && self.p3_intergenerational_core_readability
            && self.p4_strong_onomasticon_and_realia
            && self.p5_scope_aware_anti_leak
            && self.p6_opentype_shaping_zero_notdef
            && self.p7_quotient_q31_sauvola_ink_density
            && self.p8_two_stage_agent_patient_macula
    }
}

/// Candado $\mathcal{P}_1$: Cardinalidad Planetaria (`7,164` lenguas vivas, `380` sub-clústeres,
/// `66` libros, `1,189` capítulos, `31,102` versículos, `80` bloques), `0 Bytes Audio`, `0 Bytes JPG`
/// y rechazo estricto de licencias `-ND`.
pub fn verify_lock_p1_cardinality_and_license(workspace_root: &Path) -> Result<(), String> {
    use editorial_core::bible_constants::*;
    use editorial_core::language::MasterLanguageCatalog;
    use editorial_core::manifest::WorkManifest;
    use editorial_core::polyglot::ensure_canonical_indices_part1;

    let catalog = MasterLanguageCatalog::ensure_and_load(workspace_root)?;
    let nibble_verified =
        editorial_core::polyglot::verify_iso639_3_region_nibble_invariants(&catalog)?;
    if nibble_verified != LIVING_LANGUAGES_ISO639_3
        || catalog.total_living_languages() != LIVING_LANGUAGES_ISO639_3
    {
        return Err(format!(
            "P1 failure: expected {} living languages (nibble_verified={}), got {}",
            LIVING_LANGUAGES_ISO639_3,
            nibble_verified,
            catalog.total_living_languages()
        ));
    }
    if catalog.total_subclades() != PHYLOGENETIC_SUBCLADES_COUNT {
        return Err(format!(
            "P1 failure: expected {} phylogenetic subclades, got {}",
            PHYLOGENETIC_SUBCLADES_COUNT,
            catalog.total_subclades()
        ));
    }

    let (canon, _, _, _) = ensure_canonical_indices_part1(workspace_root)?;
    if canon.total_books != CANONICAL_BOOKS_COUNT
        || canon.total_chapters != CANONICAL_CHAPTERS_COUNT
        || canon.total_verses != CANONICAL_VERSES_COUNT
        || canon.audio_bytes_allowed != 0
        || canon.jpg_raster_bytes_allowed != 0
    {
        return Err(
            "P1 failure: canonical Bible counts or zero-audio/zero-jpg invariant violated"
                .to_string(),
        );
    }

    let biblia_manifest_str =
        std::fs::read_to_string(workspace_root.join("obras/biblia/manifest.toml"))
            .map_err(|e| format!("P1 failure reading obras/biblia/manifest.toml: {}", e))?;
    let biblia_manifest: WorkManifest = toml::from_str(&biblia_manifest_str)
        .map_err(|e| format!("P1 failure parsing obras/biblia/manifest.toml: {}", e))?;
    biblia_manifest.validate_license_no_nd(&[])?;

    let tsv_dir = workspace_root.join("obras/biblia/polyglot_matrix/tsv");
    if !tsv_dir.exists() {
        let _ = editorial_core::polyglot::build_all_66_books_matrix_files(workspace_root)?;
    }
    let books = editorial_core::polyglot::canonical_66_books_specs();
    let mut total_tsv_verses = 0usize;
    let mut total_tsv_word_rows = 0usize;
    for book in &books {
        let stem =
            editorial_core::polyglot::canonical_book_file_stem(book.book_number, &book.usfm_code);
        let p = tsv_dir.join(format!("{}.tsv", stem));
        let content = std::fs::read_to_string(&p)
            .map_err(|e| format!("P1 failure reading {}: {}", p.display(), e))?;
        let mut distinct_verses = std::collections::HashSet::with_capacity(book.verses);
        let mut data_rows = 0usize;
        for line in content.lines().skip(1).filter(|l| !l.trim().is_empty()) {
            data_rows += 1;
            let first_col = line.split('\t').next().unwrap_or("");
            let base_vid = first_col.split('#').next().unwrap_or(first_col);
            if !base_vid.is_empty() {
                distinct_verses.insert(base_vid.to_string());
            }
        }
        if distinct_verses.len() != book.verses {
            return Err(format!(
                "P1 failure: {} has {} distinct verses ({} word rows), expected {} canonical verses",
                stem,
                distinct_verses.len(),
                data_rows,
                book.verses
            ));
        }
        total_tsv_verses += distinct_verses.len();
        total_tsv_word_rows += data_rows;
    }
    if total_tsv_verses != CANONICAL_VERSES_COUNT || total_tsv_word_rows < CANONICAL_VERSES_COUNT {
        return Err(format!(
            "P1 failure: 66 TSV files sum to {} verses ({} word rows), expected exact {}",
            total_tsv_verses, total_tsv_word_rows, CANONICAL_VERSES_COUNT
        ));
    }

    Ok(())
}

/// Candado $\mathcal{P}_2$ (`Coupé 2019`, `~39 bits/s`): Z-score entrópico logarítmico por familia lingüística
/// ($\lvert z_v \rvert \le 3.5$) y balanceo estricto de comillas mediante Autómata de Pila (`PDA`).
pub fn verify_lock_p2_entropic_zscore(
    source_text: &str,
    translated_text: &str,
    family_mean_ln_ratio: f64,
    family_std_ln_ratio: f64,
) -> Result<f64, String> {
    use editorial_core::usfm_normalizer::validate_quote_balance_pda;

    if translated_text.trim().is_empty() {
        return Err("P2 failure: empty or truncated verse text".to_string());
    }
    let src_len = source_text.chars().count().max(1) as f64;
    let dst_len = translated_text.chars().count() as f64;
    let ratio = dst_len / src_len;
    let ln_r = ratio.ln();
    let sigma = family_std_ln_ratio.max(0.25);
    let z = (ln_r - family_mean_ln_ratio) / sigma;
    if z.abs() > 3.5 {
        return Err(format!(
            "P2 entropic Z-score failure: |z|={:.2} > 3.5 (ratio={:.2}, mean_ln={:.2}, sigma={:.2})",
            z.abs(),
            ratio,
            family_mean_ln_ratio,
            sigma
        ));
    }
    validate_quote_balance_pda(translated_text)?;
    Ok(z)
}

/// Candado $\mathcal{P}_2$: Cero Truncamiento (`VerseSpan` completo + Z-score entrópico $|\!z_v\!| \le 3.5$)
/// y balanceo estricto de comillas mediante Autómata de Pila (`PDA`).
pub fn verify_lock_p2_zero_truncation_and_pda_quotes(
    source_text: &str,
    translated_text: &str,
) -> Result<(), String> {
    verify_lock_p2_entropic_zscore(source_text, translated_text, 0.0, 0.55).map(|_| ())
}

/// Candado $\mathcal{P}_3$: Ley del Núcleo Vivo Intergeneracional Siglo XXI.
pub fn verify_lock_p3_intergenerational_core_readability(
    aoa_years: f64,
    mdd: f64,
    readability_l: f64,
) -> Result<(), String> {
    use editorial_core::bible_constants::*;

    if aoa_years > MAX_INTERGENERATIONAL_AOA_YEARS {
        return Err(format!(
            "P3 failure: AoA {:.1} > {:.1}",
            aoa_years, MAX_INTERGENERATIONAL_AOA_YEARS
        ));
    }
    if mdd > MAX_MEAN_DEPENDENCY_DISTANCE {
        return Err(format!(
            "P3 failure: MDD {:.2} > {:.2}",
            mdd, MAX_MEAN_DEPENDENCY_DISTANCE
        ));
    }
    if !(MIN_EIPEN_READABILITY_L..=MAX_EIPEN_READABILITY_L).contains(&readability_l) {
        return Err(format!(
            "P3 failure: Readability L {:.1} not in [{:.1}, {:.1}]",
            readability_l, MIN_EIPEN_READABILITY_L, MAX_EIPEN_READABILITY_L
        ));
    }
    Ok(())
}

pub use super::script_and_entropy_gates::{
    strip_canonized_apparatus_spans, verify_lock_p3_unicode_script_purity_uax24,
};

/// Mapa canónico de pares mínimos `(A0_Agente, A1_Paciente)` para la auditoría cósmica $\mathcal{P}_8$
/// en todas las lenguas activas sin respaldo silencioso a español (`SLICE-EKO-V2LC-B10`).
pub fn cosmic_agent_patient_for_lang(lang_code: &str) -> Option<(&'static str, &'static str)> {
    match lang_code {
        "en" => Some(("God", "earth")),
        "stp" => Some(("Dios", "oidha'")),
        "es" | "es-1909" => Some(("Dios", "tierra")),
        "fr" => Some(("Dieu", "terre")),
        "pt" => Some(("Deus", "terra")),
        "de" => Some(("Gott", "Erde")),
        "it" => Some(("Dio", "terra")),
        "id" => Some(("Allah", "bumi")),
        "sw" => Some(("Mungu", "nchi")),
        "tr" => Some(("Tanrı", "yeri")),
        "he" => Some(("אלהים", "הארץ")),
        "grc" => Some(("θεὸς", "γῆν")),
        "ar" => Some(("الله", "الارض")),
        "fa" => Some(("خدا", "زمین")),
        "ur" => Some(("اللہ", "زمین")),
        "ru" => Some(("Бог", "землю")),
        "hi" => Some(("परमेश्वर", "पृथ्वी")),
        "bn" => Some(("ঈশ্বর", "পৃথিবী")),
        "zh-Hans" => Some(("上帝", "地")),
        "ja" => Some(("神", "地")),
        "ko" => Some(("하나님", "천지")),
        "bre" => Some(("Doue", "bed")),
        "cha" => Some(("Yuus", "tano")),
        "arp" => Some(("Heevane", "biita")),
        "ces" => Some(("Bůh", "zemi")),
        "ron" => Some(("Думнезеу", "пэмынтул")),
        "vie" => Some(("Thượng", "đất")),
        _ => None,
    }
}

/// Candado $\mathcal{P}_4$: Fidelidad Léxica a las Raíces `Strong + NSM 65`, `Onomasticon 3,100` y `Realia 1,800`.
pub fn verify_lock_p4_strong_onomasticon_and_realia(workspace_root: &Path) -> Result<(), String> {
    use editorial_core::polyglot::{
        ensure_canonical_indices_part2, ensure_vertical_slice_seed_110,
    };
    use editorial_core::rosetta::{ensure_onomasticon_3100_and_realia_1800, load_realia_entries};

    let (_, _, strong_rows, _) = ensure_canonical_indices_part2(workspace_root)?;
    if strong_rows.len() < 500 {
        return Err(format!(
            "P4 failure: strong_nsm_lexicon.tsv has {} rows, expected >= 500 unique roots",
            strong_rows.len()
        ));
    }
    let unique_strongs: std::collections::HashSet<&str> =
        strong_rows.iter().map(|r| r.strong_id.as_str()).collect();
    if unique_strongs.len() != strong_rows.len() {
        return Err(
            "P4 failure: duplicate strong_id detected in strong_nsm_lexicon.tsv".to_string(),
        );
    }

    let (ono_count, realia_count) = ensure_onomasticon_3100_and_realia_1800(workspace_root)?;
    if ono_count != 3100 || realia_count != 1800 {
        return Err(format!(
            "P4 failure: expected 3100 onomasticon and 1800 realia, got {} and {}",
            ono_count, realia_count
        ));
    }
    let realia_entries = load_realia_entries(
        &workspace_root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv"),
    )?;
    let unique_realia: std::collections::HashSet<&str> = realia_entries
        .iter()
        .map(|r| r.original_lemma.as_str())
        .collect();
    if unique_realia.len() != 1800 {
        return Err(format!(
            "P4 failure: biblical_realia_nsm.tsv must have 1800 unique Strong lemmas, got {}",
            unique_realia.len()
        ));
    }

    let (seed_rows, _) = ensure_vertical_slice_seed_110(workspace_root)?;
    if !seed_rows.iter().all(|r| r.is_complete_14()) {
        return Err("P4 failure: incomplete 15-column matrix row detected".to_string());
    }

    let strong_zst_path = workspace_root.join("obras/biblia/indices/strong_lexicon_14298.tsv.zst");
    if !strong_zst_path.is_file() {
        return Err(format!(
            "P4 failure: missing canonical strong_lexicon_14298 index at {}",
            strong_zst_path.display()
        ));
    }
    let strong_14298 =
        editorial_core::strong_lexicon::load_strong_lexicon_14298(Some(workspace_root));
    if strong_14298.by_id.len() < 14_000 {
        return Err(format!(
            "P4 failure: strong_lexicon_14298 has {} entries, expected >= 14,000",
            strong_14298.by_id.len()
        ));
    }
    if strong_14298
        .by_id
        .values()
        .any(|e| e.strong_id.trim().is_empty() || e.gloss_en.trim().is_empty())
    {
        return Err(
            "P4 failure: corrupt empty strong_id or gloss_en in strong_lexicon_14298".to_string(),
        );
    }
    Ok(())
}

/// Candado $\mathcal{P}_5$: Filtro `Anti-Leak` Consciente del Ámbito (`VerseText` vs `PackageEnvelope`).
pub fn verify_lock_p5_scope_aware_anti_leak(
    content: &str,
    scope: AuditScope,
) -> Result<(), String> {
    let lower = content.to_lowercase();
    let llm_leaks = [
        "como modelo de ia",
        "as an ai language model",
        "aquí tienes la traducción",
        "here is the translation",
        "[todo]",
        "// todo",
        "fixme:",
    ];
    for leak in &llm_leaks {
        if lower.contains(leak) {
            return Err(format!(
                "P5 failure: LLM/placeholder leak '{}' detected",
                leak
            ));
        }
    }
    if content.contains("TODO:") || content.contains("FIXME:") {
        return Err("P5 failure: uppercase placeholder 'TODO:'/'FIXME:' detected".to_string());
    }

    if scope == AuditScope::VerseText {
        let envelope_only_markers = [
            "cc-by-sa",
            "licencia creative commons",
            "copyright ©",
            "all rights reserved",
        ];
        for marker in &envelope_only_markers {
            if lower.contains(marker) {
                return Err(format!(
                    "P5 failure: PackageEnvelope attribution '{}' leaked inside pure VerseText",
                    marker
                ));
            }
        }
        if contains_parenthetical_crossref_leak(content) {
            return Err(
                "P5 failure: parenthetical chapter:verse cross-reference leaked inside pure VerseText"
                    .to_string(),
            );
        }
    }
    Ok(())
}

/// Detecta referencias cruzadas paratextuales entre paréntesis con patrón `capítulo:versículo`
/// (ej. `(इब्रा. 1:10, इब्रा. 11:3)` o `(Heb. 1:10)`) filtradas desde ediciones de estudio eBible (`SLICE-EKO-V2LC-A07`).
pub fn contains_parenthetical_crossref_leak(text: &str) -> bool {
    let mut start_idx: Option<usize> = None;
    let mut depth = 0usize;
    for (idx, ch) in text.char_indices() {
        if ch == '(' {
            if depth == 0 {
                start_idx = Some(idx + ch.len_utf8());
            }
            depth += 1;
        } else if ch == ')' && depth > 0 {
            depth -= 1;
            if depth == 0
                && let Some(s) = start_idx.take()
            {
                let inner = &text[s..idx];
                if has_chapter_verse_colon_pair(inner) {
                    return true;
                }
            }
        }
    }
    false
}

fn has_chapter_verse_colon_pair(slice: &str) -> bool {
    let chars: Vec<char> = slice
        .chars()
        .filter(|c| {
            !matches!(
                *c,
                '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
            )
        })
        .collect();
    for i in 1..chars.len().saturating_sub(1) {
        if (chars[i] == ':' || chars[i] == '\u{FF1A}')
            && chars[i - 1].is_numeric()
            && chars[i + 1].is_numeric()
        {
            return true;
        }
    }
    false
}

/// Candado $\mathcal{P}_6$: Moldeado OpenType (`GSUB/GPOS/GDEF`) de las `31` Escrituras `ISO 15924` con `0` `.notdef`.
pub fn verify_lock_p6_opentype_shaping_zero_notdef() -> Result<(), String> {
    let vectors = editorial_typeset::orthography::run_31_canonical_scripts_verification()?;
    if vectors.len() != editorial_core::bible_constants::SOVEREIGN_SCRIPTS_ISO15924 {
        return Err(format!(
            "P6 failure: expected {} scripts, got {}",
            editorial_core::bible_constants::SOVEREIGN_SCRIPTS_ISO15924,
            vectors.len()
        ));
    }
    Ok(())
}

/// Calcula el primer número de Betti ($\beta_1$) sobre una imagen binarizada por Sauvola.
pub fn count_internal_topological_holes_beta1(binarized: &image::GrayImage) -> usize {
    let w = binarized.width() as usize;
    let h = binarized.height() as usize;
    if w == 0 || h == 0 {
        return 0;
    }

    let mut visited = vec![false; w * h];
    let mut queue = std::collections::VecDeque::new();

    for y in 0..h {
        for x in 0..w {
            if x == 0 || x == w - 1 || y == 0 || y == h - 1 {
                let idx = y * w + x;
                if !visited[idx] && binarized.get_pixel(x as u32, y as u32)[0] == 255 {
                    visited[idx] = true;
                    queue.push_back((x, y));
                }
            }
        }
    }

    while let Some((cx, cy)) = queue.pop_front() {
        for (nx, ny) in [
            (cx.wrapping_sub(1), cy),
            (cx + 1, cy),
            (cx, cy.wrapping_sub(1)),
            (cx, cy + 1),
        ] {
            if nx < w && ny < h {
                let nidx = ny * w + nx;
                if !visited[nidx] && binarized.get_pixel(nx as u32, ny as u32)[0] == 255 {
                    visited[nidx] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    let mut internal_holes = 0usize;
    for y in 1..(h - 1) {
        for x in 1..(w - 1) {
            let idx = y * w + x;
            if !visited[idx] && binarized.get_pixel(x as u32, y as u32)[0] == 255 {
                internal_holes += 1;
                visited[idx] = true;
                queue.push_back((x, y));
                while let Some((cx, cy)) = queue.pop_front() {
                    for (nx, ny) in [
                        (cx.wrapping_sub(1), cy),
                        (cx + 1, cy),
                        (cx, cy.wrapping_sub(1)),
                        (cx, cy + 1),
                    ] {
                        if nx < w && ny < h {
                            let nidx = ny * w + nx;
                            if !visited[nidx] && binarized.get_pixel(nx as u32, ny as u32)[0] == 255
                            {
                                visited[nidx] = true;
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                }
            }
        }
    }

    internal_holes
}

/// Candado $\mathcal{P}_7$: Espacio Cociente $\mathcal{Q}_{31}$ (`93` clases) y Auditoría Óptica de Sauvola ($\beta_1 \ge 1$).
pub fn verify_lock_p7_quotient_q31_sauvola_ink_density() -> Result<usize, String> {
    use editorial_core::bible_constants::{QUOTIENT_SPACE_CLASSES_Q31, SOVEREIGN_SCRIPTS_ISO15924};
    use image::GrayImage;

    let column_modes = [1u8, 2, 3];
    let mut classes_verified = 0usize;

    let width: u32 = 220;
    let height: u32 = 64;
    let total_pixels = (width * height) as f64;

    for &cols in &column_modes {
        let rasterized_scripts =
            editorial_typeset::orthography::rasterize_31_scripts_ttf_glyph_outlines(
                width, height, cols,
            )?;
        if rasterized_scripts.len() != SOVEREIGN_SCRIPTS_ISO15924 {
            return Err(format!(
                "P7 failure: expected {} rasterized scripts, got {}",
                SOVEREIGN_SCRIPTS_ISO15924,
                rasterized_scripts.len()
            ));
        }

        for (script_code, _gid, raw_pixels) in rasterized_scripts {
            let canvas = GrayImage::from_raw(width, height, raw_pixels).ok_or_else(|| {
                format!("P7 failure: invalid GrayImage buffer for {}", script_code)
            })?;
            let binarized = editorial_graphics::sauvola::apply_sauvola(&canvas);
            let black_pixels = binarized.pixels().filter(|p| p[0] == 0).count();
            let rho_ink = (black_pixels as f64) / total_pixels;

            if !(0.08..=0.42).contains(&rho_ink) {
                return Err(format!(
                    "P7 failure: Sauvola ink density {:.3} out of bounds [0.08, 0.42] for script {} ({} cols)",
                    rho_ink, script_code, cols
                ));
            }

            let beta1_holes = count_internal_topological_holes_beta1(&binarized);
            if beta1_holes < 1 {
                return Err(format!(
                    "P7 failure: Betti counter collapsed (beta_1 = 0) under 3rd-generation Sauvola for script {} ({} cols)",
                    script_code, cols
                ));
            }

            classes_verified += 1;
        }
    }

    if classes_verified != QUOTIENT_SPACE_CLASSES_Q31 {
        return Err(format!(
            "P7 failure: expected {} Q31 quotient classes, verified {}",
            QUOTIENT_SPACE_CLASSES_Q31, classes_verified
        ));
    }
    Ok(classes_verified)
}

/// `@req[BIB-V2-03]`
/// Candado $\mathcal{P}_8$: Asignación Bipartita Rectangular `Padó & Lapata` (`[f32; 8]` en pila, `0` allocs)
/// para Roles Temáticos `Agente A0 ↔ Paciente A1` (`GOLD-499`, `D8-V2F`, `SLICE-EKO-V2F-14`).
pub fn verify_lock_p8_two_stage_agent_patient_macula(
    expected_agent: &str,
    expected_patient: &str,
    candidate_sentence: &str,
) -> Result<(), String> {
    super::verify_bipartite_agent_patient_stack_p8(
        expected_agent,
        expected_patient,
        candidate_sentence,
    )
}

/// Variante explícita por idioma de $\mathcal{P}_8$ (`allow_spanish_dom` restringido a `es`/`es-1909`/`ro`).
pub fn verify_lock_p8_two_stage_agent_patient_macula_for_lang(
    lang_code: &str,
    expected_agent: &str,
    expected_patient: &str,
    candidate_sentence: &str,
) -> Result<(), String> {
    super::verify_bipartite_agent_patient_stack_p8_for_lang(
        lang_code,
        expected_agent,
        expected_patient,
        candidate_sentence,
    )
}

fn is_cosmic_creation_verse_for_p8(vref: &str, strong_ext: &str) -> bool {
    let has_divine_agent = strong_ext.contains("H0430") || strong_ext.contains("G2316");
    let has_cosmic_patient = strong_ext.contains("H0776") || strong_ext.contains("G2889");
    let is_divine_creation_verb = strong_ext.contains("H1254")
        || matches!(
            vref,
            "GEN.1.1"
                | "GEN.2.4"
                | "EXO.20.11"
                | "2KI.19.15"
                | "ISA.37.16"
                | "ISA.45.12"
                | "ISA.45.18"
                | "JER.10.12"
                | "JER.32.17"
                | "ACT.17.24"
                | "JHN.1.10"
        );
    has_divine_agent && has_cosmic_patient && is_divine_creation_verb
}

/// Audita cada versículo real de un corpus `.usfm` contra la Matriz Original bajo $\mathcal{P}_2$, $\mathcal{P}_3$, $\mathcal{P}_5$ y $\mathcal{P}_8$.
/// `@req[BIB-V2-03]`: Sin la guarda defectuosa `if ag_pos < pat_pos` (`DEB-V2-03`).
pub fn audit_usfm_corpus_verses_against_locks(
    matrix_by_ref: &std::collections::HashMap<String, editorial_core::polyglot::MatrixRow14>,
    lang_code: &str,
    verses: &[(String, String)],
) -> Result<usize, String> {
    if verses.is_empty() {
        return Err(format!("Corpus .usfm vacío para idioma '{}'", lang_code));
    }

    let mut ln_ratios = Vec::new();
    for (vref, text) in verses {
        let ref_source = matrix_by_ref
            .get(vref)
            .map(|r| {
                if lang_code.starts_with("en") {
                    r.col08_gloss_en.as_str()
                } else {
                    r.col09_gloss_es.as_str()
                }
            })
            .unwrap_or(text.as_str());
        let src_chars = ref_source.chars().count();
        let dst_chars = text.chars().count();
        if src_chars >= 15 && dst_chars > 0 {
            ln_ratios.push((dst_chars as f64 / src_chars as f64).ln());
        }
    }
    let (mu_ln, sigma_ln) = if ln_ratios.len() >= 10 {
        let mean = ln_ratios.iter().sum::<f64>() / ln_ratios.len() as f64;
        let var =
            ln_ratios.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / ln_ratios.len() as f64;
        (mean, var.sqrt().max(0.35))
    } else {
        (0.0, 0.55)
    };
    let mut outliers_gt_3_5 = 0usize;
    let mut extreme_gt_6_5 = 0usize;

    for (vref, text) in verses {
        let ref_source = matrix_by_ref
            .get(vref)
            .map(|r| {
                if lang_code.starts_with("en") {
                    r.col08_gloss_en.as_str()
                } else {
                    r.col09_gloss_es.as_str()
                }
            })
            .unwrap_or(text.as_str());

        if text.trim().is_empty() {
            return Err(format!(
                "[{} {}] P2 failure: empty or truncated verse text",
                lang_code, vref
            ));
        }
        if matches!(lang_code, "es" | "en" | "stp") {
            editorial_core::usfm_normalizer::validate_quote_balance_pda(text)
                .map_err(|e| format!("[{} {}] {}", lang_code, vref, e))?;
        }
        let src_chars = ref_source.chars().count();
        if src_chars >= 20 {
            let ratio = text.chars().count().max(1) as f64 / src_chars as f64;
            let z = (ratio.ln() - mu_ln) / sigma_ln;
            let low_z_exempt = z < -11.5
                && super::script_and_entropy_gates::is_valid_short_verse_bridge_or_variant(
                    vref, text,
                );
            if src_chars >= 25 && !low_z_exempt && (z < -11.5 || z > 13.5) {
                return Err(format!(
                    "[{} {}] P2 catastrophic entropic Z-score failure: z={:.2} outside [-11.5, 13.5] (ratio={:.2})",
                    lang_code, vref, z, ratio
                ));
            }
            if src_chars >= 25 && !low_z_exempt && z.abs() > 6.5 {
                extreme_gt_6_5 += 1;
            }
            if !low_z_exempt && z.abs() > 3.5 {
                outliers_gt_3_5 += 1;
            }
        }

        let p3_text: std::borrow::Cow<'_, str> =
            if lang_code != "he" && vref.starts_with("PSA.119.") {
                std::borrow::Cow::Owned(
                    text.chars()
                        .filter(|&c| !('\u{05D0}'..='\u{05EA}').contains(&c))
                        .collect(),
                )
            } else {
                std::borrow::Cow::Borrowed(text)
            };
        verify_lock_p3_unicode_script_purity_uax24(lang_code, &p3_text)
            .map_err(|e| format!("[{} {}] {}", lang_code, vref, e))?;

        verify_lock_p5_scope_aware_anti_leak(text, AuditScope::VerseText)
            .map_err(|e| format!("[{} {}] {}", lang_code, vref, e))?;

        let should_check_cosmic_macula = if let Some(mrow) = matrix_by_ref.get(vref.as_str()) {
            is_cosmic_creation_verse_for_p8(vref.as_str(), &mrow.col05_strong_extended)
        } else {
            matches!(
                vref.as_str(),
                "GEN.1.1" | "ISA.45.12" | "JER.10.12" | "JHN.1.10"
            )
        };

        if should_check_cosmic_macula
            && let Some((expected_ag, expected_pat)) = cosmic_agent_patient_for_lang(lang_code)
        {
            let norm_text = super::normalize_for_p8_match(text);
            let norm_ag = super::normalize_for_p8_match(expected_ag);
            let norm_pat = super::normalize_for_p8_match(expected_pat);
            if norm_text.contains(&norm_ag) && norm_text.contains(&norm_pat) {
                verify_lock_p8_two_stage_agent_patient_macula_for_lang(lang_code, expected_ag, expected_pat, text)
                    .map_err(|e| format!("[{} {}] {}", lang_code, vref, e))?;
            } else if vref == "GEN.1.1" && matches!(lang_code, "es" | "es-1909" | "en") {
                verify_lock_p8_two_stage_agent_patient_macula_for_lang(lang_code, expected_ag, expected_pat, text)
                    .map_err(|e| format!("[{} {}] {}", lang_code, vref, e))?;
            }
        }

        if vref == "GEN.1.1" {
            let cldf_rows = editorial_core::rosetta::lookup_cldf_mirror_for_verse_strongs(
                &editorial_core::language::resolve_workspace_root(),
                lang_code,
                &["H0430", "H0776"],
            );
            if cldf_rows.len() < 2 {
                return Err(format!(
                    "[{} {}] P8 CLDF Mirror failure: expected 2 Concepticon/CLDF anchors for H0430+H0776, got {}",
                    lang_code,
                    vref,
                    cldf_rows.len()
                ));
            }
        }
    }

    if outliers_gt_3_5 * 100 > verses.len().max(100) {
        return Err(format!(
            "[{}] P2 entropic Z-score corpus failure: {}/{} verses exceed |z| > 3.5 (>1.0% threshold)",
            lang_code,
            outliers_gt_3_5,
            verses.len()
        ));
    }
    if extreme_gt_6_5 > (verses.len() / 500).max(3) {
        return Err(format!(
            "[{}] P2 extreme Z-score (|z|>6.5) count {}/{} exceeds 0.2% tail ceiling",
            lang_code,
            extreme_gt_6_5,
            verses.len()
        ));
    }

    let check_dlm_aoa = matches!(
        lang_code,
        "es" | "es-1909" | "en" | "stp" | "quy" | "quz" | "aym"
    );
    let mut sum_aoa = 0.0f64;
    let mut sum_mdd = 0.0f64;
    let mut sum_l = 0.0f64;
    let mut sampled_count = 0usize;
    let step = (verses.len() / 1_000).max(1);
    for (_, v_txt) in verses.iter().step_by(step) {
        // Auditoría cruda directa sobre los bytes en disco (`0` pre-modernización en RAM, `DEBRIS-V2F-12`)
        let _ = super::verify_family_calibrated_grapheme_morpheme_entropy(lang_code, v_txt)?;
        if check_dlm_aoa {
            let (aoa, _prev, mdd, l) =
                editorial_core::modernizer::compute_cross_branch_dlm_metrics(lang_code, v_txt);
            sum_aoa += aoa;
            sum_mdd += mdd;
            sum_l += l;
            sampled_count += 1;
        }
    }
    if check_dlm_aoa && sampled_count > 0 {
        let denom = sampled_count as f64;
        verify_lock_p3_intergenerational_core_readability(
            sum_aoa / denom,
            sum_mdd / denom,
            sum_l / denom,
        )?;
    }

    Ok(verses.len())
}

/// Tabla plana orientada a datos (`SoA`: *Struct-of-Arrays*, `D10-V2I = 10B+`) construida una sola vez
/// desde `matrix_tier0` para auditar todos los contenedores `.ekpack` publicados sin muestreo parcial.
pub struct VerseConstraintSoA {
    pub index_by_ref: std::collections::HashMap<String, usize>,
    pub gloss_es: Vec<String>,
    pub gloss_en: Vec<String>,
    pub cosmic_p8_flags: Vec<bool>,
}

impl VerseConstraintSoA {
    pub fn from_matrix_rows(
        matrix_by_ref: &std::collections::HashMap<String, editorial_core::polyglot::MatrixRow14>,
    ) -> Self {
        let cap = matrix_by_ref.len();
        let mut index_by_ref = std::collections::HashMap::with_capacity(cap);
        let mut gloss_es = Vec::with_capacity(cap);
        let mut gloss_en = Vec::with_capacity(cap);
        let mut cosmic_p8_flags = Vec::with_capacity(cap);

        for (vref, mrow) in matrix_by_ref {
            let idx = gloss_es.len();
            index_by_ref.insert(vref.clone(), idx);
            gloss_es.push(mrow.col09_gloss_es.clone());
            gloss_en.push(mrow.col08_gloss_en.clone());
            cosmic_p8_flags.push(is_cosmic_creation_verse_for_p8(
                vref.as_str(),
                &mrow.col05_strong_extended,
            ));
        }

        Self {
            index_by_ref,
            gloss_es,
            gloss_en,
            cosmic_p8_flags,
        }
    }
}

/// Audita en paralelo acotado (`<= 4` hilos `Rayon`) TODOS los `.ekpack` publicados en `packs/*.ekpack`
/// (`2` `Tier 0` + `18` `Tier 1` + `1` `Tier 2` + `3` `Tier 3` = `24`) contra la tabla `SoA` sin muestreo de 4 libros (`D10-V2J`).
pub fn audit_all_published_ekpacks_soa(
    workspace_root: &Path,
    soa: &VerseConstraintSoA,
) -> Result<usize, String> {
    use rayon::prelude::*;

    let root_packs = workspace_root.join("packs");
    let packs_dir = if root_packs.is_dir() {
        root_packs
    } else {
        workspace_root.join("obras/biblia/packs")
    };
    if !packs_dir.is_dir() {
        return Ok(0);
    }
    let mut ekpack_paths = Vec::new();
    for entry in std::fs::read_dir(&packs_dir)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("ekpack") {
            let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
            if fname != "matrix_tier0.ekpack" {
                ekpack_paths.push(p);
            }
        }
    }
    ekpack_paths.sort();
    if ekpack_paths.len() < 24 {
        return Err(format!(
            "SoA ekpack audit expected >= 24 published .ekpack packs in {}, found {}",
            packs_dir.display(),
            ekpack_paths.len()
        ));
    }

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .map_err(|e| format!("SoA ekpack Rayon pool error: {}", e))?;

    let expected_pk_hex = editorial_core::pack::sovereign_ekpack_ed25519_public_key_hex();
    let results: Vec<(usize, bool)> = pool.install(|| {
        ekpack_paths
            .par_iter()
            .map(|p| {
                let lang_stem = p
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_string();
                let raw = std::fs::read(p)
                    .map_err(|e| format!("Failed reading {}: {}", p.display(), e))?;
                let (_preamble, hdr) =
                    editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(
                        &raw,
                    )
                    .map_err(|e| {
                        format!(
                            "[{}.ekpack] signature/manifest verification failed: {}",
                            lang_stem, e
                        )
                    })?;
                if hdr.ed25519_public_key_hex != expected_pk_hex {
                    return Err(format!(
                        "[{}.ekpack] public key pinning mismatch",
                        lang_stem
                    ));
                }
                if hdr.lang_code != lang_stem {
                    return Err(format!(
                        "[{}.ekpack] cross-language replay mismatch: frame0.lang_code='{}'",
                        lang_stem, hdr.lang_code
                    ));
                }
                if hdr.book_epistemic_tiers.len() != editorial_core::pack::BOOK_EPISTEMIC_TIERS_LEN
                {
                    return Err(format!(
                        "[{}.ekpack] expected 17B book_epistemic_tiers, got {}",
                        lang_stem,
                        hdr.book_epistemic_tiers.len()
                    ));
                }
                let expected_books = match lang_stem.as_str() {
                    "arp" => Some(1usize),
                    "bre" => Some(4usize),
                    "cha" => Some(6usize),
                    "ar" | "bn" | "de" | "en" | "es" | "fa" | "fr" | "grc" | "he" | "hi" | "id"
                    | "it" | "ja" | "ko" | "pt" | "ru" | "stp" | "sw" | "tr" | "ur" | "zh-Hans" => {
                        Some(66usize)
                    }
                    _ => None,
                };
                if let Some(exp_b) = expected_books
                    && hdr.books.len() != exp_b
                {
                    return Err(format!(
                        "[{}.ekpack] expected {} books, found {}",
                        lang_stem,
                        exp_b,
                        hdr.books.len()
                    ));
                }

                let (verses, rlz_variant_opt) =
                    editorial_core::pack::EkpackSeekableContainer::decode_all_verses_and_rlz_variant(
                        &raw,
                    )
                    .map_err(|e| format!("[{}.ekpack] decode error: {}", lang_stem, e))?;
                let mut by_book: std::collections::BTreeMap<String, Vec<(String, String)>> =
                    std::collections::BTreeMap::new();
                for (vref, txt) in &verses {
                    let bk = vref.split('.').next().unwrap_or("").to_string();
                    by_book
                        .entry(bk)
                        .or_default()
                        .push((vref.clone(), txt.clone()));
                }
                let mut quotes_audited = 0usize;
                for (bk, b_verses) in &by_book {
                    quotes_audited += editorial_core::usfm_normalizer::validate_book_quote_balance_pda_for_lang(
                        &lang_stem, bk, b_verses,
                    )?;
                }
                if verses.len() >= 30_000
                    && matches!(lang_stem.as_str(), "en" | "de" | "pt" | "ru" | "zh-Hans" | "ja" | "ar" | "hi" | "ur")
                    && quotes_audited == 0
                {
                    return Err(format!(
                        "[{}.ekpack] P2 PDA vacuous failure: 0 quotes audited",
                        lang_stem
                    ));
                }

                let mut ln_ratios = Vec::new();
                for (vref, txt) in &verses {
                    if let Some(&idx) = soa.index_by_ref.get(vref) {
                        let ref_src = if lang_stem.starts_with("en") {
                            if !soa.gloss_en[idx].is_empty() {
                                soa.gloss_en[idx].as_str()
                            } else {
                                soa.gloss_es[idx].as_str()
                            }
                        } else if !soa.gloss_es[idx].is_empty() {
                            soa.gloss_es[idx].as_str()
                        } else {
                            soa.gloss_en[idx].as_str()
                        };
                        let src_chars = ref_src.chars().count();
                        let dst_chars = txt.chars().count();
                        if src_chars >= 15 && dst_chars > 0 {
                            ln_ratios.push((dst_chars as f64 / src_chars as f64).ln());
                        }
                    }
                }
                let (mu_ln, sigma_ln) = if ln_ratios.len() >= 10 {
                    let mean = ln_ratios.iter().sum::<f64>() / ln_ratios.len() as f64;
                    let var = ln_ratios
                        .iter()
                        .map(|x| (x - mean).powi(2))
                        .sum::<f64>()
                        / ln_ratios.len() as f64;
                    (mean, var.sqrt().max(0.35))
                } else {
                    (0.0, 0.55)
                };
                let step = (verses.len() / 1_000).max(1);
                let mut p2_outliers_gt_3_5 = 0usize;
                let mut p2_extreme_gt_6_5 = 0usize;
                let mut decoded_verses = 0usize;
                let mut soa_hits = 0usize;
                let mut p8_checks_triggered = 0usize;
                for (v_idx, (vref, txt)) in verses.into_iter().enumerate() {
                    if txt.trim().is_empty() || txt.contains('\0') || txt.contains('\u{FFFD}') {
                        return Err(format!(
                            "[{}.ekpack {}] empty or corrupted U+FFFD/NUL verse",
                            lang_stem, vref
                        ));
                    }
                    let p3_text: std::borrow::Cow<'_, str> =
                        if lang_stem != "he" && vref.starts_with("PSA.119.") {
                            std::borrow::Cow::Owned(
                                txt.chars()
                                    .filter(|&c| !('\u{05D0}'..='\u{05EA}').contains(&c))
                                    .collect(),
                            )
                        } else {
                            std::borrow::Cow::Borrowed(&txt)
                        };
                    verify_lock_p3_unicode_script_purity_uax24(&lang_stem, &p3_text)
                        .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
                    if v_idx % step == 0 {
                        super::verify_family_calibrated_grapheme_morpheme_entropy(&lang_stem, &txt)
                            .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
                    }
                    verify_lock_p5_scope_aware_anti_leak(&txt, AuditScope::VerseText)
                        .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
                    if let Some(&idx) = soa.index_by_ref.get(&vref) {
                        soa_hits += 1;
                        let ref_src = if lang_stem.starts_with("en") {
                            if !soa.gloss_en[idx].is_empty() {
                                soa.gloss_en[idx].as_str()
                            } else {
                                soa.gloss_es[idx].as_str()
                            }
                        } else if !soa.gloss_es[idx].is_empty() {
                            soa.gloss_es[idx].as_str()
                        } else {
                            soa.gloss_en[idx].as_str()
                        };
                        let src_chars = ref_src.chars().count();
                        if src_chars >= 20 {
                            let ratio = txt.chars().count().max(1) as f64 / src_chars as f64;
                            let z = (ratio.ln() - mu_ln) / sigma_ln;
                            let low_z_exempt = z < -11.5
                                && super::script_and_entropy_gates::is_valid_short_verse_bridge_or_variant(&vref, &txt);
                            if src_chars >= 25 && !low_z_exempt && (z < -11.5 || z > 13.5) {
                                return Err(format!(
                                    "[{}.ekpack {}] P2 catastrophic entropic Z-score failure: z={:.2} outside [-11.5, 13.5]",
                                    lang_stem, vref, z
                                ));
                            }
                            if src_chars >= 25 && !low_z_exempt && z.abs() > 6.5 {
                                p2_extreme_gt_6_5 += 1;
                            }
                            if !low_z_exempt && z.abs() > 3.5 {
                                p2_outliers_gt_3_5 += 1;
                            }
                        }
                        if idx < soa.gloss_es.len()
                            && idx < soa.gloss_en.len()
                            && (!soa.gloss_es[idx].is_empty() || !soa.gloss_en[idx].is_empty())
                        {
                            let has_strong_bracket = txt.as_bytes().windows(3).any(|w| {
                                w[0] == b'[' && (w[1] == b'H' || w[1] == b'G') && w[2].is_ascii_digit()
                            });
                            if has_strong_bracket {
                                return Err(format!(
                                    "[{}.ekpack {}] P4 failure: unresolved Strong bracket token in verse text",
                                    lang_stem, vref
                                ));
                            }
                            if matches!(lang_stem.as_str(), "es" | "en") && txt.trim().len() < 2 {
                                return Err(format!(
                                    "[{}.ekpack {}] text shorter than matrix gloss anchor threshold",
                                    lang_stem, vref
                                ));
                            }
                        }
                        if idx < soa.cosmic_p8_flags.len()
                            && soa.cosmic_p8_flags[idx]
                            && let Some((expected_ag, expected_pat)) =
                                cosmic_agent_patient_for_lang(&lang_stem)
                        {
                            let low_norm = super::normalize_for_p8_match(&txt);
                            let norm_ag = super::normalize_for_p8_match(expected_ag);
                            let norm_pat = super::normalize_for_p8_match(expected_pat);
                            if (low_norm.contains(&norm_ag) && low_norm.contains(&norm_pat))
                                || (vref == "GEN.1.1" && matches!(lang_stem.as_str(), "es" | "en"))
                            {
                                verify_lock_p8_two_stage_agent_patient_macula_for_lang(
                                    &lang_stem,
                                    expected_ag,
                                    expected_pat,
                                    &txt,
                                )
                                .map_err(|e| format!("[{}.ekpack {}] {}", lang_stem, vref, e))?;
                                p8_checks_triggered += 1;
                            }
                        }
                    }
                    decoded_verses += 1;
                }
                if let Some((var_lang, var_verses)) = rlz_variant_opt {
                    if var_verses.is_empty() {
                        return Err(format!(
                            "[{}.ekpack] Frame 67 RLZ '{}' decoded 0 verses",
                            lang_stem, var_lang
                        ));
                    }
                    let mut var_by_book: std::collections::BTreeMap<String, Vec<(String, String)>> =
                        std::collections::BTreeMap::new();
                    for (vref, txt) in &var_verses {
                        let bk = vref.split('.').next().unwrap_or("").to_string();
                        var_by_book
                            .entry(bk)
                            .or_default()
                            .push((vref.clone(), txt.clone()));
                    }
                    let mut var_quotes_audited = 0usize;
                    for (bk, b_verses) in &var_by_book {
                        var_quotes_audited +=
                            editorial_core::usfm_normalizer::validate_book_quote_balance_pda_for_lang(
                                &var_lang, bk, b_verses,
                            )?;
                    }
                    let _ = var_quotes_audited;
                    for (vref, txt) in var_verses {
                        if txt.trim().is_empty() || txt.contains('\0') || txt.contains('\u{FFFD}') {
                            return Err(format!(
                                "[{}.ekpack Frame67:{} {}] empty or corrupted U+FFFD/NUL verse",
                                lang_stem, var_lang, vref
                            ));
                        }
                        verify_lock_p3_unicode_script_purity_uax24(&var_lang, &txt).map_err(|e| {
                            format!("[{}.ekpack Frame67:{} {}] {}", lang_stem, var_lang, vref, e)
                        })?;
                        verify_lock_p5_scope_aware_anti_leak(&txt, AuditScope::VerseText)
                            .map_err(|e| {
                                format!(
                                    "[{}.ekpack Frame67:{} {}] {}",
                                    lang_stem, var_lang, vref, e
                                )
                            })?;
                        if let Some(&idx) = soa.index_by_ref.get(&vref)
                            && idx < soa.cosmic_p8_flags.len()
                            && soa.cosmic_p8_flags[idx]
                            && let Some((expected_ag, expected_pat)) =
                                cosmic_agent_patient_for_lang(&var_lang)
                        {
                            let low_norm = super::normalize_for_p8_match(&txt);
                            let norm_ag = super::normalize_for_p8_match(expected_ag);
                            let norm_pat = super::normalize_for_p8_match(expected_pat);
                            if (low_norm.contains(&norm_ag) && low_norm.contains(&norm_pat))
                                || vref == "GEN.1.1"
                            {
                                verify_lock_p8_two_stage_agent_patient_macula_for_lang(
                                    &var_lang,
                                    expected_ag,
                                    expected_pat,
                                    &txt,
                                )
                                .map_err(|e| {
                                    format!(
                                        "[{}.ekpack Frame67:{} {}] {}",
                                        lang_stem, var_lang, vref, e
                                    )
                                })?;
                                p8_checks_triggered += 1;
                            }
                        }
                    }
                }
                if decoded_verses == 0 || soa_hits == 0 {
                    return Err(format!(
                        "[{}.ekpack] decoded={} soa_hits={}",
                        lang_stem, decoded_verses, soa_hits
                    ));
                }
                if cosmic_agent_patient_for_lang(&lang_stem).is_some()
                    && decoded_verses >= 30_000
                    && p8_checks_triggered == 0
                {
                    return Err(format!(
                        "[{}.ekpack] P8 vacuous failure: 0 cosmic P8 clauses triggered across {} verses",
                        lang_stem, decoded_verses
                    ));
                }
                if p2_outliers_gt_3_5 * 100 > decoded_verses.max(100) {
                    return Err(format!(
                        "[{}.ekpack] P2 Z-score outlier rate {}/{} exceeds 1.0%",
                        lang_stem, p2_outliers_gt_3_5, decoded_verses
                    ));
                }
                if p2_extreme_gt_6_5 > (decoded_verses / 500).max(5) {
                    return Err(format!(
                        "[{}.ekpack] P2 extreme Z-score (|z|>6.5) count {}/{} exceeds 0.2% tail ceiling",
                        lang_stem, p2_extreme_gt_6_5, decoded_verses
                    ));
                }
                Ok((decoded_verses, p8_checks_triggered > 0))
            })
            .collect::<Result<Vec<(usize, bool)>, String>>()
    })?;
    let packs_with_p8 = results.iter().filter(|&&(_, triggered)| triggered).count();
    if packs_with_p8 < 21 {
        return Err(format!(
            "SoA P8 coverage failure: only {}/24 packs triggered cosmic P8 verification (expected >= 21)",
            packs_with_p8
        ));
    }
    Ok(results.len())
}

/// Ejecuta los 8 Candados Deterministas ($\mathcal{P}_1..\mathcal{P}_8$) sobre las `31,102` filas reales y los corpus humanos.
pub fn verify_all_8_bible_locks(workspace_root: &Path) -> Result<BibleEightLocksReport, String> {
    let mut errors: Vec<String> = Vec::new();
    let mut p1_ok = true;
    let mut p2_ok = true;
    let mut p3_ok = true;
    let mut p4_ok = true;
    let mut p5_ok = true;
    let mut p6_ok = true;
    let mut p7_ok = true;
    let mut p8_ok = true;

    if let Err(e) = verify_lock_p1_cardinality_and_license(workspace_root) {
        p1_ok = false;
        errors.push(format!("[P1] {}", e));
    }
    if let Err(e) = verify_lock_p4_strong_onomasticon_and_realia(workspace_root) {
        p4_ok = false;
        errors.push(format!("[P4] {}", e));
    }

    match editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(
        workspace_root,
    ) {
        Ok(seed_pack) => {
            let mut matrix_by_ref = std::collections::HashMap::with_capacity(31_102);
            for (_b_num, _b_code, rows) in seed_pack.rows_by_book {
                for r in rows {
                    matrix_by_ref.insert(r.col01_verse_id.clone(), r);
                }
            }
            let soa_constraints = VerseConstraintSoA::from_matrix_rows(&matrix_by_ref);
            match audit_all_published_ekpacks_soa(workspace_root, &soa_constraints) {
                Ok(audited_ekpacks) if audited_ekpacks < 24 => {
                    p1_ok = false;
                    errors.push(format!(
                        "Lock sweep failure: expected >= 24 published .ekpack files audited, got {}",
                        audited_ekpacks
                    ));
                }
                Ok(_) => {}
                Err(e) => {
                    p2_ok = false;
                    errors.push(format!("[ekpack-soa] {}", e));
                }
            }

            for lang in ["es", "en", "stp"] {
                let corpus_dir = workspace_root.join("obras/biblia/corpus").join(lang);
                match editorial_core::usfm_normalizer::parse_usfm_directory(&corpus_dir) {
                    Ok(spans) => {
                        let mut lang_verses = Vec::with_capacity(spans.len());
                        for v in spans {
                            lang_verses.push((
                                format!("{}.{}.{}", v.book_usfm, v.chapter, v.verse_start),
                                v.text,
                            ));
                        }
                        match audit_usfm_corpus_verses_against_locks(
                            &matrix_by_ref,
                            lang,
                            &lang_verses,
                        ) {
                            Ok(audited) if audited < 66 => {
                                p2_ok = false;
                                errors.push(format!(
                                    "Corpus audit for '{}' scanned only {} verses, expected >= 66",
                                    lang, audited
                                ));
                            }
                            Ok(_) => {}
                            Err(e) => {
                                p3_ok = false;
                                errors.push(format!("[corpus-{}] {}", lang, e));
                            }
                        }
                    }
                    Err(e) => {
                        p2_ok = false;
                        errors.push(format!("[usfm-{}] {}", lang, e));
                    }
                }
            }
        }
        Err(e) => {
            p1_ok = false;
            errors.push(format!("[matrix-tier0] {}", e));
        }
    }

    if let Err(e) = verify_lock_p5_scope_aware_anti_leak(
        "Atribución: Dominio Público / CC-BY-SA-4.0",
        AuditScope::PackageEnvelope,
    ) {
        p5_ok = false;
        errors.push(format!("[P5] {}", e));
    }
    if let Err(e) = verify_lock_p6_opentype_shaping_zero_notdef() {
        p6_ok = false;
        errors.push(format!("[P6] {}", e));
    }
    match super::verify_31_canonical_scripts_and_dk0_field_pdfs(workspace_root) {
        Ok(scripts_31) if scripts_31 != 31 => {
            p5_ok = false;
            p7_ok = false;
            errors.push(format!(
                "P5/P7 failure: expected 31 canonical scripts/profiles, got {}",
                scripts_31
            ));
        }
        Ok(_) => {}
        Err(e) => {
            p5_ok = false;
            p7_ok = false;
            errors.push(format!("[P5/P7-scripts31] {}", e));
        }
    }
    if let Err(e) = verify_lock_p7_quotient_q31_sauvola_ink_density() {
        p7_ok = false;
        errors.push(format!("[P7-q31] {}", e));
    }
    match super::audit_p8_bipartite_macula_66_books_rayon(workspace_root) {
        Ok(p8_receipt) if p8_receipt.books_scanned != 66 => {
            p8_ok = false;
            errors.push(format!(
                "P8 Rayon failure: scanned {} books, expected 66",
                p8_receipt.books_scanned
            ));
        }
        Ok(_) => {}
        Err(e) => {
            p8_ok = false;
            errors.push(format!("[P8] {}", e));
        }
    }
    if let Err(e) =
        super::verify_lock_p9_7164_shards_jespersen_and_dawid_skene_quarantine(workspace_root)
    {
        errors.push(format!("[P9] {}", e));
    }
    if let Err(e) = super::verify_lock_p10_anti_goodhart_substance_invariants(workspace_root) {
        errors.push(format!("[P10] {}", e));
    }
    if let Err(e) =
        super::verify_lock_p27_round18_morphological_precision_14col_matrix_audit(workspace_root)
    {
        errors.push(format!("[P27-r18] {}", e));
    }
    if let Err(e) = super::verify_lock_p28_round19_source_projected_matrix_audit(workspace_root) {
        errors.push(format!("[P28-r19] {}", e));
    }
    if let Err(e) =
        super::verify_lock_p27_round20_mostrador_data_layer_and_i18n_audit(workspace_root)
    {
        errors.push(format!("[P27-r20] {}", e));
    }
    if let Err(e) =
        super::verify_lock_p30_v2e_zero_orphan_concepts_bicanonical_bold_and_traces_audit(
            workspace_root,
        )
    {
        errors.push(format!("[P30-v2e] {}", e));
    }

    if let Ok(works) = editorial_core::work::discover_all_works(workspace_root.join("obras"))
        && let Some(biblia_work) = works.iter().find(|w| w.id == "biblia")
        && let Err(e) = super::verify_work_pdf_invariants(biblia_work)
    {
        p6_ok = false;
        errors.push(format!("[work-pdf] {}", e));
    }

    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }

    Ok(BibleEightLocksReport {
        p1_cardinality_and_license: p1_ok,
        p2_zero_truncation_and_pda_quotes: p2_ok,
        p3_intergenerational_core_readability: p3_ok,
        p4_strong_onomasticon_and_realia: p4_ok,
        p5_scope_aware_anti_leak: p5_ok,
        p6_opentype_shaping_zero_notdef: p6_ok,
        p7_quotient_q31_sauvola_ink_density: p7_ok,
        p8_two_stage_agent_patient_macula: p8_ok,
    })
}

pub use super::script_and_entropy_gates::{CorporaAuditSummary, CorporaQuarantineEntry};

#[cfg(test)]
pub use super::script_and_entropy_gates::audit_corpora_batch_with_typological_quarantine;
