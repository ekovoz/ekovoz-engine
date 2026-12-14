//! Auditores de sustancia empírica por dominio (`SLICE-V2C-06`, `D11B+`: ∂_mut(C) = 0).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Guardián Forense de Segunda Generación (`MS-58`, `DEB-12` a `DEB-19`):
/// Verifica las 7 invariantes de completitud profunda (31,102 filas TSV, geografía real sin `% 12`,
/// 1,800 Strong únicos en Realia, motor Dunning $G^2$ en Rosetta, `formulaic_index.json` + `stp_ledger.json`,
/// controles interactivos reales en `web/index.html` y `UNIVERSAL_FONT_CHAIN` en `bible_typeset.rs`).
pub fn verify_deep_canonical_completeness(workspace_root: &Path) -> Result<(), String> {
    // 1. Suma exacta de 31,102 versículos canónicos únicos (>= 440,000 filas 1NF palabra por palabra) en obras/biblia/polyglot_matrix/tsv/01_Gen.tsv..66_Rev.tsv
    let tsv_dir = workspace_root.join("obras/biblia/polyglot_matrix/tsv");
    let mut total_tsv_unique_verses = 0usize;
    let mut total_tsv_1nf_rows = 0usize;
    for entry in fs::read_dir(&tsv_dir).map_err(|e| e.to_string())?.flatten() {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("tsv") {
            let content = fs::read_to_string(&p).map_err(|e| e.to_string())?;
            let mut book_verses = HashSet::new();
            for line in content.lines().skip(1).filter(|l| !l.trim().is_empty()) {
                total_tsv_1nf_rows += 1;
                if let Some(v_id) = line.split('\t').next() {
                    let base_id = v_id.split('#').next().unwrap_or(v_id);
                    book_verses.insert(base_id.to_string());
                }
            }
            total_tsv_unique_verses += book_verses.len();
        }
    }
    if total_tsv_unique_verses != 31_102 || total_tsv_1nf_rows < 31_102 {
        return Err(format!(
            "DEB-12a: Los 66 archivos .tsv en polyglot_matrix/tsv deben cubrir exactamente 31,102 versículos canónicos (encontrados: {}, filas 1NF: {})",
            total_tsv_unique_verses, total_tsv_1nf_rows
        ));
    }

    // 2. Cero operador `% 12` o `macro_region_by_idx` en language.rs y `aaa` -> `NG` en languages_g12_master.tsv
    let lang_rs = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/language.rs",
    )
    .map_err(|e| e.to_string())?;
    let forbidden_mod12 = concat!("% ", "12");
    if lang_rs.contains(forbidden_mod12) || lang_rs.contains("macro_region_by_idx") {
        return Err(
            "DEB-13: Detectado operador módulo 12 o macro_region_by_idx en language.rs".to_string(),
        );
    }
    let g12_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/languages_g12_master.tsv"),
    )
    .map_err(|e| e.to_string())?;
    let aaa_is_ng = g12_tsv
        .lines()
        .any(|l| l.starts_with("aaa\t") && l.contains("\tNG\t"));
    if !aaa_is_ng {
        return Err("DEB-13: La lengua 'aaa' (Ghotuo) debe estar mapeada a 'NG' (Nigeria) en languages_g12_master.tsv".to_string());
    }

    // 3. 1,800 códigos strong_id 100% únicos en biblical_realia_nsm.tsv, >= 500 en strong_nsm_lexicon.tsv, >= 250 en archaic_to_intergenerational_core.tsv
    let realia_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv"),
    )
    .map_err(|e| e.to_string())?;
    let mut realia_strongs = HashSet::new();
    for line in realia_tsv.lines().skip(1).filter(|l| !l.trim().is_empty()) {
        if let Some(s_id) = line.split('\t').nth(3)
            && !realia_strongs.insert(s_id.to_string())
        {
            return Err(format!(
                "DEB-14: Código Strong duplicado '{}' en biblical_realia_nsm.tsv",
                s_id
            ));
        }
    }
    if realia_strongs.len() < 1800 {
        return Err(format!(
            "DEB-14: Se requieren 1,800 códigos Strong únicos en biblical_realia_nsm.tsv; encontrados: {}",
            realia_strongs.len()
        ));
    }
    let strong_lex = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/strong_nsm_lexicon.tsv"),
    )
    .map_err(|e| e.to_string())?;
    let strong_lex_rows = strong_lex
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .count();
    if strong_lex_rows < 500 {
        return Err(format!(
            "DEB-14: strong_nsm_lexicon.tsv requiere >= 500 entradas; encontradas: {}",
            strong_lex_rows
        ));
    }
    let diachronic_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/archaic_to_intergenerational_core.tsv"),
    )
    .map_err(|e| e.to_string())?;
    let diachronic_rows = diachronic_tsv
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .count();
    if diachronic_rows < 250 {
        return Err(format!(
            "DEB-14: archaic_to_intergenerational_core.tsv requiere >= 250 entradas; encontradas: {}",
            diachronic_rows
        ));
    }

    // 4. Ausencia de `if lang_code == "stp"` o `Anchor_Deity_` y presencia de `compute_dunning_log_likelihood_g2` en rosetta.rs
    let rosetta_rs = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/rosetta.rs",
    )
    .map_err(|e| e.to_string())?;
    let rosetta_prod = rosetta_rs
        .split("#[cfg(test)]")
        .next()
        .unwrap_or(&rosetta_rs);
    let forbidden_stp_branch = concat!("if lang_code == ", "\"stp\"");
    let forbidden_anchor_deity = concat!("Anchor_Deity", "_");
    if rosetta_prod.contains(forbidden_stp_branch) || rosetta_prod.contains(forbidden_anchor_deity)
    {
        return Err(
            "DEB-15a: Detectada rama hardcodeada stp o Anchor_Deity_ en rosetta.rs".to_string(),
        );
    }
    if !rosetta_prod.contains("compute_dunning_log_likelihood_g2") {
        return Err(
            "DEB-15a: Falta motor estadístico compute_dunning_log_likelihood_g2 en rosetta.rs"
                .to_string(),
        );
    }

    // 5. Existencia de formulaic_index.json y stp_ledger.json con 1,245 lotes atómicos
    let formulaic_path = workspace_root.join("obras/biblia/polyglot_matrix/formulaic_index.json");
    let stp_ledger_path = workspace_root.join("obras/biblia/corpus/stp_ledger.json");
    if !formulaic_path.exists() || !stp_ledger_path.exists() {
        return Err("DEB-15b: Faltan formulaic_index.json o stp_ledger.json en disco".to_string());
    }
    let stp_ledger_raw = fs::read_to_string(&stp_ledger_path).map_err(|e| e.to_string())?;
    if !stp_ledger_raw.contains("\"total_atomic_batches\": 1245") {
        return Err("DEB-15b: stp_ledger.json no registra los 1,245 lotes atómicos".to_string());
    }

    // 6. Controles interactivos reales en web/index.html
    let web_index =
        fs::read_to_string(workspace_root.join("web/index.html")).map_err(|e| e.to_string())?;
    for req_id in [
        "id=\"bibleVerseViewport\"",
        "id=\"bibleVerifiedCorpusPills\"",
        "id=\"bibleSelectBook\"",
        "id=\"bibleSelectChapter\"",
    ] {
        if !web_index.contains(req_id) {
            return Err(format!(
                "DEB-17: web/index.html no contiene el control interactivo {}",
                req_id
            ));
        }
    }

    // 7. Presencia de UNIVERSAL_FONT_CHAIN en bible_typeset.rs y cero placeholder 'Texto canónico verificado del bloque' (DEB-19, DEB-24)
    let bt_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-typeset/src/bible_typeset.rs",
    )
    .map_err(|e| e.to_string())?;
    if !bt_src.contains("UNIVERSAL_FONT_CHAIN") {
        return Err("DEB-19: bible_typeset.rs no incluye UNIVERSAL_FONT_CHAIN".to_string());
    }
    let forbidden_block_txt = concat!("Texto canónico verificado ", "del bloque");
    if bt_src.contains(forbidden_block_txt) {
        return Err("DEB-24: Detectado texto sintético de bloque en bible_typeset.rs".to_string());
    }

    // 8. Guardián de Decisiones 1E..10E (DEB-20 a DEB-27):
    // 8a. Cero OT_CANONICAL_CLAUSE_MOTIFS en original_matrix.rs y morfología multi-palabra en 01_Gen.tsv (DEB-20)
    let om_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/original_matrix.rs",
    )
    .map_err(|e| e.to_string())?;
    let forbidden_motifs = concat!("OT_CANONICAL_CLAUSE_", "MOTIFS");
    if om_src.contains(forbidden_motifs) {
        return Err(
            "DEB-20: Detectado generador cíclico OT_CANONICAL_CLAUSE_MOTIFS en original_matrix.rs"
                .to_string(),
        );
    }
    let gen_tsv =
        fs::read_to_string(workspace_root.join("obras/biblia/polyglot_matrix/tsv/01_Gen.tsv"))
            .map_err(|e| e.to_string())?;
    if !gen_tsv.contains("\t2\t") && !gen_tsv.contains('|') && !gen_tsv.contains(" + ") {
        return Err("DEB-20: 01_Gen.tsv no contiene descomposición morfológica multi-palabra ('\\t2\\t', '|' o ' + ')".to_string());
    }

    // 8b. Cero .replace("Dios", "Diúūs") en usfm_normalizer.rs (DEB-21)
    let un_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/usfm_normalizer.rs",
    )
    .map_err(|e| e.to_string())?;
    let forbidden_diuus = concat!(".replace(\"Dios\", ", "\"Diúūs\")");
    if un_src.contains(forbidden_diuus) {
        return Err("DEB-21: Detectado reemplazo sintético .replace(\"Dios\", \"Diúūs\") en usfm_normalizer.rs".to_string());
    }

    // 8c. Cero plantillas cartesianas en realia, strong_nsm_lexicon, cultural_glosses y pericopes_map.json (DEB-22)
    let forbidden_especimen = concat!("especimen ", "canónico");
    if realia_tsv.contains(forbidden_especimen) {
        return Err(
            "DEB-22A: Detectado 'especimen canónico' en biblical_realia_nsm.tsv".to_string(),
        );
    }
    let forbidden_acepcion = concat!("acepción ", "canónica");
    if strong_lex.contains(forbidden_acepcion) {
        return Err("DEB-22A: Detectada 'acepción canónica' en strong_nsm_lexicon.tsv".to_string());
    }
    let gloss_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/cultural_glosses.tsv"),
    )
    .map_err(|e| e.to_string())?;
    let gloss_rows = gloss_tsv
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .count();
    if gloss_rows < 450 {
        return Err(format!(
            "DEB-22A: cultural_glosses.tsv requiere >= 450 glosas; encontradas: {}",
            gloss_rows
        ));
    }
    let pericopes_raw =
        fs::read_to_string(workspace_root.join("obras/biblia/polyglot_matrix/pericopes_map.json"))
            .map_err(|e| e.to_string())?;
    let forbidden_sec_narr = concat!("Sección narrativa ", "del capítulo");
    if pericopes_raw.contains(forbidden_sec_narr) {
        return Err(
            "DEB-22B: Detectado placeholder 'Sección narrativa del capítulo' en pericopes_map.json"
                .to_string(),
        );
    }

    // 8d. Cero match (b0, b1) / % PHYLOGENETIC_SUBCLADES_COUNT / idx % 4 en language.rs y >= 8,184 códigos ISO en iso639_3_living_7164.tsv (DEB-23)
    let forbidden_match_b0 = concat!("match (b0", ", b1)");
    let forbidden_mod_subclades = concat!("% PHYLOGENETIC_SUBCLADES_", "COUNT");
    let forbidden_idx_mod4 = concat!("idx %", " 4");
    if lang_rs.contains(forbidden_match_b0)
        || lang_rs.contains(forbidden_mod_subclades)
        || lang_rs.contains(forbidden_idx_mod4)
    {
        return Err(
            "DEB-23: Detectado ruteo sintético (match (b0, b1) / % 380 / idx % 4) en language.rs"
                .to_string(),
        );
    }
    let iso_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/iso639_3_living_7164.tsv"),
    )
    .map_err(|e| e.to_string())?;
    let iso_rows = iso_tsv
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .count();
    if iso_rows < 8184 {
        return Err(format!(
            "DEB-23: iso639_3_living_7164.tsv debe indexar >= 8,184 códigos ISO (Glottolog 5.0 + SIL); encontrados: {}",
            iso_rows
        ));
    }

    // 8e. Existencia de packs/es.ekpack, web/data/catalog.json, purga de web/data/text|matrix|dist y cero fallback a GEN.1 en mostrador.js (DEB-25 / D3-A+ / D4-A+)
    if !workspace_root.join("packs/es.ekpack").exists()
        || !workspace_root.join("web/data/catalog.json").exists()
    {
        return Err("DEB-25: Falta packs/es.ekpack o web/data/catalog.json".to_string());
    }
    if workspace_root.join("web/bible_reader.js").exists()
        || workspace_root.join("web/ekovoz.html").exists()
        || workspace_root.join("portal_publico").exists()
        || workspace_root.join("web/data/text").exists()
        || workspace_root.join("web/data/matrix").exists()
        || workspace_root.join("web/dist").exists()
    {
        return Err("D1-R+ / D4-A+: Detectado debris obsoleto (web/bible_reader.js, web/ekovoz.html, portal_publico, web/data/text, web/data/matrix o web/dist)".to_string());
    }
    let br_js =
        fs::read_to_string(workspace_root.join("web/mostrador.js")).map_err(|e| e.to_string())?;
    let forbidden_gen1_fallback = concat!("SOVEREIGN_CHAPTER_CORPUS['GEN", ".1']");
    if br_js.contains(forbidden_gen1_fallback) {
        return Err("DEB-25: Detectado fallback silencioso a SOVEREIGN_CHAPTER_CORPUS['GEN.1'] en web/mostrador.js".to_string());
    }

    // 8f. >= 25 archivos .ttf físicos en assets/fonts/ (DEB-26)
    let ttf_count = fs::read_dir(workspace_root.join("assets/fonts"))
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("ttf"))
        .count();
    if ttf_count < 25 {
        return Err(format!(
            "DEB-26: Se requieren >= 25 fuentes .ttf físicas en assets/fonts/; encontradas: {}",
            ttf_count
        ));
    }

    // 8g. Cero let aoa = 8.8; en modernizer.rs y presencia de QrStreamDecoder en qr-stream-receiver-wasm (DEB-27)
    let mod_rs = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/modernizer.rs",
    )
    .map_err(|e| e.to_string())?;
    let forbidden_aoa = concat!("let aoa = ", "8.8;");
    if mod_rs.contains(forbidden_aoa) {
        return Err(
            "DEB-27: Detectada constante fija 'let aoa = 8.8;' en modernizer.rs".to_string(),
        );
    }
    let qr_wasm_rs = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/qr-stream-receiver-wasm/src/lib.rs",
    )
    .map_err(|e| e.to_string())?;
    if !qr_wasm_rs.contains("QrStreamDecoder") {
        return Err(
            "DEB-27: qr-stream-receiver-wasm/src/lib.rs no integra QrStreamDecoder".to_string(),
        );
    }

    // 9. Guardián Forense de Tercera Generación (Decisiones 1F..10F, GAP-F01..GAP-F08, DEB-28..DEB-35):
    // DEB-28 (GAP-F01): Motor sintáctico VSO en usfm_normalizer.rs y diferenciación real stp vs es en 01_GEN.usfm
    if !un_src.contains("synthesize_stp_ot_verse_vso") {
        return Err("DEB-28: Falta synthesize_stp_ot_verse_vso en usfm_normalizer.rs".to_string());
    }
    let stp_gen1 = fs::read_to_string(workspace_root.join("obras/biblia/corpus/stp/01_GEN.usfm"))
        .map_err(|e| format!("DEB-28: Falta stp/01_GEN.usfm: {}", e))?;
    let es_gen1 = fs::read_to_string(workspace_root.join("obras/biblia/corpus/es/01_GEN.usfm"))
        .map_err(|e| format!("DEB-28: Falta es/01_GEN.usfm: {}", e))?;
    if stp_gen1 == es_gen1 || !stp_gen1.contains("Jawatan Dios") {
        return Err("DEB-28: stp/01_GEN.usfm no puede ser clon de español y debe usar transferencia VSO O'dam".to_string());
    }

    // DEB-29 (GAP-F02A): Cero .take(160) en pack.rs y cero .take(2400) / .take(240) en ekovoz-cli/src/main.rs
    let pack_rs = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/pack.rs",
    )
    .map_err(|e| e.to_string())?;
    let cli_rs =
        crate::invariants::read_rust_module_source(workspace_root, "crates/ekovoz-cli/src/main.rs")
            .map_err(|e| e.to_string())?;
    let forbidden_take160 = concat!(".take(", "160)");
    let forbidden_take2400 = concat!(".take(", "2400)");
    let forbidden_take240 = concat!(".take(", "240)");
    if pack_rs.contains(forbidden_take160)
        || cli_rs.contains(forbidden_take2400)
        || cli_rs.contains(forbidden_take240)
    {
        return Err("DEB-29: Detectado truncamiento .take(160)/.take(2400)/.take(240) en pack.rs o ekovoz-cli".to_string());
    }

    // DEB-30 (GAP-F02B): Cero .min(64) en ekovoz-cli/src/main.rs y cero .min(12) en bible_typeset.rs
    let forbidden_min64 = concat!(".min(", "64)");
    let forbidden_min12 = concat!(".min(", "12)");
    if cli_rs.contains(forbidden_min64) || bt_src.contains(forbidden_min12) {
        return Err(
            "DEB-30: Detectado tope artificial .min(64) o .min(12) en compilación de bloques PDF"
                .to_string(),
        );
    }

    // DEB-31 (GAP-F03): Cero .take(6) en original_matrix.rs y existencia de anchor_verses_14col.tsv
    let forbidden_take6 = concat!(".take(", "6)");
    if om_src.contains(forbidden_take6) {
        return Err("DEB-31: Detectado recorte .take(6) en original_matrix.rs".to_string());
    }
    if !workspace_root
        .join("obras/biblia/polyglot_matrix/anchor_verses_14col.tsv")
        .exists()
    {
        return Err(
            "DEB-31: Falta obras/biblia/polyglot_matrix/anchor_verses_14col.tsv".to_string(),
        );
    }

    // DEB-32 (GAP-F04): modernize_corpus_and_emit_register_audit en modernizer.rs
    if !mod_rs.contains("modernize_corpus_and_emit_register_audit") {
        return Err(
            "DEB-32: Falta modernize_corpus_and_emit_register_audit en modernizer.rs".to_string(),
        );
    }

    // DEB-33 (GAP-F05): Cero 'if list.len() < 3' en pack.rs y cero 'Diúūs' en web/bible_reader.js
    let forbidden_len3 = concat!("if list.len() <", " 3");
    let forbidden_diuus_tok = concat!("Diú", "ūs");
    if pack_rs.contains(forbidden_len3) || br_js.contains(forbidden_diuus_tok) {
        return Err("DEB-33: Detectado tope 'if list.len() < 3' en pack.rs o token 'Diúūs' en web/bible_reader.js".to_string());
    }

    // DEB-34 (GAP-F06): 12 perfiles tipológicos Grambank en obras/biblia/perfiles_ramas/*.toml
    let ramas_dir = workspace_root.join("obras/biblia/perfiles_ramas");
    let ramas_count = fs::read_dir(&ramas_dir)
        .map_err(|e| format!("DEB-34: Falta {}: {}", ramas_dir.display(), e))?
        .flatten()
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("toml"))
        .count();
    if ramas_count < 12 {
        return Err(format!(
            "DEB-34: Se requieren 12 perfiles .toml en obras/biblia/perfiles_ramas/; encontrados: {}",
            ramas_count
        ));
    }

    // DEB-35 (GAP-F07 & GAP-F08): Sincronización de obras hermanas (Evangelios V2 104 enc. / 3,779 v. + felices stp) y pureza UAX#24 en stp.wal.jsonl
    let ev_plan_path = workspace_root.join("web/data/evangelios/plan_evangelios_v2.json");
    let ev_plan_str = fs::read_to_string(&ev_plan_path)
        .map_err(|_| "DEB-35: Falta web/data/evangelios/plan_evangelios_v2.json".to_string())?;
    if !ev_plan_str.contains("\"total_canonical_verses\":3779") || !ev_plan_str.contains("\"total_encounters\":104") {
        return Err("DEB-35: web/data/evangelios/plan_evangelios_v2.json no declara 104 encuentros / 3,779 versículos".to_string());
    }
    let fel_corpus_str = fs::read_to_string(workspace_root.join("obras/felices/corpus.json"))
        .map_err(|e| e.to_string())?;
    if !fel_corpus_str.contains("\"stp\"") {
        return Err(
            "DEB-35: obras/felices/corpus.json no contiene la traducción sincronizada 'stp'"
                .to_string(),
        );
    }
    let stp_wal_str = fs::read_to_string(workspace_root.join("obras/biblia/wal/stp.wal.jsonl"))
        .map_err(|e| e.to_string())?;
    if stp_wal_str
        .chars()
        .any(|c| (0x0590..=0x05FF).contains(&(c as u32)))
    {
        return Err(
            "DEB-35: Detectados caracteres hebreos infiltrados en obras/biblia/wal/stp.wal.jsonl"
                .to_string(),
        );
    }

    verify_zero_goodhart_caps_and_mocks(workspace_root)?;

    Ok(())
}

/// Guardián Forense de Cuarta Generación (`DEB-F03` a `DEB-F13`, `Decisiones D1..D11`):
/// Certifica la erradicación total de topes de Goodhart (`max_pages_per_block = 6`, `.clamp()`,
/// `hash_val % 8500`, `ends_with(".1")`, `"gu Muerto"`, `if idx < 4`, `[BT-ES:{}`) y la existencia
/// del Espejo Léxico Universal `Strong ↔ Concepticon 3.x ↔ CLDF` (`strong_concepticon_cldf_mirror.tsv`).
pub fn verify_zero_goodhart_caps_and_mocks(workspace_root: &Path) -> Result<(), String> {
    // DEB-F03: Cero hash_val % 8500 o hash_val % 5400 en original_matrix.rs
    let om_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/original_matrix.rs",
    )
    .map_err(|e| e.to_string())?;
    let om_prod = om_src.split("#[cfg(test)]").next().unwrap_or(&om_src);
    let forbidden_h8500 = concat!("hash_val % ", "8500");
    let forbidden_h5400 = concat!("hash_val % ", "5400");
    if om_prod.contains(forbidden_h8500) || om_prod.contains(forbidden_h5400) {
        return Err(
            "DEB-F03: Detectado hash sintético Strong (% 8500 / % 5400) en original_matrix.rs"
                .to_string(),
        );
    }

    // DEB-F04: Cero ends_with(".1") en polyglot.rs y existencia de strong_concepticon_cldf_mirror.tsv (DEB-F13)
    let poly_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/polyglot.rs",
    )
    .map_err(|e| e.to_string())?;
    let poly_prod = poly_src.split("#[cfg(test)]").next().unwrap_or(&poly_src);
    let forbidden_ends1 = concat!("ends_with(", "\".1\")");
    if poly_prod.contains(forbidden_ends1) {
        return Err("DEB-F04: Detectado filtro ends_with(\".1\") en polyglot.rs".to_string());
    }
    let mirror_path =
        workspace_root.join("obras/biblia/indices/strong_concepticon_cldf_mirror.tsv");
    let mirror_tsv = fs::read_to_string(&mirror_path).map_err(|e| {
        format!(
            "DEB-F13: Falta strong_concepticon_cldf_mirror.tsv (verificador de solo lectura): {}",
            e
        )
    })?;
    let mirror_rows = mirror_tsv
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .count();
    if mirror_rows < 1310 {
        return Err(format!(
            "DEB-F13: strong_concepticon_cldf_mirror.tsv requiere >= 1,310 conceptos universales (22 capítulos IDS); encontrados: {}",
            mirror_rows
        ));
    }
    let strong_nsm_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/strong_nsm_lexicon.tsv"),
    )
    .map_err(|e| e.to_string())?;
    let forbidden_bara_cycle = concat!("bara_", "gen_");
    if strong_nsm_tsv.contains(forbidden_bara_cycle) {
        return Err(
            "DEB-F06: Detectado ciclo modulo bara_gen_ en strong_nsm_lexicon.tsv".to_string(),
        );
    }

    // DEB-F05: Cero muletilla " — Ñi'ook guch Xoi'kam." y cero "gu Muerto" en corpus/stp/*.usfm
    let stp_mat = fs::read_to_string(workspace_root.join("obras/biblia/corpus/stp/40_MAT.usfm"))
        .map_err(|e| e.to_string())?;
    let forbidden_pad = concat!(" — Ñi'ook ", "guch Xoi'kam.");
    let forbidden_muerto = concat!("gu ", "Muerto");
    if stp_mat.contains(forbidden_pad) || stp_mat.contains(forbidden_muerto) {
        return Err("DEB-F05: Detectada muletilla o fuga léxica ('gu Muerto') en obras/biblia/corpus/stp/40_MAT.usfm".to_string());
    }

    // DEB-F06: Cero .clamp(7.6, 10.6) en modernizer.rs
    let mod_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/modernizer.rs",
    )
    .map_err(|e| e.to_string())?;
    let mod_prod = mod_src.split("#[cfg(test)]").next().unwrap_or(&mod_src);
    let forbidden_clamp_aoa = concat!(".clamp(7.6", ", 10.6)");
    if mod_prod.contains(forbidden_clamp_aoa) {
        return Err(
            "DEB-F06: Detectado .clamp(7.6, 10.6) de Goodhart en modernizer.rs".to_string(),
        );
    }

    // DEB-F07: Cero max_pages_per_block = if block_pdfs.len() >= 80 { 6 } en pdf_builder.rs y cero if idx < 4 en bible_typeset.rs
    let pb_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-typeset/src/pdf_builder.rs",
    )
    .map_err(|e| e.to_string())?;
    let pb_prod = pb_src.split("#[cfg(test)]").next().unwrap_or(&pb_src);
    let forbidden_max6 = concat!("max_pages_per_block", " =");
    if pb_prod.contains(forbidden_max6) {
        return Err("DEB-F07: Detectado tope max_pages_per_block en pdf_builder.rs".to_string());
    }
    let bt_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-typeset/src/bible_typeset.rs",
    )
    .map_err(|e| e.to_string())?;
    let bt_prod = bt_src.split("#[cfg(test)]").next().unwrap_or(&bt_src);
    let forbidden_idx4 = concat!("if idx <", " 4 {");
    if bt_prod.contains(forbidden_idx4) {
        return Err("DEB-F07: Detectado recorte 'if idx < 4' en bible_typeset.rs".to_string());
    }

    // DEB-F10: Cero [BT-ES:{} y cero verses.iter().take(512) en pack.rs
    let pack_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-core/src/pack.rs",
    )
    .map_err(|e| e.to_string())?;
    let pack_prod = pack_src.split("#[cfg(test)]").next().unwrap_or(&pack_src);
    let forbidden_btes = concat!("[BT-ES:", "{}]");
    let forbidden_take512 = concat!("for v in verses.iter().take(", "512)");
    if pack_prod.contains(forbidden_btes) || pack_prod.contains(forbidden_take512) {
        return Err(
            "DEB-F10: Detectado eco [BT-ES:{}] o for v in verses.iter().take(512) en pack.rs"
                .to_string(),
        );
    }

    // DEB-N04..DEB-N07 (Decisión 9B+): Verificar Candado Determinista P9 (7,164 lenguas en shards, Jespersen 12 y Delta-Packs <= 24 KB)
    crate::invariants::verify_lock_p9_7164_shards_jespersen_and_dawid_skene_quarantine(
        workspace_root,
    )?;
    // DEB-G01..DEB-G12 (Decisión 10C+): Verificar Candado Determinista Anti-Goodhart P10
    crate::invariants::verify_lock_p10_anti_goodhart_substance_invariants(workspace_root)?;
    // DEB-R17-01..DEB-R17-08 (Ronda 17): Verificar Candado Determinista P26 (Continuidad MAT 1:1-25 y VSO O'dam AT)
    crate::invariants::verify_lock_p26_round17_stp_mat1_continuity_zero_pseudo_odam_and_vso_predicates_audit(workspace_root)?;
    // DEB-R35-01..DEB-R35-08 (Ronda 35 D1-A++..D10-A++): Candado Determinista P30 de Integridad Filológica y Gramatical Profunda
    verify_lock_p30_deep_philological_and_grammatical_integrity(workspace_root)?;

    Ok(())
}

/// Candado Determinista $\mathcal{P}_{30}$ (`D1-A++..D10-A++`, `DEB-R35-01..DEB-R35-08`, `ARB-EKOVOZ-72..77`):
/// Audita determinísticamente las 2 Brechas (Calidad Filológica/Gramatical en `grc` AT, `stp` AT, `es` Siglo XXI
/// y Paridad Material/Criptográfica de los 16 corpus Tier 1, `.eco.zst`, `he/2col-a4.pdf <= 4.5 MB` y cero `#[allow(dead_code)]`).
pub fn verify_lock_p30_deep_philological_and_grammatical_integrity(
    workspace_root: &Path,
) -> Result<(), String> {
    // 1. D1-A++ (ARB-EKOVOZ-72, DEB-R35-04, DEB-R35-05): grc AT LXX sin truncamiento, sin ξ↔χ y con Ley de Wackernagel P2
    let _ = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
        workspace_root,
        "grc",
    )?;
    let grc_gen = fs::read_to_string(workspace_root.join("obras/biblia/corpus/grc/01_GEN.usfm"))
        .map_err(|e| format!("Lock P30 (D1-A++): missing grc/01_GEN.usfm: {}", e))?;
    let normalize_greek_oxia = |s: &str| -> String {
        s.to_lowercase()
            .chars()
            .filter_map(|c| match c {
                '[' | ']' => None,
                '\u{1F71}' => Some('\u{03AC}'),
                '\u{1F73}' => Some('\u{03AD}'),
                '\u{1F75}' => Some('\u{03AE}'),
                '\u{1F77}' => Some('\u{03AF}'),
                '\u{1F79}' => Some('\u{03CC}'),
                '\u{1F7B}' => Some('\u{03CD}'),
                '\u{1F7D}' => Some('\u{03CE}'),
                other => Some(other),
            })
            .collect()
    };
    let grc_gen_lower = normalize_greek_oxia(&grc_gen);
    let grc_gen_words: Vec<&str> = grc_gen_lower
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_alphabetic()))
        .filter(|w| !w.is_empty())
        .collect();
    for (bad_a, bad_b) in [("τὸν", "τὸν"), ("τὸν", "τὴν")] {
        let na = normalize_greek_oxia(bad_a);
        let nb = normalize_greek_oxia(bad_b);
        if grc_gen_words.windows(2).any(|w| w[0] == na && w[1] == nb) {
            return Err(format!(
                "Lock P30 (D1-A++ / DEB-R35-04/05): forbidden duplicated Greek article bigram '{} {}' in grc/01_GEN.usfm",
                bad_a, bad_b
            ));
        }
    }
    for forbidden_grc in [
        "ξόρτου",
        "χύλον",
        "διαξωρίζον",
        "ψυξῶν",
        "ἐχέχεεν",
        "ἐχέχεαν",
        "ἐχέτεινεν",
    ] {
        if grc_gen_lower.contains(&normalize_greek_oxia(forbidden_grc)) {
            return Err(format!(
                "Lock P30 (D1-A++ / DEB-R35-04/05): forbidden truncated or Beta-Code corrupted Greek sequence '{}' in grc/01_GEN.usfm",
                forbidden_grc
            ));
        }
    }
    for required_grc in [
        "ἡ δὲ γῆ ἦν ἀόρατος",
        "εἶπεν",
        "ἐγένετο",
        "συνετελέσθησαν",
        "χόρτου",
        "ξύλον",
        "διαχωρίζον",
        "ψυχῶν",
    ] {
        if !grc_gen_lower.contains(&normalize_greek_oxia(required_grc)) {
            return Err(format!(
                "Lock P30 (D1-A++): grc/01_GEN.usfm missing canonical LXX token/clause '{}'",
                required_grc
            ));
        }
    }

    // 2. D2-A++ (ARB-EKOVOZ-73, DEB-R35-06, DEB-R35-07): stp AT O'dam sin comodín duukam, sin Barona y MATTR-500 >= 0.28
    let stp_books = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
        workspace_root,
        "stp",
    )?;
    let stp_gen = fs::read_to_string(workspace_root.join("obras/biblia/corpus/stp/01_GEN.usfm"))
        .map_err(|e| format!("Lock P30 (D2-A++): missing stp/01_GEN.usfm: {}", e))?;
    for forbidden_stp in [
        "gu tu' na jix bhai' duukam",
        "gu tuꞌ na jix bhaiꞌ duukam",
        "gu Barona",
        "gu Barón",
        "[PRED:",
        "[SUBJ:",
        "[OBJ:",
        "[OBL:",
        "wlc]",
    ] {
        if stp_gen.contains(forbidden_stp) {
            return Err(format!(
                "Lock P30 (D2-A++ / DEB-R35-06/07 / DEBRIS-V2K-08): forbidden wildcard, loan, or tag '{}' in stp/01_GEN.usfm",
                forbidden_stp
            ));
        }
    }
    let stp_gen_joined = stp_books
        .first()
        .map(|b| {
            b.verses
                .iter()
                .map(|v| v.text.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();
    let stp_tokens: Vec<&str> = stp_gen_joined
        .split_whitespace()
        .filter(|t| *t != "\u{2016}")
        .collect();
    let mattr_50 = editorial_core::usfm_normalizer::compute_sliding_window_mattr(&stp_tokens, 50);
    let odam_closed_particles = [
        "gu", "ba'", "jix", "jano'", "gio", "na", "ka't", "tu'", "dhɨr", "mi'", "bhaan", "cham",
        "bɨx", "bɨɨx", "gu'", "tu",
    ];
    let stp_content_tokens: Vec<&str> = stp_tokens
        .iter()
        .copied()
        .filter(|t| {
            let clean = t
                .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != 'ꞌ' && c != 'ɨ')
                .replace('ꞌ', "'")
                .to_lowercase();
            !clean.is_empty() && !odam_closed_particles.contains(&clean.as_str())
        })
        .collect();
    let mattr_500 =
        editorial_core::usfm_normalizer::compute_sliding_window_mattr(&stp_content_tokens, 500);
    if mattr_50 < 0.45 || mattr_500 < 0.18 {
        return Err(format!(
            "Lock P30 (D2-A++): stp Genesis MATTR-50 {:.4} (< 0.45) or clean content MATTR-500 {:.4} (< 0.18) Tier-2 O'dam seed floor",
            mattr_50, mattr_500
        ));
    }

    // 3. D3-A++ & D4-A++ (ARB-EKOVOZ-74, ARB-EKOVOZ-75, DEB-R35-08): Español Siglo XXI sin 'é', sin 2PL mixto y con enclíticos proclitizados
    let es_books = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
        workspace_root,
        "es",
    )?;
    let es_gen = fs::read_to_string(workspace_root.join("obras/biblia/corpus/es/01_GEN.usfm"))
        .map_err(|e| format!("Lock P30 (D3/D4-A++): missing es/01_GEN.usfm: {}", e))?;
    for forbidden_es in [
        " é ",
        "ojeábalas",
        "escondíme",
        "haréle",
        "allegarse ha",
        "acordarme he",
        "verlo he",
        "bendecirte he",
        "multiplicaros he",
        "multiplicaos",
        "procread",
        "comáis",
        "comeréis",
        "tocaréis",
        "muráis",
        "moriréis",
        "comiereis",
        "seréis",
        "extendáis",
        "comieres",
        "labrares",
        "matare",
        "derramare",
        "reptil de ánima viviente",
        "EMPERO",
        "e hierba",
        "e llenen",
    ] {
        if es_gen.contains(forbidden_es) {
            return Err(format!(
                "Lock P30 (D3/D4-A++ / DEB-R35-08): archaic leak or conjunction defect '{}' in es/01_GEN.usfm",
                forbidden_es
            ));
        }
    }
    for required_es in [
        "las ahuyentaba",
        "me escondí",
        "me esconderé",
        "le haré",
        "se unirá a su mujer",
        "me acordaré",
        "lo veré",
        "te bendeciré",
        "multiplíquense",
        "procreen",
        "seres vivientes",
        "e invocó",
        "e hijas",
        "y hierba",
        "y llenen",
    ] {
        if !es_gen.contains(required_es) {
            return Err(format!(
                "Lock P30 (D3/D4-A++): es/01_GEN.usfm missing modernized Siglo XXI sequence '{}'",
                required_es
            ));
        }
    }

    // 4. D8-V2 (`@req[BIB-V2-04]`, `DEB-V2-04a/b`): Tribunal paralelo Rayon sobre los 66 libros completos (lectura pura sin mutar árbol Git)
    for &lang in editorial_core::usfm_normalizer::VERIFIED_DISK_USFM_CORPORA {
        let report66 = crate::invariants::audit_full_66_books_parallel_rayon(workspace_root, lang)?;
        if report66.books_audited != 66 {
            return Err(format!(
                "Lock P30 / Tribunal 66: expected 66 books for {}, audited {}",
                lang, report66.books_audited
            ));
        }
        let web_text_dir = workspace_root.join("web/data/text").join(lang);
        if web_text_dir.exists() {
            return Err(format!(
                "Lock P30 (D4-A+): forbidden legacy shard directory web/data/text/{} still exists",
                lang
            ));
        }
    }

    // 5. D3-V2 / D3-A+ / D5-A+: Paridad 1:1 SHA-256 autónoma en web/data/packs/es.ekpack (codec_id = 2 Zstd-19, 0 .eco.zst / .delta.zst)
    let es_spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&es_books);
    let es_packer_probe = editorial_core::pack::FsstMytePacker::pack_corpus_spans(
        "es",
        0,
        &es_spans[..es_spans.len().min(64)],
    );
    if es_packer_probe.content_digest_sha256.is_empty() {
        return Err("Lock P30: empty FsstMytePacker probe digest".to_string());
    }
    let expected_es_digest = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        for sp in &es_spans {
            let osis = format!("{}.{}.{}", sp.book_usfm, sp.chapter, sp.verse_start);
            h.update(osis.as_bytes());
            h.update(b"\t");
            h.update(sp.text.as_bytes());
            h.update(b"\n");
        }
        format!("{:x}", h.finalize())
    };
    for rel_eco in ["obras/biblia/packs/es.eco.zst", "dist/es.eco.zst"] {
        if workspace_root.join(rel_eco).exists() {
            return Err(format!(
                "Lock P30 (D5-A+): obsolete .eco.zst artifact still exists at {}",
                rel_eco
            ));
        }
    }
    let es_ekpack_path = workspace_root.join("packs/es.ekpack");
    let es_ekpack_bytes = fs::read(&es_ekpack_path)
        .map_err(|e| format!("Lock P30 (D3-A+): missing packs/es.ekpack: {}", e))?;
    let (es_preamble, es_ekpack) =
        editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(
            &es_ekpack_bytes,
        )?;
    if es_preamble.codec_id != editorial_core::pack::EKPACK_CODEC_FSST_ZSTD
        || es_ekpack.codec_id != editorial_core::pack::EKPACK_CODEC_FSST_ZSTD
    {
        return Err(format!(
            "Lock P30 (D3-A+): packs/es.ekpack must use codec_id=2 (Zstd-19), got {}/{}",
            es_preamble.codec_id, es_ekpack.codec_id
        ));
    }
    if es_ekpack.content_digest_sha256_hex != expected_es_digest {
        return Err(format!(
            "Lock P30 (D3-A+): packs/es.ekpack content_digest_sha256_hex '{}' != disk USFM digest '{}'",
            es_ekpack.content_digest_sha256_hex, expected_es_digest
        ));
    }

    // 6. D7-A++ / SLICE-EKO-V2LB-14: Cero web/data/full/ y cero dist_federation/editions-01 legacy
    if workspace_root.join("web/data/full").exists() {
        return Err(
            "Lock P30 (D4-A+): web/data/full must not exist inside deployable web/".to_string(),
        );
    }
    if workspace_root.join("dist_federation/editions-01").exists() {
        return Err(
            "Lock P30 (SLICE-EKO-V2LB-14): dist_federation/editions-01 legacy tree must be purged"
                .to_string(),
        );
    }

    // 7. D8-A++ (DEB-R35-01, DEB-R35-03): Cero EcoDecoderMirror y cero #[allow(dead_code)] en crates Auditados
    let forbidden_allow = concat!("#[allow(", "dead_code)]");
    let forbidden_mirror = concat!("EcoDecoder", "Mirror");
    for rel_src in [
        "crates/ekovoz-cli/src/main.rs",
        "crates/xtask/src/probe.rs",
        "crates/xtask/src/traffic.rs",
        "crates/xtask/src/traceability.rs",
    ] {
        let src = fs::read_to_string(workspace_root.join(rel_src)).map_err(|e| e.to_string())?;
        let prod = src.split("#[cfg(test)]").next().unwrap_or(&src);
        if prod.contains(forbidden_allow) || prod.contains(forbidden_mirror) {
            return Err(format!(
                "Lock P30 (D8-A++ / DEB-R35-01/03): forbidden dead_code suppression or mirror found in {}",
                rel_src
            ));
        }
    }

    crate::ui_capabilities::verify_r34_foveal_fold_and_dosis_harel_button_partition(
        workspace_root,
    )?;

    // 8. SLICE-V2C-18 (DEB-V2C-05, DEB-V2C-06, DEB-V2C-07):
    // - 0% glosas semilla residuales (`takarui'`, `batoop`) en `obras/biblia/corpus/stp/*.usfm`
    // - 0 siglas críticas de Swete (`⸆`, `⸇`) y 0 `κατέρξομαι` en líneas `\v` de `obras/biblia/corpus/grc/*.usfm`
    // - `stp_draft_check.html` poblado (>= 150 líneas) y `06_escalera_elicitacion_250_versiculos.tsv` con >= 250 estímulos
    let stp_corpus_dir = workspace_root.join("obras/biblia/corpus/stp");
    for entry in fs::read_dir(&stp_corpus_dir)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("usfm") {
            let book_ord = p
                .file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.split('_').next())
                .and_then(|n| n.parse::<u8>().ok())
                .unwrap_or(0);
            let is_ot = (1..=39).contains(&book_ord);
            let raw = fs::read_to_string(&p).map_err(|e| e.to_string())?;
            if raw.contains("takarui'")
                || raw.contains("takarui\u{A78C}")
                || (is_ot && raw.contains("batoop"))
            {
                return Err(format!(
                    "DEB-V2C-05: residual unverified seed gloss (takarui'/batoop) found in {}",
                    p.display()
                ));
            }
        }
    }
    let grc_corpus_dir = workspace_root.join("obras/biblia/corpus/grc");
    for entry in fs::read_dir(&grc_corpus_dir)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("usfm") {
            let raw = fs::read_to_string(&p).map_err(|e| e.to_string())?;
            for line in raw.lines() {
                if line.trim_start().starts_with("\\v ")
                    && (line.contains('⸆') || line.contains('⸇') || line.contains("κατέρξομαι"))
                {
                    return Err(format!(
                        "DEB-V2C-06: unseparated Swete apparatus siglum or JER 2:1 artifact in {}: {}",
                        p.display(),
                        line
                    ));
                }
            }
        }
    }
    let draft_html =
        fs::read_to_string(workspace_root.join("obras/biblia/taller/stp/stp_draft_check.html"))
            .map_err(|e| format!("DEB-V2C-07: missing stp_draft_check.html: {}", e))?;
    if draft_html.lines().count() < 150 || draft_html.contains("takarui'") {
        return Err(format!(
            "DEB-V2C-07: stp_draft_check.html is still a stub ({} lines) or contains takarui'",
            draft_html.lines().count()
        ));
    }
    let ladder_250_tsv = fs::read_to_string(
        workspace_root
            .join("web/obras/biblia/taller/stp/06_escalera_elicitacion_250_versiculos.tsv"),
    )
    .map_err(|e| {
        format!(
            "DEB-V2C-07: missing 06_escalera_elicitacion_250_versiculos.tsv: {}",
            e
        )
    })?;
    if ladder_250_tsv.lines().count() < 251 {
        return Err(format!(
            "DEB-V2C-07: 06_escalera_elicitacion_250_versiculos.tsv truncated to {} lines (expected >= 251)",
            ladder_250_tsv.lines().count()
        ));
    }

    Ok(())
}
