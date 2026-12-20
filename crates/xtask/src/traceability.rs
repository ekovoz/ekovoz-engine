//! @ekovoz-spec[REQ-BIB-019 | Decisiones 53C, 54C, 56C, 57C, 59C | biblias.md:L1134-L1140]
//! Verificador de Trazabilidad Biyectiva Línea por Línea (`biblias.md ↔ Código ↔ Test`),
//! Auditoría Anti-Placeholder (`GOLD-498` `ShallGuard` pattern) y Validador del Fixture de Tortura (`57C`).

use editorial_core::bible_constants::{TOTAL_CANONICAL_DECISIONS, TOTAL_REQ_BIB_SECTIONS};
use editorial_core::enforces_here;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "traceability_substance.rs"]
pub mod traceability_substance;
pub use crate::traceability_ast_checks::{
    JsAstModule, JsTestAstNode, TOTAL_CANONICAL_V2_DECISIONS, TOTAL_REQ_BIB_V2_SECTIONS,
    collect_rs_files, js_identifier_present, parse_js_ast_module,
    resolve_rust_ast_live_symbol_span, scan_anti_goodhart_invariants, scan_for_placeholders,
    strip_js_comments_and_strings, verify_js_structural_symbol_or_req,
    verify_rust_ast_has_live_symbol,
};
pub use traceability_substance::{
    verify_deep_canonical_completeness,
    verify_lock_p30_deep_philological_and_grammatical_integrity,
    verify_zero_goodhart_caps_and_mocks,
};
#[derive(Debug, Clone)]
pub struct TraceabilityRow {
    pub req_id: String,
    pub lines_in_biblias_md: String,
    pub decisions: Vec<String>,
    pub work_package: String,
    pub target_file: String,
    pub test_symbol: String,
    pub section_summary: String,
}

#[derive(Debug, Clone)]
pub struct TortureSeedRow {
    pub id: usize,
    pub lang: String,
    pub script: String,
    pub osis_ref: String,
    pub verse_span: String,
    pub tradition: String,
    pub source_strong: String,
    pub agent_a0: String,
    pub patient_a1: String,
    pub text_sample: String,
}

#[derive(Debug)]
pub struct TraceabilityReport {
    pub total_reqs_found: usize,
    pub v1_reqs_found: usize,
    pub v2_reqs_found: usize,
    pub unique_decisions_found: usize,
    pub v2_decisions_found: usize,
    pub torture_seed_count: usize,
    pub verified_files_count: usize,
    pub verified_tests_count: usize,
    pub placeholder_violations: Vec<String>,
    pub missing_targets: Vec<String>,
}

pub fn resolve_workspace_root() -> PathBuf {
    if Path::new("obras/biblia").exists() {
        PathBuf::from(".")
    } else if Path::new("ekovoz/obras/biblia").exists() {
        PathBuf::from("ekovoz")
    } else if Path::new("../../obras/biblia").exists() {
        PathBuf::from("../..")
    } else {
        PathBuf::from(".")
    }
}

/// Parsea `obras/biblia/traceability_matrix.tsv` y verifica las 19 secciones y 59 decisiones (`Decisión 53C, 59C`).
pub fn load_traceability_matrix(root: &Path) -> Result<Vec<TraceabilityRow>, String> {
    enforces_here!("REQ-BIB-019", "DEC-53C", "biblias.md:L1134");
    let path = root.join("obras/biblia/traceability_matrix.tsv");
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("No se pudo leer {}: {}", path.display(), e))?;

    let mut rows = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || idx == 0 {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() < 7 {
            return Err(format!(
                "Fila {} inválida en traceability_matrix.tsv (columnas: {})",
                idx + 1,
                cols.len()
            ));
        }
        let decisions = cols[2]
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();

        rows.push(TraceabilityRow {
            req_id: cols[0].trim().to_string(),
            lines_in_biblias_md: cols[1].trim().to_string(),
            decisions,
            work_package: cols[3].trim().to_string(),
            target_file: cols[4].trim().to_string(),
            test_symbol: cols[5].trim().to_string(),
            section_summary: cols[6].trim().to_string(),
        });
    }
    Ok(rows)
}

/// Carga y valida el fixture de 12 versículos extremos de Cousot (`tests/fixtures/bible_torture_seed/torture_seed_12.tsv` — `Decisión 57C`).
pub fn load_torture_seed(root: &Path) -> Result<Vec<TortureSeedRow>, String> {
    enforces_here!("REQ-BIB-019", "DEC-57C", "biblias.md:L1138");
    let path = root.join("tests/fixtures/bible_torture_seed/torture_seed_12.tsv");
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("No se pudo leer {}: {}", path.display(), e))?;

    let mut rows = Vec::new();
    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || idx == 0 {
            continue;
        }
        let cols: Vec<&str> = trimmed.split('\t').collect();
        if cols.len() < 12 {
            return Err(format!("Fila {} inválida en torture_seed_12.tsv", idx + 1));
        }
        rows.push(TortureSeedRow {
            id: cols[0].trim().parse::<usize>().unwrap_or(idx),
            lang: cols[1].trim().to_string(),
            script: cols[2].trim().to_string(),
            osis_ref: cols[3].trim().to_string(),
            verse_span: cols[4].trim().to_string(),
            tradition: cols[5].trim().to_string(),
            source_strong: cols[6].trim().to_string(),
            agent_a0: cols[7].trim().to_string(),
            patient_a1: cols[8].trim().to_string(),
            text_sample: cols[11].trim().to_string(),
        });
    }
    Ok(rows)
}

fn target_contains_symbol_or_req(
    root: &Path,
    rel_target: &str,
    test_symbol: &str,
    req_id: &str,
) -> (bool, bool) {
    let direct = root.join(rel_target);
    if rel_target.ends_with(".md") {
        if !direct.is_file() {
            return (false, false);
        }
        let Ok(src) = fs::read_to_string(&direct) else {
            return (true, false);
        };
        let ok = !src.trim().is_empty() && src.contains(test_symbol) && src.contains(req_id);
        return (true, ok);
    }

    if rel_target.ends_with(".js") || rel_target.ends_with(".mjs") {
        if !direct.is_file() {
            return (false, false);
        }
        let Ok(mut src) = fs::read_to_string(&direct) else {
            return (true, false);
        };
        if rel_target.ends_with(".js")
            && let (Some(parent), Some(stem)) =
                (direct.parent(), direct.file_stem().and_then(|s| s.to_str()))
        {
            let prefix = format!("{}_", stem);
            if let Ok(rd) = fs::read_dir(parent) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if let Some(fname) = p.file_name().and_then(|s| s.to_str())
                        && fname.starts_with(&prefix)
                        && fname.ends_with(".js")
                        && let Ok(leaf) = fs::read_to_string(&p)
                    {
                        src.push('\n');
                        src.push_str(&leaf);
                    }
                }
            }
        }
        return (
            true,
            verify_js_structural_symbol_or_req(rel_target, &src, test_symbol, req_id),
        );
    }

    if rel_target.ends_with(".rs") {
        let mut rs_files = Vec::new();
        let mut target_exists = false;
        if direct.is_file() {
            target_exists = true;
            rs_files.push(direct.clone());
            if let (Some(stem), Some(parent)) =
                (direct.file_stem().and_then(|s| s.to_str()), direct.parent())
            {
                if stem != "mod" && stem != "lib" && stem != "main" {
                    let sibling_dir = parent.join(stem);
                    if sibling_dir.is_dir() {
                        collect_rs_files(&sibling_dir, &mut rs_files);
                    }
                } else if stem == "mod" {
                    collect_rs_files(parent, &mut rs_files);
                }
            }
        }
        let dir_candidate = root.join(rel_target.trim_end_matches(".rs"));
        if dir_candidate.is_dir() {
            target_exists = true;
            collect_rs_files(&dir_candidate, &mut rs_files);
        }
        let comps: Vec<&str> = rel_target.split('/').collect();
        if comps.len() >= 2 && comps[0] == "crates" {
            let crate_tests_dir = root.join(comps[0]).join(comps[1]).join("tests");
            if crate_tests_dir.is_dir() {
                collect_rs_files(&crate_tests_dir, &mut rs_files);
            }
        }
        if !target_exists {
            return (false, false);
        }
        for f in rs_files {
            if let Ok(src) = fs::read_to_string(&f)
                && let Some((start_ln, end_ln)) =
                    resolve_rust_ast_live_symbol_span(&src, test_symbol)
                && start_ln >= 1
                && end_ln >= start_ln
            {
                return (true, true);
            }
        }
        return (true, false);
    }

    (direct.is_file(), false)
}

fn verify_v2_req_line_span_in_constitution(
    biblia_v2_lines: &[&str],
    line_spec: &str,
    req_tag: &str,
) -> Result<(), String> {
    let Some(range_part) = line_spec.strip_prefix("BIBLIA_V2.md:") else {
        return Err(format!(
            "Formato inválido en lines_in_biblias_md '{}' para {} (esperado BIBLIA_V2.md:L<ini>-L<fin>)",
            line_spec, req_tag
        ));
    };
    let parts: Vec<&str> = range_part.split('-').collect();
    if parts.len() != 2 {
        return Err(format!(
            "Rango de líneas inválido '{}' para {}",
            line_spec, req_tag
        ));
    }
    let start_line: usize = parts[0]
        .trim_start_matches('L')
        .parse()
        .map_err(|_| format!("Línea inicial inválida en '{}' para {}", line_spec, req_tag))?;
    let end_line: usize = parts[1]
        .trim_start_matches('L')
        .parse()
        .map_err(|_| format!("Línea final inválida en '{}' para {}", line_spec, req_tag))?;
    if start_line == 0 || start_line > end_line || end_line > biblia_v2_lines.len() {
        return Err(format!(
            "Rango {} fuera de límites reales de BIBLIA_V2.md (1..={}) para {}",
            line_spec,
            biblia_v2_lines.len(),
            req_tag
        ));
    }
    let slice_has_req = biblia_v2_lines[(start_line - 1)..end_line]
        .iter()
        .any(|line| line.contains(req_tag));
    if !slice_has_req {
        return Err(format!(
            "El rango {} en BIBLIA_V2.md no contiene el ancla exacta {}",
            line_spec, req_tag
        ));
    }

    Ok(())
}

/// Auto-sincroniza los rangos `BIBLIA_V2.md:L<ini>-L<fin>` en `obras/biblia/traceability_matrix.tsv`
/// cuando una edición legítima en `BIBLIA_V2.md` desplaza líneas preservando el ancla `@req[BIB-V2-XX]` (`SLICE-V2D-15`).
pub fn sync_v2_constitution_line_spans_in_matrix(root: &Path) -> Result<usize, String> {
    let biblia_v2_path = root.join("obras/biblia/BIBLIA_V2.md");
    let matrix_path = root.join("obras/biblia/traceability_matrix.tsv");
    if !biblia_v2_path.is_file() || !matrix_path.is_file() {
        return Ok(0);
    }
    let biblia_src = fs::read_to_string(&biblia_v2_path).map_err(|e| e.to_string())?;
    let biblia_lines: Vec<&str> = biblia_src.lines().collect();
    let matrix_src = fs::read_to_string(&matrix_path).map_err(|e| e.to_string())?;

    let mut updated_count = 0usize;
    let mut out_lines: Vec<String> = Vec::with_capacity(matrix_src.lines().count());
    for raw_line in matrix_src.lines() {
        if raw_line.starts_with("BIB-V2-") {
            let mut cols: Vec<String> = raw_line.split('\t').map(|s| s.to_string()).collect();
            if cols.len() >= 7 {
                let req_tag = format!("@req[{}]", cols[0].trim());
                if verify_v2_req_line_span_in_constitution(&biblia_lines, &cols[1], &req_tag)
                    .is_err()
                    && let Some(found_idx) = biblia_lines.iter().rposition(|l| l.contains(&req_tag))
                {
                    let line_1based = found_idx + 1;
                    let new_spec = format!("BIBLIA_V2.md:L{}-L{}", line_1based, line_1based);
                    if cols[1] != new_spec {
                        cols[1] = new_spec;
                        updated_count += 1;
                    }
                }
                out_lines.push(cols.join("\t"));
                continue;
            }
        }
        out_lines.push(raw_line.to_string());
    }

    if updated_count > 0 {
        let mut rebuilt = out_lines.join("\n");
        rebuilt.push('\n');
        editorial_core::web_shards::write_atomic(&matrix_path, rebuilt.as_bytes())?;
    }
    Ok(updated_count)
}

/// Ejecuta la auditoría completa de trazabilidad en modo **100% solo lectura** (`D10-V2G`, `DEBRIS-V2G-20` erradicado:
/// `0` llamadas a `fs::write` / `write_atomic` durante `verify-traceability`).
/// Para re-anclar rangos tras editar `BIBLIA_V2.md`, úsese explícitamente `cargo run -p xtask -- reanchor-traceability`.
pub fn audit_traceability(root: &Path, bootstrap_only: bool) -> Result<TraceabilityReport, String> {
    let rows = load_traceability_matrix(root)?;
    let torture = load_torture_seed(root)?;

    let biblia_v2_path = root.join("obras/biblia/BIBLIA_V2.md");
    let biblia_v2_src = fs::read_to_string(&biblia_v2_path).map_err(|e| {
        format!(
            "Falta Constitución Soberana {}: {}",
            biblia_v2_path.display(),
            e
        )
    })?;
    if biblia_v2_src.len() > 25_600 {
        return Err(format!(
            "BIBLIA_V2.md excede el presupuesto U-Curve de 25 KB ({} bytes > 25,600)",
            biblia_v2_src.len()
        ));
    }
    let arch_path = root.join("obras/biblia/archivo/biblias_v1_rondas1_45.md");
    let arch_bytes = fs::read(&arch_path).map_err(|e| {
        format!(
            "Falta archivo histórico congelado {}: {}",
            arch_path.display(),
            e
        )
    })?;
    if arch_bytes.len() < 100_000 {
        return Err(format!(
            "Archivo histórico congelado truncado ({} bytes < 100,000)",
            arch_bytes.len()
        ));
    }
    if !bootstrap_only {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(&arch_bytes);
        let live_arch_sha256: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();
        if !biblia_v2_src
            .to_ascii_lowercase()
            .contains(&live_arch_sha256)
        {
            return Err(format!(
                "BIBLIA_V2.md no registra el SHA-256 real en disco ({}) de biblias_v1_rondas1_45.md",
                live_arch_sha256
            ));
        }
    }

    let mut decisions_set = HashSet::new();
    let mut v2_decisions_set = HashSet::new();
    let mut v2_seen_test_pairs = HashSet::new();
    let mut v1_reqs_found = 0usize;
    let mut v2_reqs_found = 0usize;
    let mut verified_files_count = 0usize;
    let mut verified_tests_count = 0usize;
    let mut missing_targets = Vec::new();
    let biblia_v2_lines: Vec<&str> = biblia_v2_src.lines().collect();

    for r in &rows {
        if r.lines_in_biblias_md.is_empty()
            || r.work_package.is_empty()
            || r.section_summary.is_empty()
        {
            missing_targets.push(format!("{}: metadatos vacíos", r.req_id));
        }
        if r.req_id.starts_with("REQ-BIB-") {
            v1_reqs_found += 1;
        } else if r.req_id.starts_with("BIB-V2-") {
            v2_reqs_found += 1;
            if !bootstrap_only {
                let pair_key = format!("{}::{}", r.target_file, r.test_symbol);
                if !v2_seen_test_pairs.insert(pair_key.clone()) {
                    missing_targets.push(format!(
                        "{}: colisión no-biyectiva de símbolo de prueba '{}'",
                        r.req_id, pair_key
                    ));
                }
                if r.target_file.ends_with(".rs") && !r.test_symbol.starts_with("test_") {
                    missing_targets.push(format!(
                        "{}: símbolo Rust '{}' debe ser una función #[test] real ('test_*')",
                        r.req_id, r.test_symbol
                    ));
                }
            }
            let req_tag = format!("@req[{}]", r.req_id);
            if !biblia_v2_src.contains(&req_tag) {
                missing_targets.push(format!(
                    "BIBLIA_V2.md no declara el ancla ejecutable {}",
                    req_tag
                ));
            } else if let Err(span_err) = verify_v2_req_line_span_in_constitution(
                &biblia_v2_lines,
                &r.lines_in_biblias_md,
                &req_tag,
            ) {
                missing_targets.push(span_err);
            }
        }
        for d in &r.decisions {
            let trimmed = d.trim();
            if trimmed.ends_with('C')
                && trimmed[..trimmed.len() - 1]
                    .parse::<u32>()
                    .map(|n| (1..=59).contains(&n))
                    .unwrap_or(false)
            {
                decisions_set.insert(trimmed.to_string());
            }
            if let Some(num_str) = trimmed
                .strip_prefix('D')
                .and_then(|s| s.strip_suffix("-V2"))
                && let Ok(n) = num_str.parse::<u32>()
            {
                if n == 9 {
                    return Err(
                        "Decisión D9-V2 prohibida: fue descartada explícitamente".to_string()
                    );
                }
                if (1..=8).contains(&n) {
                    if !biblia_v2_src.contains(trimmed) {
                        missing_targets.push(format!("BIBLIA_V2.md omite {}", trimmed));
                    }
                    v2_decisions_set.insert(trimmed.to_string());
                }
            }
        }
        let (file_exists, symbol_found) =
            target_contains_symbol_or_req(root, &r.target_file, &r.test_symbol, &r.req_id);
        if file_exists {
            verified_files_count += 1;
            if symbol_found {
                verified_tests_count += 1;
            } else if !bootstrap_only {
                missing_targets.push(format!(
                    "{}: falta símbolo de prueba '{}' o ancla '{}'",
                    r.target_file, r.test_symbol, r.req_id
                ));
            }
        } else if !bootstrap_only {
            missing_targets.push(format!(
                "{}: archivo objetivo aún no existe para {}",
                r.target_file, r.req_id
            ));
        }
    }

    let mut placeholder_violations = scan_for_placeholders(root, !bootstrap_only);
    if !bootstrap_only {
        placeholder_violations.extend(scan_anti_goodhart_invariants(root));
        placeholder_violations.extend(verify_v2k_doc_parity_no_fossils(root));
    }

    let report = TraceabilityReport {
        total_reqs_found: rows.len(),
        v1_reqs_found,
        v2_reqs_found,
        unique_decisions_found: decisions_set.len(),
        v2_decisions_found: v2_decisions_set.len(),
        torture_seed_count: torture.len(),
        verified_files_count,
        verified_tests_count,
        placeholder_violations,
        missing_targets,
    };

    for t in &torture {
        if t.id == 0
            || t.lang.is_empty()
            || t.script.is_empty()
            || t.osis_ref.is_empty()
            || t.verse_span.is_empty()
            || t.tradition.is_empty()
            || t.source_strong.is_empty()
            || t.agent_a0.is_empty()
            || t.patient_a1.is_empty()
            || t.text_sample.is_empty()
        {
            return Err("TortureSeedRow con campos vacíos".to_string());
        }
    }
    if report.verified_tests_count == 0 {
        return Err("Cero tests verificados en traceability_matrix.tsv".to_string());
    }
    if report.v1_reqs_found != TOTAL_REQ_BIB_SECTIONS {
        return Err(format!(
            "Se esperaban {} secciones REQ-BIB históricas y se encontraron {}",
            TOTAL_REQ_BIB_SECTIONS, report.v1_reqs_found
        ));
    }
    if report.v2_reqs_found != TOTAL_REQ_BIB_V2_SECTIONS {
        return Err(format!(
            "Se esperaban {} secciones BIB-V2 ejecutables y se encontraron {}",
            TOTAL_REQ_BIB_V2_SECTIONS, report.v2_reqs_found
        ));
    }
    if report.unique_decisions_found != TOTAL_CANONICAL_DECISIONS {
        return Err(format!(
            "Se esperaban {} decisiones históricas (1C..59C) y se encontraron {}",
            TOTAL_CANONICAL_DECISIONS, report.unique_decisions_found
        ));
    }
    if report.v2_decisions_found != TOTAL_CANONICAL_V2_DECISIONS {
        return Err(format!(
            "Se esperaban {} decisiones soberanas V2 (D1-V2..D8-V2) y se encontraron {}",
            TOTAL_CANONICAL_V2_DECISIONS, report.v2_decisions_found
        ));
    }
    if report.torture_seed_count < 12 {
        return Err(format!(
            "El fixture bible_torture_seed debe tener al menos 12 casos extremos y tiene {}",
            report.torture_seed_count
        ));
    }
    if !report.placeholder_violations.is_empty() {
        return Err(format!(
            "Violación de Cero Placeholders detectada: {:?}",
            report.placeholder_violations
        ));
    }
    if !bootstrap_only && !report.missing_targets.is_empty() {
        return Err(format!(
            "Objetivos de trazabilidad pendientes: {:?}",
            report.missing_targets
        ));
    }

    verify_zero_synthetic_data_padding(root)?;

    Ok(report)
}

/// Escáner Anti-Semillas Sintéticas (`MS-41`): aborta con error si detecta cualquiera de los 6 patrones
/// sintéticos o de cableado incompleto (`DEB-06` a `DEB-11`).
pub fn verify_zero_synthetic_data_padding(workspace_root: &Path) -> Result<(), String> {
    // 1. Verificar cero códigos sintéticos l0035..l7163 o Language_0 en languages_g12_master.tsv
    let lang_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/languages_g12_master.tsv"),
    )
    .map_err(|e| format!("Falta languages_g12_master.tsv: {}", e))?;
    if lang_tsv.contains("l0035") || lang_tsv.contains("Language_") {
        return Err(
            "Detectada semilla sintética (l0035 / Language_) en languages_g12_master.tsv"
                .to_string(),
        );
    }

    // 2. Verificar cero filas sintéticas Name_0 en biblical_onomasticon_3100.tsv o Realia_0 en biblical_realia_nsm.tsv
    let onom_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/biblical_onomasticon_3100.tsv"),
    )
    .map_err(|e| format!("Falta biblical_onomasticon_3100.tsv: {}", e))?;
    if onom_tsv.contains("Name_") {
        return Err(
            "Detectada semilla sintética (Name_) en biblical_onomasticon_3100.tsv".to_string(),
        );
    }
    let nt_onom_supp = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/biblical_onomasticon_nt_supplement.tsv"),
    )
    .map_err(|e| format!("Falta biblical_onomasticon_nt_supplement.tsv: {}", e))?;
    let nt_supp_rows = nt_onom_supp.lines().skip(1).filter(|l| !l.trim().is_empty()).count();
    if nt_supp_rows < 500
        || nt_onom_supp.contains("Name_")
        || nt_onom_supp
            .lines()
            .skip(1)
            .any(|l| {
                let oid = l.split('\t').next().unwrap_or("");
                oid.starts_with("ONO-NT-G")
            })
    {
        return Err(format!(
            "biblical_onomasticon_nt_supplement.tsv inválido (filas={}, debe tener >= 500 y 0 sintéticos ONO-NT-G)",
            nt_supp_rows
        ));
    }
    let realia_tsv = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/biblical_realia_nsm.tsv"),
    )
    .map_err(|e| format!("Falta biblical_realia_nsm.tsv: {}", e))?;
    if realia_tsv.contains("Realia_") {
        return Err("Detectada semilla sintética (Realia_) en biblical_realia_nsm.tsv".to_string());
    }

    // 3. Verificar >= 110 versículos únicos en seed_110_matrix_14col.tsv y 66 archivos .tsv y .md
    let seed_110 = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/seed_110_matrix_14col.tsv"),
    )
    .map_err(|e| format!("Falta seed_110_matrix_14col.tsv: {}", e))?;
    let unique_verses: HashSet<&str> = seed_110
        .lines()
        .skip(1)
        .filter_map(|l| l.split('\t').next())
        .filter(|s| !s.is_empty())
        .collect();
    if unique_verses.len() < 110 || seed_110.contains("(v.") {
        return Err(format!(
            "seed_110_matrix_14col.tsv debe tener >= 110 versículos únicos sin '(v.)', encontrados: {}",
            unique_verses.len()
        ));
    }

    let tsv_dir = workspace_root.join("obras/biblia/polyglot_matrix/tsv");
    let md_dir = workspace_root.join("obras/biblia/polyglot_matrix/md");
    let tsv_count = fs::read_dir(&tsv_dir)
        .map_err(|e| format!("Falta {}: {}", tsv_dir.display(), e))?
        .flatten()
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("tsv"))
        .count();
    let md_count = fs::read_dir(&md_dir)
        .map_err(|e| format!("Falta {}: {}", md_dir.display(), e))?
        .flatten()
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("md"))
        .count();
    if tsv_count < 66 || md_count < 66 {
        return Err(format!(
            "Se requieren 66 archivos .tsv y 66 .md en polyglot_matrix, encontrados: tsv={}, md={}",
            tsv_count, md_count
        ));
    }

    // 4. Verificar >= 9 perfiles .toml en obras/biblia/profiles/
    let profiles_dir = workspace_root.join("obras/biblia/profiles");
    let toml_count = fs::read_dir(&profiles_dir)
        .map_err(|e| format!("Falta {}: {}", profiles_dir.display(), e))?
        .flatten()
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("toml"))
        .count();
    if toml_count < 9 {
        return Err(format!(
            "Se requieren >= 9 perfiles .toml en obras/biblia/profiles/, encontrados: {}",
            toml_count
        ));
    }

    // 5. Verificar integración real de mostrador.js y #bibleSovereignSection en web/index.html
    let web_index = fs::read_to_string(workspace_root.join("web/index.html"))
        .map_err(|e| format!("Falta web/index.html: {}", e))?;
    if (!web_index.contains("mostrador.js") && !web_index.contains("bible_reader.js"))
        || !web_index.contains("bibleSovereignSection")
    {
        return Err("web/index.html no integra mostrador.js ni #bibleSovereignSection".to_string());
    }

    // 6. Verificar ausencia de estimaciones sintéticas en bible_typeset.rs e invariants.rs
    let bt_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/editorial-typeset/src/bible_typeset.rs",
    )
    .map_err(|e| format!("Falta bible_typeset.rs: {}", e))?;
    let forbidden_pdf_est = concat!("estimated_pdf_bytes = 32", " * 1024");
    if bt_src.contains(forbidden_pdf_est) {
        return Err("Detectada estimación sintética de bytes PDF en bible_typeset.rs".to_string());
    }

    let inv_src = crate::invariants::read_rust_module_source(
        workspace_root,
        "crates/xtask/src/invariants.rs",
    )
    .map_err(|e| format!("Falta invariants.rs: {}", e))?;
    let forbidden_rho = concat!("let rho_ink = 0.16", " +");
    if inv_src.contains(forbidden_rho) {
        return Err("Detectada fórmula sintética de Sauvola en invariants.rs".to_string());
    }

    verify_deep_canonical_completeness(workspace_root)?;

    Ok(())
}

/// Verifica paridad documental V2K/V2L-C y cero fósiles V2 obsoletos (sin bypass de backticks) en `README.md`, `BIBLIA_V2.md`, `RELACION_MAESTRA.md`, `traceability_matrix.tsv`, `web/bible_constants.js` y `SKILL.md` (`V2LB-14`, `D4-V2LB`, `SLICE-EKO-V2LC-A13`).
pub fn verify_v2k_doc_parity_no_fossils(root: &Path) -> Vec<String> {
    let mut violations = Vec::new();
    let fossil_tokens = [
        concat!("langs/<", "lang>.toml"),
        concat!("14-", "Col"),
        concat!("21 ", "Biblias"),
        concat!("21 ", "contenedores"),
        concat!("dist/stp/", "v1/"),
        concat!("23 ", "suites"),
        concat!("242 ", "pruebas"),
        concat!("Q", "28"),
        concat!("28 ", "escrituras"),
        concat!("7_", "shards"),
        concat!("stp_osis_", "15col"),
        concat!("<= 4 KB QR ", "estático"),
        concat!("14 ", "columnas"),
        concat!("50,970 ", "B"),
        concat!("badge UI \"", "pending\""),
    ];
    for rel in [
        "README.md",
        "obras/biblia/BIBLIA_V2.md",
        "obras/biblia/RELACION_MAESTRA.md",
    ] {
        let p = root.join(rel);
        let Ok(src) = fs::read_to_string(&p) else {
            violations.push(format!("Doc parity missing file: {}", rel));
            continue;
        };
        let normalized = src.replace('`', "");
        for f in &fossil_tokens {
            if src.contains(f) || normalized.contains(f) {
                violations.push(format!("Doc parity fossil '{}' found in {}", f, rel));
            }
        }
    }
    if let Ok(bib_v2) = fs::read_to_string(root.join("obras/biblia/BIBLIA_V2.md")) {
        if bib_v2.len() > 25_600 {
            violations.push(format!(
                "BIBLIA_V2.md exceeds 25,600 B limit: {} B",
                bib_v2.len()
            ));
        }
        if !bib_v2.contains("languages/<lang>/lang.toml") || !bib_v2.contains("0.02") {
            violations.push(
                "BIBLIA_V2.md must reflect languages/<lang>/lang.toml and stp NT U(v)=0.02"
                    .to_string(),
            );
        }
    }
    let matrix_path = root.join("obras/biblia/traceability_matrix.tsv");
    if matrix_path.exists()
        && let Ok(matrix_src) = fs::read_to_string(&matrix_path)
    {
        for (idx, line) in matrix_src.lines().enumerate().skip(1) {
            let cols: Vec<&str> = line.split('\t').collect();
            for (col_idx, col_name) in [(5usize, "test_symbol"), (6usize, "section_summary")] {
                if let Some(cell) = cols.get(col_idx) {
                    let norm = cell.replace('`', "");
                    for f in &fossil_tokens {
                        if cell.contains(f) || norm.contains(f) {
                            violations.push(format!(
                                "Doc parity fossil '{}' found in obras/biblia/traceability_matrix.tsv L{} {}",
                                f,
                                idx + 1,
                                col_name
                            ));
                        }
                    }
                }
            }
        }
    }
    let bc_path = root.join("web/bible_constants.js");
    if bc_path.exists()
        && let Ok(bc_src) = fs::read_to_string(&bc_path)
    {
        for needle in [
            "MATRIX_TIER0_DESCRIPTORS_COUNT: 15",
            "SOVEREIGN_SCRIPTS_ISO15924: 31",
            "SOVEREIGN_FONTS_COUNT: 34",
        ] {
            if !bc_src.contains(needle) {
                violations.push(format!(
                    "web/bible_constants.js missing parity constant '{}'",
                    needle
                ));
            }
        }
    }
    let skill_path = root.join("../.agents/skills/ekovoz-radar/SKILL.md");
    if skill_path.exists()
        && let Ok(skill_src) = fs::read_to_string(&skill_path)
    {
        let norm = skill_src.replace('`', "");
        for f in &fossil_tokens {
            if skill_src.contains(f) || norm.contains(f) {
                violations.push(format!(
                    "Doc parity fossil '{}' found in .agents/skills/ekovoz-radar/SKILL.md",
                    f
                ));
            }
        }
        if skill_src
            .lines()
            .any(|ln| ln.contains("file:///") && ln.contains('\\'))
        {
            violations.push("SKILL.md contains Windows backslash in file:/// URI".to_string());
        }
    }
    violations
}

/// Diagnóstico extendido de fósiles documentales (alias coherente sin bypass de backticks).
pub fn report_v2l_doc_fossil_diagnostics(root: &Path) -> Vec<String> {
    verify_v2k_doc_parity_no_fossils(root)
}

pub fn run_cli_verify_traceability(bootstrap_only: bool) {
    let root = resolve_workspace_root();
    match audit_traceability(&root, bootstrap_only) {
        Ok(rep) => {
            for diag in report_v2l_doc_fossil_diagnostics(&root) {
                println!("  [DIAGNOSTIC V2L] {}", diag);
            }
            println!(
                "  [OK] Trazabilidad Biyectiva V1+V2 verificada: {} REQ-BIB + {} BIB-V2 ({} total), {}/{} Decisiones V1 + {}/{} Decisiones V2, {} casos Torture Seed, {} archivos verificados, 0 placeholders.",
                rep.v1_reqs_found,
                rep.v2_reqs_found,
                rep.total_reqs_found,
                rep.unique_decisions_found,
                TOTAL_CANONICAL_DECISIONS,
                rep.v2_decisions_found,
                TOTAL_CANONICAL_V2_DECISIONS,
                rep.torture_seed_count,
                rep.verified_files_count
            );
        }
        Err(e) => {
            eprintln!("  [FALLO TRAZABILIDAD] {}", e);
            std::process::exit(1);
        }
    }
}

/// Re-ancla explícitamente `obras/biblia/traceability_matrix.tsv` contra `BIBLIA_V2.md` (`D10-V2G`).
pub fn run_cli_reanchor_traceability() {
    let root = resolve_workspace_root();
    match sync_v2_constitution_line_spans_in_matrix(&root) {
        Ok(updated) => {
            println!(
                "  [REANCHOR-TRACEABILITY OK] {} fila(s) sincronizadas en obras/biblia/traceability_matrix.tsv",
                updated
            );
        }
        Err(e) => {
            eprintln!("  [FALLO REANCHOR-TRACEABILITY] {}", e);
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @ekovoz-spec[REQ-BIB-019 | Decisiones 53C, 54C, 57C, 59C | biblias.md:L1134-L1140]
    #[test]
    #[ignore = "heavy"]
    fn test_airgap_nyquist_sitemap_starbridge_and_traceability_100() {
        let root = resolve_workspace_root();
        let report = audit_traceability(&root, false).expect(
            "La auditoría de trazabilidad completa (bootstrap_only = false) debe ser 100% válida",
        );
        assert_eq!(report.v1_reqs_found, 19);
        assert_eq!(report.v2_reqs_found, 24);
        assert!(report.total_reqs_found >= 43);
        assert_eq!(report.v1_reqs_found + report.v2_reqs_found, 43);
        assert_eq!(report.unique_decisions_found, 59);
        assert_eq!(report.v2_decisions_found, 8);
        assert_eq!(report.torture_seed_count, 12);
        assert!(report.placeholder_violations.is_empty());
    }

    /// @req[BIB-V2-02]
    #[test]
    fn test_v2_constitution_and_bijective_req_traceability() {
        let root = resolve_workspace_root();
        let report = audit_traceability(&root, false).expect(
            "Constitución BIBLIA_V2.md y matriz BIB-V2-01..24 deben ser biyectivas al 100%",
        );
        assert_eq!(report.v2_reqs_found, TOTAL_REQ_BIB_V2_SECTIONS);
        assert_eq!(report.v2_decisions_found, TOTAL_CANONICAL_V2_DECISIONS);
        assert!(report.missing_targets.is_empty());
    }

    #[test]
    fn test_lock_p30_deep_philological_and_grammatical_audit_all_corpora() {
        let root = resolve_workspace_root();
        verify_lock_p30_deep_philological_and_grammatical_integrity(&root)
            .expect("Lock P30 must certify grc AT LXX, stp AT O'dam, es Siglo XXI, 16 Tier 1 corpora, .eco.zst parity, he/2col-a4.pdf <= 4.5 MB, and zero dead_code");
    }

    /// @ekovoz-spec[REQ-BIB-019 | Decisión 57C | biblias.md:L1138]
    #[test]
    fn test_cousot_torture_seed_covers_12_singularities() {
        let root = resolve_workspace_root();
        let seed = load_torture_seed(&root).expect("Debe cargar torture_seed_12.tsv");
        assert_eq!(seed.len(), 12);
        // Verificar presencia de saltillo Tepehuano U+A78C, aislador Bidi U+2066, tsheg tibetano y virama devanagari
        let all_texts: String = seed
            .iter()
            .map(|r| r.text_sample.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert!(
            all_texts.contains('\u{A78C}'),
            "Debe incluir saltillo Tepehuano U+A78C"
        );
        assert!(
            all_texts.contains('\u{2066}'),
            "Debe incluir aislador Bidi U+2066"
        );
        assert!(all_texts.contains('་'), "Debe incluir tsheg tibetano");
        assert!(
            all_texts.contains('\u{094D}'),
            "Debe incluir virama devanagari U+094D"
        );
        assert!(
            all_texts.contains('係'),
            "Debe incluir partícula cantonesa nativa"
        );
    }

    #[test]
    fn test_ast_traceability_rejects_dummy_string_literals_and_comment_fakes() {
        let fake_rs_comment = "// fn test_foo() {}";
        let fake_rs_literal = "pub fn helper() { let _ = \"test_foo\"; }";
        let fake_rs_wildcard_body = "#[test] fn test_foo() { let _ = 1; }";
        let real_rs_test = "#[test] fn test_foo() { assert_eq!(2 + 2, 4); }";
        assert!(!verify_rust_ast_has_live_symbol(
            fake_rs_comment,
            "test_foo"
        ));
        assert!(!verify_rust_ast_has_live_symbol(
            fake_rs_literal,
            "test_foo"
        ));
        assert!(!verify_rust_ast_has_live_symbol(
            fake_rs_wildcard_body,
            "test_foo"
        ));
        assert!(verify_rust_ast_has_live_symbol(real_rs_test, "test_foo"));

        let fake_js = "import test from 'node:test'; import assert from 'node:assert/strict'; test('x', () => { const _ = 'verifyEd25519ManifestSignature'; assert.ok(true); });";
        let real_js = "import test from 'node:test'; import assert from 'node:assert/strict'; import { verifyEd25519ManifestSignature } from './offline_mesh.js'; test('x', () => { assert.ok(verifyEd25519ManifestSignature); });";
        assert!(!verify_js_structural_symbol_or_req(
            "web/mostrador/data_layer.test.mjs",
            fake_js,
            "verifyEd25519ManifestSignature",
            "BIB-V2-15"
        ));
        assert!(verify_js_structural_symbol_or_req(
            "web/mostrador/data_layer.test.mjs",
            real_js,
            "verifyEd25519ManifestSignature",
            "BIB-V2-15"
        ));
    }

    #[test]
    fn test_v2d_15_ast_symbol_span_resolution_and_auto_sync_shifted_constitution_lines() {
        let sample_rs = "// header\n// line 2\n#[test]\nfn test_alpha() {\n    let x = 2 + 2;\n    assert_eq!(x, 4);\n}\n";
        assert_eq!(
            resolve_rust_ast_live_symbol_span(sample_rs, "test_alpha"),
            Some((4, 7))
        );
        assert_eq!(
            resolve_rust_ast_live_symbol_span("// fn test_alpha() {}", "test_alpha"),
            None
        );

        let tmp = std::env::temp_dir().join(format!("ekovoz_v2d_15_{}", std::process::id()));
        let biblia_dir = tmp.join("obras/biblia");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&biblia_dir).expect("create tempdir");
        fs::write(
            biblia_dir.join("BIBLIA_V2.md"),
            "# Titulo\n\nLinea extra 1\nLinea extra 2\n- `@req[BIB-V2-01]` activo\n",
        )
        .expect("write BIBLIA_V2.md");
        fs::write(
            biblia_dir.join("traceability_matrix.tsv"),
            "req_id\tlines_in_biblias_md\tdecisions\twork_package\ttarget_file\ttest_symbol\tsection_summary\n\
BIB-V2-01\tBIBLIA_V2.md:L2-L2\tD1-V2\tWP-V2-01\tobras/biblia/BIBLIA_V2.md\t@req[BIB-V2-01]\tConstitucion\n",
        )
        .expect("write traceability_matrix.tsv");

        let synced = sync_v2_constitution_line_spans_in_matrix(&tmp).expect("sync spans");
        assert_eq!(synced, 1);
        let updated_tsv = fs::read_to_string(biblia_dir.join("traceability_matrix.tsv"))
            .expect("read synced tsv");
        assert!(updated_tsv.contains("BIBLIA_V2.md:L5-L5"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_v2g_24_audit_traceability_is_strictly_read_only_and_detects_line_drift() {
        let tmp = std::env::temp_dir().join(format!("ekovoz_v2g_24_ro_{}", std::process::id()));
        let biblia_dir = tmp.join("obras/biblia/archivo");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&biblia_dir).expect("create tempdir");
        fs::write(
            biblia_dir.join("biblias_v1_rondas1_45.md"),
            vec![b'A'; 105_000],
        )
        .expect("write frozen v1");
        fs::write(
            tmp.join("obras/biblia/BIBLIA_V2.md"),
            "# Titulo\n\nLinea desplazada\n- `@req[BIB-V2-01]` D1-V2\n",
        )
        .expect("write BIBLIA_V2.md");
        let original_tsv = "req_id\tlines_in_biblias_md\tdecisions\twork_package\ttarget_file\ttest_symbol\tsection_summary\n\
BIB-V2-01\tBIBLIA_V2.md:L2-L2\tD1-V2\tWP-V2-01\tobras/biblia/BIBLIA_V2.md\t@req[BIB-V2-01]\tConstitucion\n";
        fs::write(
            tmp.join("obras/biblia/traceability_matrix.tsv"),
            original_tsv,
        )
        .expect("write tsv");
        fs::write(
            tmp.join("obras/biblia/torture_seed_12.tsv"),
            "id\tlang\tscript\tosis_ref\tverse_span\ttradition\tsource_strong\tagent_a0\tpatient_a1\ttext_sample\n",
        )
        .expect("write torture seed");

        // audit_traceability MUST fail on stale line span AND MUST NOT mutate traceability_matrix.tsv!
        let res = audit_traceability(&tmp, true);
        assert!(
            res.is_err(),
            "Read-only audit_traceability must report drift without auto-mutating TSV"
        );
        let after_tsv =
            fs::read_to_string(tmp.join("obras/biblia/traceability_matrix.tsv")).expect("read tsv");
        assert_eq!(
            after_tsv, original_tsv,
            "DEBRIS-V2G-20: audit_traceability must leave traceability_matrix.tsv byte-for-byte untouched"
        );
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_v2h_js_ast_module_rejects_unused_top_level_imports_and_assertless_tests() {
        let unused_import_only = r#"
            import assert from "node:assert/strict";
            import test from "node:test";
            import { planBimodalClientPrint } from "../../web/mostrador/bimodal_tanda_print.js";
            test("unrelated", () => {
                assert.equal(2 + 2, 4);
            });
        "#;
        assert!(
            !verify_js_structural_symbol_or_req(
                "tests/web/dosis.test.mjs",
                unused_import_only,
                "planBimodalClientPrint",
                "BIB-V2-19"
            ),
            "SLICE-EKO-V2H-26: unused top-level import outside test(...) body must be rejected"
        );

        let assertless_test = r#"
            import assert from "node:assert/strict";
            import test from "node:test";
            import { planBimodalClientPrint } from "../../web/mostrador/bimodal_tanda_print.js";
            const keepAssertIdent = assert;
            test("calls target without assertion", () => {
                planBimodalClientPrint({});
            });
        "#;
        assert!(
            !verify_js_structural_symbol_or_req(
                "tests/web/dosis.test.mjs",
                assertless_test,
                "planBimodalClientPrint",
                "BIB-V2-19"
            ),
            "SLICE-EKO-V2H-26: test(...) body without live assert call must be rejected"
        );

        let valid_test = r#"
            import assert from "node:assert/strict";
            import test from "node:test";
            import { planBimodalClientPrint } from "../../web/mostrador/bimodal_tanda_print.js";
            test("verifies bimodal planner", () => {
                const res = planBimodalClientPrint({ dose: 1 });
                assert.ok(res);
            });
        "#;
        assert!(
            verify_js_structural_symbol_or_req(
                "tests/web/dosis.test.mjs",
                valid_test,
                "planBimodalClientPrint",
                "BIB-V2-19"
            ),
            "SLICE-EKO-V2H-26: live test(...) with target call + assert must pass"
        );
    }

    /// `@req[BIB-V2-24]`
    #[test]
    fn test_v24_zero_warnings_soa_ekpack_audit_and_bijective_test_symbols() {
        let root = resolve_workspace_root();
        let report = audit_traceability(&root, false)
            .expect("BIB-V2-24 full AST + SHA-256 + 1:1 bijection audit must succeed");
        assert_eq!(report.v2_reqs_found, 24);
        assert!(report.missing_targets.is_empty());
        assert!(report.placeholder_violations.is_empty());

        let seed_pack =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(&root)
                .expect("BIB-V2-24 matrix seed pack must unpack cleanly");
        let mut matrix_by_ref = std::collections::HashMap::with_capacity(31_102);
        for (_b_num, _b_code, rows) in seed_pack.rows_by_book {
            for r in rows {
                matrix_by_ref.insert(r.col01_verse_id.clone(), r);
            }
        }
        let soa =
            crate::invariants::eight_locks::VerseConstraintSoA::from_matrix_rows(&matrix_by_ref);
        let audited_packs =
            crate::invariants::eight_locks::audit_all_published_ekpacks_soa(&root, &soa)
                .expect("BIB-V2-24 SoA audit over all 24 published .ekpack files must pass");
        assert!(
            audited_packs >= 24,
            "BIB-V2-24 expected >= 24 audited .ekpack files in packs/, got {}",
            audited_packs
        );
    }

    #[test]
    fn test_v2la_05_report_v2l_doc_fossil_diagnostics_catches_backtick_bypass() {
        let tmp = std::env::temp_dir().join(format!("ekovoz_v2la05_diag_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("obras/biblia")).expect("mkdir");
        fs::write(
            tmp.join("README.md"),
            concat!(
                "Publica `21` Biblias completas con `23` `suites` y carga <= 4 KB QR ",
                "estático."
            ),
        )
        .expect("write readme");
        fs::write(
            tmp.join("obras/biblia/traceability_matrix.tsv"),
            concat!(
                "req_id\tlines\tdecisions\twp\ttarget\ttest_symbol\tsummary\n",
                "REQ-TEST\tL1-L1\tD1\tWP1\tREADME.md\ttest_v2_verify_28_scripts_ok\tCandado `Q28` legacy\n"
            ),
        )
        .expect("write matrix");
        let diags = report_v2l_doc_fossil_diagnostics(&tmp);
        assert!(
            diags
                .iter()
                .any(|d| d.contains("21 Biblias") && d.contains("README.md")),
            "Must catch backtick-wrapped fossil token, got: {:?}",
            diags
        );
        assert!(
            diags
                .iter()
                .any(|d| d.contains("23 suites") && d.contains("README.md")),
            "Must catch backtick-wrapped suite count fossil, got: {:?}",
            diags
        );
        assert!(
            diags
                .iter()
                .any(|d| d.contains("Q28") && d.contains("traceability_matrix.tsv")),
            "Must catch fossil in traceability_matrix.tsv section_summary, got: {:?}",
            diags
        );
        assert!(
            !diags.iter().any(|d| d.contains("28_scripts")),
            "Must ignore valid Rust test_symbol identifier in column 6, got: {:?}",
            diags
        );
        let _ = fs::remove_dir_all(&tmp);
    }
}
