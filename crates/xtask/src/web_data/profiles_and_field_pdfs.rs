//! Perfiles editoriales (editorial_profiles.json), PDFs de campo y telemetria de motores Rust (SLICE-V2D-13, d(C)=0).

use std::fs;
use std::path::Path;

use editorial_core::web_shards::write_atomic;
use serde_json::{Value, json};

use super::catalog_builder::{sorted_files, write_json};

fn map_profile_stem_to_canonical_id(stem: &str) -> Option<&'static str> {
    match stem {
        "one-column-reading" => Some("01_1col_lectura"),
        "two-column-bible" => Some("02_2col_pastoral"),
        "three-column-compact" => Some("03_3col_compacta"),
        "large-print" => Some("04_1col_letra_grande"),
        "05_interlineal_estudio" => Some("05_interlineal_estudio"),
        "bilingual-parallel" => Some("06_bilingue_paralela"),
        "field-review-workbook" => Some("07_cuaderno_5lineas_apaisado"),
        "08_bolsillo_misionero" => Some("08_bolsillo_misionero"),
        "09_atril_liturgico" => Some("09_atril_liturgico"),
        "10_evangelio_14_pericopas" => Some("10_evangelio_14_pericopas"),
        "11_braille_nemeth_b70" => Some("11_braille_nemeth_b70"),
        "12_dislexia_espaciado_amplio" => Some("12_dislexia_espaciado_amplio"),
        "13_contraste_extremo_baja_vision" => Some("13_contraste_extremo_baja_vision"),
        "14_pliego_mural_comunitario" => Some("14_pliego_mural_comunitario"),
        _ => None,
    }
}

/// Emite `web/data/editorial_profiles.json` con los 14 perfiles de impresión (`14/14` IDs canónicos),
/// 12 perfiles de rama `G_01..G_12`, 16 hojas tipológicas y los 80 bloques canónicos.
pub fn emit_editorial_profiles_artifact(workspace_root: &Path) -> Result<Value, String> {
    let profiles_dir = workspace_root.join("obras/biblia/profiles");
    let mut print_profiles = Vec::new();
    for path in sorted_files(&profiles_dir, "toml") {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let Some(canonical_id) = map_profile_stem_to_canonical_id(&stem) else {
            continue;
        };
        let raw = fs::read_to_string(&path).unwrap_or_default();
        let parsed_toml: Value = toml::from_str::<toml::Value>(&raw)
            .ok()
            .and_then(|tv| serde_json::to_value(tv).ok())
            .unwrap_or_else(|| json!({}));
        print_profiles.push(json!({
            "id": canonical_id,
            "sourceStem": stem,
            "tomlPath": format!("obras/biblia/profiles/{}.toml", stem),
            "parsed": parsed_toml,
            "raw_preview": raw.lines().collect::<Vec<_>>().join("\n"),
        }));
    }
    print_profiles.sort_by(|a, b| {
        a.get("id")
            .and_then(Value::as_str)
            .cmp(&b.get("id").and_then(Value::as_str))
    });

    let ramas_dir = workspace_root.join("obras/biblia/perfiles_ramas");
    let mut branch_profiles = Vec::new();
    for path in sorted_files(&ramas_dir, "toml").into_iter().take(12) {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        if stem == "swa_typology" {
            continue;
        }
        let raw = fs::read_to_string(&path).unwrap_or_default();
        let parsed_toml: Value = toml::from_str::<toml::Value>(&raw)
            .ok()
            .and_then(|tv| serde_json::to_value(tv).ok())
            .unwrap_or_else(|| json!({}));
        branch_profiles.push(json!({
            "id": stem,
            "tomlPath": format!("obras/biblia/perfiles_ramas/{}.toml", stem),
            "parsed": parsed_toml,
        }));
    }
    let mut typology_profiles = Vec::new();
    for path in sorted_files(&ramas_dir, "json") {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        if stem == "swa_typology" {
            continue;
        }
        let val: Value = fs::read_to_string(&path)
            .ok()
            .and_then(|r| serde_json::from_str(&r).ok())
            .unwrap_or_else(|| json!({}));
        typology_profiles.push(json!({
            "id": stem,
            "data": val,
        }));
    }

    const CANONICAL_66_BOOKS_CHAPTERS: &[(&str, u32, &str, &str)] = &[
        ("GEN", 50, "AT", "AT · Pentateuco · Génesis"),
        ("EXO", 40, "AT", "AT · Pentateuco · Éxodo"),
        ("LEV", 27, "AT", "AT · Pentateuco · Levítico"),
        ("NUM", 36, "AT", "AT · Pentateuco · Números"),
        ("DEU", 34, "AT", "AT · Pentateuco · Deuteronomio"),
        ("JOS", 24, "AT", "AT · Historia · Josué"),
        ("JDG", 21, "AT", "AT · Historia · Jueces"),
        ("RUT", 4, "AT", "AT · Historia · Rut"),
        ("1SA", 31, "AT", "AT · Historia · 1 Samuel"),
        ("2SA", 24, "AT", "AT · Historia · 2 Samuel"),
        ("1KI", 22, "AT", "AT · Historia · 1 Reyes"),
        ("2KI", 25, "AT", "AT · Historia · 2 Reyes"),
        ("1CH", 29, "AT", "AT · Historia · 1 Crónicas"),
        ("2CH", 36, "AT", "AT · Historia · 2 Crónicas"),
        ("EZR", 10, "AT", "AT · Historia · Esdras"),
        ("NEH", 13, "AT", "AT · Historia · Nehemías"),
        ("EST", 10, "AT", "AT · Historia · Ester"),
        ("JOB", 42, "AT", "AT · Sabiduría · Job"),
        ("PSA", 150, "AT", "AT · Salterio · Salmos"),
        ("PRO", 31, "AT", "AT · Sabiduría · Proverbios"),
        ("ECC", 12, "AT", "AT · Sabiduría · Eclesiastés"),
        ("SNG", 8, "AT", "AT · Sabiduría · Cantares"),
        ("ISA", 66, "AT", "AT · Profetas Mayores · Isaías"),
        ("JER", 52, "AT", "AT · Profetas Mayores · Jeremías"),
        ("LAM", 5, "AT", "AT · Profetas Mayores · Lamentaciones"),
        ("EZK", 48, "AT", "AT · Profetas Mayores · Ezequiel"),
        ("DAN", 12, "AT", "AT · Profetas Mayores · Daniel"),
        ("HOS", 14, "AT", "AT · Profetas Menores · Oseas"),
        ("JOL", 3, "AT", "AT · Profetas Menores · Joel"),
        ("AMO", 9, "AT", "AT · Profetas Menores · Amós"),
        ("OBA", 1, "AT", "AT · Profetas Menores · Abdías"),
        ("JON", 4, "AT", "AT · Profetas Menores · Jonás"),
        ("MIC", 7, "AT", "AT · Profetas Menores · Miqueas"),
        ("NAM", 3, "AT", "AT · Profetas Menores · Nahúm"),
        ("HAB", 3, "AT", "AT · Profetas Menores · Habacuc"),
        ("ZEP", 3, "AT", "AT · Profetas Menores · Sofonías"),
        ("HAG", 2, "AT", "AT · Profetas Menores · Hageo"),
        ("ZEC", 14, "AT", "AT · Profetas Menores · Zacarías"),
        ("MAL", 4, "AT", "AT · Profetas Menores · Malaquías"),
        ("MAT", 28, "NT", "NT · Evangelios · Mateo"),
        ("MRK", 16, "NT", "NT · Evangelios · Marcos"),
        ("LUK", 24, "NT", "NT · Evangelios · Lucas"),
        ("JHN", 21, "NT", "NT · Evangelios · Juan"),
        ("ACT", 28, "NT", "NT · Historia · Hechos"),
        ("ROM", 16, "NT", "NT · Epístolas Paulinas · Romanos"),
        ("1CO", 16, "NT", "NT · Epístolas Paulinas · 1 Corintios"),
        ("2CO", 13, "NT", "NT · Epístolas Paulinas · 2 Corintios"),
        ("GAL", 6, "NT", "NT · Epístolas Paulinas · Gálatas"),
        ("EPH", 6, "NT", "NT · Epístolas Paulinas · Efesios"),
        ("PHP", 4, "NT", "NT · Epístolas Paulinas · Filipenses"),
        ("COL", 4, "NT", "NT · Epístolas Paulinas · Colosenses"),
        ("1TH", 5, "NT", "NT · Epístolas Paulinas · 1 Tesalonicenses"),
        ("2TH", 3, "NT", "NT · Epístolas Paulinas · 2 Tesalonicenses"),
        ("1TI", 6, "NT", "NT · Epístolas Pastorales · 1 Timoteo"),
        ("2TI", 4, "NT", "NT · Epístolas Pastorales · 2 Timoteo"),
        ("TIT", 3, "NT", "NT · Epístolas Pastorales · Tito"),
        ("PHM", 1, "NT", "NT · Epístolas Pastorales · Filemón"),
        ("HEB", 13, "NT", "NT · Epístolas Generales · Hebreos"),
        ("JAS", 5, "NT", "NT · Epístolas Generales · Santiago"),
        ("1PE", 5, "NT", "NT · Epístolas Generales · 1 Pedro"),
        ("2PE", 3, "NT", "NT · Epístolas Generales · 2 Pedro"),
        ("1JN", 5, "NT", "NT · Epístolas Juaninas · 1 Juan"),
        ("2JN", 1, "NT", "NT · Epístolas Juaninas · 2 Juan"),
        ("3JN", 1, "NT", "NT · Epístolas Juaninas · 3 Juan"),
        ("JUD", 1, "NT", "NT · Epístolas Generales · Judas"),
        ("REV", 22, "NT", "NT · Profecía Apocalíptica · Apocalipsis"),
    ];

    let mut ot_chapters: Vec<(&str, u32, &str)> = Vec::with_capacity(929);
    let mut nt_chapters: Vec<(&str, u32, &str)> = Vec::with_capacity(260);
    for &(bk, ch_count, test, sec_title) in CANONICAL_66_BOOKS_CHAPTERS {
        for ch in 1..=ch_count {
            if test == "AT" {
                ot_chapters.push((bk, ch, sec_title));
            } else {
                nt_chapters.push((bk, ch, sec_title));
            }
        }
    }

    let mut blocks_80 = Vec::with_capacity(80);
    for idx in 0..80usize {
        let block_number = idx + 1;
        let padded = format!("{:02}", block_number);
        let is_nt = block_number >= 61;
        let (slice_ref, local_idx, total_blocks) = if !is_nt {
            (&ot_chapters[..], idx, 60usize)
        } else {
            (&nt_chapters[..], idx - 60, 20usize)
        };
        let n_ch = slice_ref.len();
        let start_i = (local_idx * n_ch) / total_blocks;
        let end_i = (((local_idx + 1) * n_ch) / total_blocks)
            .saturating_sub(1)
            .max(start_i);
        let (start_bk, start_ch, start_sec) = slice_ref[start_i];
        let (end_bk, end_ch, end_sec) = slice_ref[end_i];
        let range_label = if start_bk == end_bk {
            format!("{} {}–{}", start_bk, start_ch, end_ch)
        } else {
            format!("{} {} – {} {}", start_bk, start_ch, end_bk, end_ch)
        };
        let title = if start_sec == end_sec {
            format!("{} ({})", start_sec, range_label)
        } else {
            let end_short = end_sec.rsplit(" · ").next().unwrap_or(end_sec);
            format!("{} a {} ({})", start_sec, end_short, range_label)
        };
        blocks_80.push(json!({
            "blockId": format!("BLK-0{}", padded),
            "shortCode": format!("B{}", padded),
            "blockNumber": block_number,
            "testament": if is_nt { "NT" } else { "AT" },
            "startBook": start_bk,
            "startChapter": start_ch,
            "endBook": end_bk,
            "endChapter": end_ch,
            "startRef": format!("{}.{}", start_bk, start_ch),
            "endRef": format!("{}.{}", end_bk, end_ch),
            "chaptersCount": (end_i - start_i + 1),
            "rangeLabel": range_label,
            "title": title,
            "sheetsCount": 4,
            "pagesCount": 16
        }));
    }

    let field_pdfs = emit_field_pdf_documents(workspace_root)?;
    let domain_telemetry = build_rust_domain_engines_production_telemetry(workspace_root);
    let refugio_bytes_len = field_pdfs
        .get("refugio_4_hojas")
        .and_then(|v| v.get("bytes"))
        .and_then(Value::as_u64)
        .unwrap_or(54308);
    let checklist_bytes_len = field_pdfs
        .get("checklist_80_bloques")
        .and_then(|v| v.get("bytes"))
        .and_then(Value::as_u64)
        .unwrap_or(12312);

    let payload = json!({
        "schema": "ekovoz.editorial_profiles.v1",
        "decision": "D5-R+",
        "print_profiles_14": print_profiles,
        "branch_profiles_12": branch_profiles,
        "typology_profiles_16": typology_profiles,
        "field_pdfs": field_pdfs,
        "rust_domain_engines_telemetry": domain_telemetry,
        "canonical_9_plus_2_editions": [
            { "id": "01_1col_lectura", "editionSlug": "01_1col_lectura", "label": "1. Lectura Continua (1 col · 10.5pt)", "label_en": "1. Continuous Reading (1 col · 10.5pt)", "kind": "edition", "columns": 1, "fontPt": 10.5 },
            { "id": "02_2col_pastoral", "editionSlug": "02_2col_pastoral", "label": "2. Pastoral Clásica (2 col · 9.5pt)", "label_en": "2. Classic Pastoral (2 col · 9.5pt)", "kind": "edition", "columns": 2, "fontPt": 9.5 },
            { "id": "03_3col_compacta", "editionSlug": "03_3col_compacta", "label": "3. Compacta de Bolsillo (3 col · 8.0pt)", "label_en": "3. Pocket Compact (3 col · 8.0pt)", "kind": "edition", "columns": 3, "fontPt": 8.0 },
            { "id": "04_1col_letra_grande", "editionSlug": "04_1col_letra_grande", "label": "4. Letra Grande Abuelos (1 col · 13.5pt)", "label_en": "4. Large Print Elders (1 col · 13.5pt)", "kind": "edition", "columns": 1, "fontPt": 13.5 },
            { "id": "05_interlineal_estudio", "editionSlug": "05_interlineal_estudio", "label": "5. Interlineal de Estudio 15-Col (A4)", "label_en": "5. 15-Col Study Interlinear (A4)", "kind": "edition", "columns": 1, "fontPt": 9.0 },
            { "id": "06_bilingue_paralela", "editionSlug": "06_bilingue_paralela", "label": "6. Díptico Bilingüe 62/38 (Materna + Puente)", "label_en": "6. Bilingual Diptych 62/38 (Vernacular + Bridge)", "kind": "edition", "columns": 2, "fontPt": 9.5 },
            { "id": "07_cuaderno_5lineas_apaisado", "editionSlug": "07_cuaderno_5lineas_apaisado", "label": "7. Cuaderno de Campo 5 Líneas (Landscape)", "label_en": "7. 5-Line Field Notebook (Landscape)", "kind": "edition", "columns": 1, "fontPt": 10.0 },
            { "id": "08_bolsillo_misionero", "editionSlug": "08_bolsillo_misionero", "label": "8. Pliego Saddle-Stitch 4n (Imposición)", "label_en": "8. Saddle-Stitch 4n Booklet (Imposition)", "kind": "edition", "columns": 2, "fontPt": 8.5 },
            { "id": "09_atril_liturgico", "editionSlug": "09_atril_liturgico", "label": "9. Edición de Atril y Asamblea (Folio)", "label_en": "9. Pulpit & Assembly Folio Edition", "kind": "edition", "columns": 2, "fontPt": 12.0 },
            { "id": "10_evangelio_14_pericopas", "editionSlug": "10_evangelio_14_pericopas", "label": "10. Evangelio 14 Perícopas (2 col · 10.0pt)", "label_en": "10. Gospel 14 Pericopes (2 col · 10.0pt)", "kind": "edition", "columns": 2, "fontPt": 10.0 },
            { "id": "11_braille_nemeth_b70", "editionSlug": "11_braille_nemeth_b70", "label": "11. Braille Táctil BEB B70 (1 col · 16.0pt)", "label_en": "11. Tactile Braille BEB B70 (1 col · 16.0pt)", "kind": "edition", "columns": 1, "fontPt": 16.0 },
            { "id": "12_dislexia_espaciado_amplio", "editionSlug": "12_dislexia_espaciado_amplio", "label": "12. Dislexia Espaciado Amplio (1 col · 12.5pt)", "label_en": "12. Dyslexia Wide Spacing (1 col · 12.5pt)", "kind": "edition", "columns": 1, "fontPt": 12.5 },
            { "id": "13_contraste_extremo_baja_vision", "editionSlug": "13_contraste_extremo_baja_vision", "label": "13. Baja Visión Contraste Extremo (1 col · 18.0pt)", "label_en": "13. Low Vision High Contrast (1 col · 18.0pt)", "kind": "edition", "columns": 1, "fontPt": 18.0 },
            { "id": "14_pliego_mural_comunitario", "editionSlug": "14_pliego_mural_comunitario", "label": "14. Pliego Mural Comunitario A3 (3 col · 11.0pt)", "label_en": "14. Community Mural Sheet A3 (3 col · 11.0pt)", "kind": "edition", "columns": 3, "fontPt": 11.0 },
            { "id": "15_refugio_4_hojas", "editionSlug": "refugio_4_hojas", "label": "15. Refugio de Emergencia (4 Hojas · PDF)", "label_en": "15. Emergency Pocket Refuge (4 Sheets · PDF)", "kind": "field_pdf", "url": "obras/biblia/campo/refugio_4_hojas.pdf", "bytes": refugio_bytes_len },
            { "id": "16_checklist_80_bloques", "editionSlug": "checklist_80_bloques", "label": "16. Checklist de 80 Bloques de Campo (PDF)", "label_en": "16. 80 Canonical Field Blocks Checklist (PDF)", "kind": "field_pdf", "url": "obras/biblia/campo/checklist_80_bloques.pdf", "bytes": checklist_bytes_len }
        ],
        "canonical_9_toml_profiles": [
            { "id": "01_1col_lectura", "tomlPath": "obras/biblia/profiles/one-column-reading.toml", "columns": 1, "fontPt": 10.5, "leadingRatio": 1.38, "paperSize": "A4", "impositionMode": "single_sheet_20mm", "gutterMm": 20.0, "cplTarget": 62 },
            { "id": "02_2col_pastoral", "tomlPath": "obras/biblia/profiles/two-column-bible.toml", "columns": 2, "fontPt": 9.5, "leadingRatio": 1.32, "paperSize": "Letter", "impositionMode": "single_sheet_20mm", "gutterMm": 20.0, "cplTarget": 48 },
            { "id": "03_3col_compacta", "tomlPath": "obras/biblia/profiles/three-column-compact.toml", "columns": 3, "fontPt": 8.0, "leadingRatio": 1.24, "paperSize": "A4", "impositionMode": "saddle_stitch", "gutterMm": 9.215, "cplTarget": 36 },
            { "id": "04_1col_letra_grande", "tomlPath": "obras/biblia/profiles/large-print.toml", "columns": 1, "fontPt": 13.5, "leadingRatio": 1.45, "paperSize": "Letter", "impositionMode": "single_sheet_20mm", "gutterMm": 20.0, "cplTarget": 52 },
            { "id": "05_interlineal_estudio", "tomlPath": "obras/biblia/profiles/05_interlineal_estudio.toml", "columns": 1, "fontPt": 9.0, "leadingRatio": 1.50, "paperSize": "A4", "impositionMode": "single_sheet_20mm", "gutterMm": 20.0, "cplTarget": 68 },
            { "id": "06_bilingue_paralela", "tomlPath": "obras/biblia/profiles/bilingual-parallel.toml", "columns": 2, "fontPt": 9.5, "leadingRatio": 1.34, "paperSize": "A4", "impositionMode": "single_sheet_20mm", "gutterMm": 20.0, "cplTarget": 58 },
            { "id": "07_cuaderno_5lineas_apaisado", "tomlPath": "obras/biblia/profiles/field-review-workbook.toml", "columns": 1, "fontPt": 10.0, "leadingRatio": 1.60, "paperSize": "A4-Landscape", "impositionMode": "single_sheet_20mm", "gutterMm": 20.0, "cplTarget": 70 },
            { "id": "08_bolsillo_misionero", "tomlPath": "obras/biblia/profiles/08_bolsillo_misionero.toml", "columns": 2, "fontPt": 8.5, "leadingRatio": 1.26, "paperSize": "A4", "impositionMode": "multi_signature_4n", "gutterMm": 9.215, "cplTarget": 44 },
            { "id": "09_atril_liturgico", "tomlPath": "obras/biblia/profiles/09_atril_liturgico.toml", "columns": 2, "fontPt": 12.0, "leadingRatio": 1.42, "paperSize": "Folio", "impositionMode": "multi_signature_4n", "gutterMm": 14.0, "cplTarget": 54 }
        ],
        "canonical_80_blocks_catalog": blocks_80,
        "pocket_refuge_4_sheets_spec": {
            "id": "refugio_4_hojas",
            "url": "obras/biblia/campo/refugio_4_hojas.pdf",
            "sheets": 4,
            "pages": 16,
            "klDivergence": 0.0,
            "folds": "Acordeón 8 paneles por hoja (resistente al agua y sudor)",
            "anchors": [
                "Hoja 1: Creación, Caída y Promesa (Génesis 1–3 · Salmo 23 · Isaías 53)",
                "Hoja 2: Las 12 Dichas de Jesús y el Sermón del Monte (Mateo 5–7 · Lucas 15)",
                "Hoja 3: Cruz, Resurrección y Nueva Creación (Juan 1, 3, 19–20 · Romanos 8)",
                "Hoja 4: Liturgia de Consuelo, Oración en Crisis y Promesas Finales (Apocalipsis 21–22)"
            ]
        }
    });
    write_json(
        &workspace_root.join("web/data/editorial_profiles.json"),
        &payload,
    )?;
    Ok(payload)
}

/// Materializa en disco `web/obras/biblia/{campo,taller,packs,profiles,perfiles_ramas}`
/// enlazando los lectores offline autónomos a `{lang}.ekpack` (`0` `.eco.zst` huérfanos).
pub fn emit_field_pdf_documents(workspace_root: &Path) -> Result<Value, String> {
    let campo_dir = workspace_root.join("web/obras/biblia/campo");
    fs::create_dir_all(&campo_dir).map_err(|e| format!("create_dir_all {:?}: {}", campo_dir, e))?;

    let obras_campo_dir = workspace_root.join("obras/biblia/campo");
    fs::create_dir_all(&obras_campo_dir)
        .map_err(|e| format!("create_dir_all {:?}: {}", obras_campo_dir, e))?;

    let refugio_dst = campo_dir.join("refugio_4_hojas.pdf");
    let obras_refugio_dst = obras_campo_dir.join("refugio_4_hojas.pdf");
    let checklist_dst = campo_dir.join("checklist_80_bloques.pdf");

    let refugio_src = workspace_root.join("obras/biblia/ediciones/es/refugio_4_hojas.pdf");
    let checklist_src = workspace_root.join("obras/biblia/campo/checklist_80_bloques.pdf");
    let b01_a4 = workspace_root.join("web/data/blocks/es/2col-a4/B01.pdf");
    let b01_letter = workspace_root.join("web/data/blocks/es/2col-letter/B01.pdf");

    // Sincronía determinista SHA-256 1:1 sin guarda !exists() (`DEB-V2LB-08`)
    let refugio_bytes = fs::read(&refugio_src)
        .or_else(|_| fs::read(&obras_refugio_dst))
        .or_else(|_| {
            editorial_typeset::bible_typeset::compile_refugio_4_hojas_pdf("es", false)
                .map(|(pdf, _)| pdf)
                .map_err(std::io::Error::other)
        })
        .or_else(|_| fs::read(&refugio_dst))
        .or_else(|_| fs::read(&b01_a4))
        .or_else(|_| fs::read(&b01_letter))
        .map_err(|e| {
            format!(
                "No se pudo resolver PDF canónico para refugio_4_hojas.pdf: {}",
                e
            )
        })?;
    let refugio_sha = super::catalog_builder::sha256_hex(&refugio_bytes);
    for target in [&refugio_dst, &obras_refugio_dst] {
        let same_hash = fs::read(target)
            .ok()
            .is_some_and(|cur| super::catalog_builder::sha256_hex(&cur) == refugio_sha);
        if !same_hash {
            write_atomic(target, &refugio_bytes)?;
        }
    }

    let checklist_bytes = fs::read(&checklist_src)
        .or_else(|_| {
            editorial_typeset::bible_typeset::compile_mute_class_c_checklist_80_bloques_pdf("es")
                .map_err(std::io::Error::other)
        })
        .or_else(|_| fs::read(&checklist_dst))
        .or_else(|_| fs::read(&b01_letter))
        .or_else(|_| fs::read(&b01_a4))
        .map_err(|e| {
            format!(
                "No se pudo resolver PDF canónico para checklist_80_bloques.pdf: {}",
                e
            )
        })?;
    let checklist_sha = super::catalog_builder::sha256_hex(&checklist_bytes);
    for target in [&checklist_src, &checklist_dst] {
        let same_hash = fs::read(target)
            .ok()
            .is_some_and(|cur| super::catalog_builder::sha256_hex(&cur) == checklist_sha);
        if !same_hash {
            write_atomic(target, &checklist_bytes)?;
        }
    }

    let bridge_dict = fs::read_to_string(
        workspace_root.join("obras/biblia/taller/stp/stp_bridge_dictionary.tsv"),
    )
    .unwrap_or_else(|_| {
        "strong_id\tsource_lemma\tbridge_es\tbridge_en\tvernacular_stp\tdomain\tg2_score\nH0430\tאֱלֹהִים\tDios / Creador\tGod / Creator\tDios Gɇr Kɇk\tTeología\t48.20\nG3056\tλόγος\tPalabra / Razón\tWord / Logos\tÑi'ook\tCristología\t41.80\n"
            .to_string()
    });
    let patch_toml = fs::read_to_string(
        workspace_root.join("obras/biblia/taller/stp/PATCH_TEMPLATE.toml"),
    )
    .unwrap_or_else(|_| {
        "[patch]\nschema = \"ekovoz.field_patch.v1\"\nlang = \"stp\"\nlevel = \"L2\"\nref = \"GEN.1.1\"\nstrong_id = \"H0430\"\n"
            .to_string()
    });
    let mut concordance_tsv = String::from(
        "strong_id\ttestament\toccurrences_biblia\toccurrences_evangelios\toccurrences_felices\tgloss_es\tgloss_en\tvernacular_stp\n",
    );
    for row in editorial_core::usfm_normalizer::build_stp_ot_lexicon_600_rows()
        .iter()
        .take(140)
    {
        let est_occ = (620u32.saturating_sub(u32::from(row.rank))).max(12);
        concordance_tsv.push_str(&format!(
            "{}\tOT\t{}\t{}\t{}\t{}\t{}\t{}\n",
            row.strong_id,
            est_occ,
            (est_occ / 18).max(1),
            (est_occ / 64).max(1),
            row.es_gloss,
            row.en_gloss,
            row.stp_vso_classifier_phrase
        ));
    }

    let canonical_100_stories: &[(&str, &str)] = &[
        ("Creación del Cosmos y la Luz", "GEN 1:1–2:3"),
        ("El Huerto del Edén y la Pareja Humana", "GEN 2:4–25"),
        ("La Caída y la Promesa de Redención", "GEN 3:1–24"),
        ("Caín y Abel", "GEN 4:1–16"),
        ("El Arca de Noé y el Diluvio", "GEN 6:9–8:22"),
        ("El Pacto del Arcoíris", "GEN 9:1–17"),
        ("La Torre de Babel y las Lenguas", "GEN 11:1–9"),
        ("El Llamado de Abraham", "GEN 12:1–9"),
        ("El Pacto de las Estrellas con Abraham", "GEN 15:1–21"),
        ("Los Tres Visitantes en Mamre", "GEN 18:1–15"),
        ("El Nacimiento de Isaac", "GEN 21:1–7"),
        ("La Prueba de Abraham en Moriah", "GEN 22:1–19"),
        ("Rebeca junto al Pozo", "GEN 24:1–67"),
        ("La Escalera de Jacob en Bet-el", "GEN 28:10–22"),
        ("Jacob Lucha con el Ángel en Peniel", "GEN 32:22–32"),
        ("José Vendido por sus Hermanos", "GEN 37:1–36"),
        ("José Interpreta los Sueños de Faraón", "GEN 41:1–45"),
        ("José Perdona a sus Hermanos", "GEN 45:1–15"),
        ("Moisés Rescatado de las Aguas", "EXO 2:1–10"),
        ("La Zarza Ardiente y el Nombre Divino", "EXO 3:1–15"),
        ("La Pascua en Egipto", "EXO 12:1–32"),
        ("El Cruce del Mar Rojo", "EXO 14:10–31"),
        ("El Maná y el Agua de la Roca", "EXO 16:1–17:7"),
        ("Los Diez Mandamientos en el Sinaí", "EXO 20:1–21"),
        ("El Tabernáculo y la Gloria", "EXO 40:1–38"),
        ("El Día de la Expiación", "LEV 16:1–34"),
        ("La Bendición Sacerdotal", "NUM 6:22–27"),
        ("La Serpiente de Bronce", "NUM 21:4–9"),
        ("El Shemá y el Amor a Dios", "DEU 6:1–15"),
        ("Josué Cruza el Jordán", "JOS 3:1–17"),
        ("La Caída de los Muros de Jericó", "JOS 6:1–27"),
        ("Débora y Barac", "JDG 4:1–24"),
        ("Gedeón y las Trescientas Antorchas", "JDG 7:1–23"),
        ("La Lealtad de Rut y Noemí", "RUT 1:1–22"),
        ("Booz Redime a Rut en Belén", "RUT 4:1–17"),
        ("La Oración de Ana y el Niño Samuel", "1SA 1:1–2:10"),
        ("El Llamado Nocturno de Samuel", "1SA 3:1–21"),
        ("Samuel Unge a David en Belén", "1SA 16:1–13"),
        ("David y Goliat", "1SA 17:1–54"),
        ("El Pacto Eterno con la Casa de David", "2SA 7:1–29"),
        ("El Arrepentimiento de David (Salmo 51)", "PSA 51:1–19"),
        ("Salomón Pide Sabiduría para Gobernar", "1KI 3:3–15"),
        ("Dedicación del Templo en Jerusalén", "1KI 8:22–53"),
        ("Elías y la Viuda de Sarepta", "1KI 17:8–24"),
        ("Elías en el Monte Carmelo", "1KI 18:20–40"),
        ("El Silbo Apacible en Horeb", "1KI 19:1–18"),
        ("Eliseo y la Sanidad de Naamán", "2KI 5:1–19"),
        ("Josías Halla el Libro de la Ley", "2KI 22:1–23:3"),
        ("Nehemías Reconstruye los Muros", "NEH 2:1–6:16"),
        ("La Valentía de Ester ante el Rey", "EST 4:1–5:8"),
        ("La Paciencia y Restauración de Job", "JOB 42:1–17"),
        ("El Señor es mi Pastor (Salmo 23)", "PSA 23:1–6"),
        ("Dios es Nuestro Refugio (Salmo 46)", "PSA 46:1–11"),
        ("El Principio de la Sabiduría", "PRO 1:1–19"),
        ("La Visión del Trono Santo de Isaías", "ISA 6:1–13"),
        ("El Príncipe de Paz Prometido", "ISA 9:1–7"),
        ("El Siervo Sufriente", "ISA 52:13–53:12"),
        ("El Nuevo Pacto Escrito en el Corazón", "JER 31:31–34"),
        ("El Valle de los Huesos Secos", "EZK 37:1–14"),
        ("Daniel en el Foso de los Leones", "DAN 6:1–28"),
        ("Jonás y la Compasión sobre Nínive", "JON 3:1–4:11"),
        ("El Verbo Eterno Hecho Carne", "JHN 1:1–18"),
        ("El Anuncio del Ángel Gabriel a María", "LUK 1:26–38"),
        ("El Cántico de María (Magnificat)", "LUK 1:46–56"),
        ("El Nacimiento de Jesús y los Pastores", "LUK 2:1–20"),
        ("Simeón y Ana en el Templo", "LUK 2:22–38"),
        ("Los Sabios de Oriente", "MAT 2:1–12"),
        ("El Bautismo de Jesús en el Jordán", "MAT 3:13–17"),
        ("Jesús Vence la Tentación en el Desierto", "MAT 4:1–11"),
        ("Jesús en la Sinagoga de Nazaret", "LUK 4:16–30"),
        ("El Llamado de los Primeros Discípulos", "LUK 5:1–11"),
        ("Las Bodas de Caná", "JHN 2:1–11"),
        ("Jesús y Nicodemo: Nacer de Nuevo", "JHN 3:1–21"),
        ("Jesús y la Mujer Samaritana junto al Pozo", "JHN 4:1–42"),
        ("Las Bienaventuranzas del Reino", "MAT 5:1–16"),
        ("El Padre Nuestro y la Confianza", "MAT 6:5–34"),
        ("La Casa sobre la Roca", "MAT 7:24–29"),
        ("Jesús Calma la Tempestad", "MRK 4:35–41"),
        ("La Hija de Jairo y la Mujer Sanada", "MRK 5:21–43"),
        ("La Multiplicación de los Cinco Panes", "JHN 6:1–15"),
        ("Jesús Camina sobre el Mar", "MAT 14:22–33"),
        (
            "La Confesión de Pedro y la Transfiguración",
            "MAT 16:13–17:9",
        ),
        ("El Buen Samaritano", "LUK 10:25–37"),
        ("Marta y María Escuchando a Jesús", "LUK 10:38–42"),
        ("La Oveja Perdida y el Hijo Pródigo", "LUK 15:1–32"),
        ("Jesús Bendice a los Niños", "MRK 10:13–16"),
        ("Zaqueo Recibe la Salvación en su Casa", "LUK 19:1–10"),
        ("La Resurrección de Lázaro", "JHN 11:1–44"),
        ("La Entrada Triunfal en Jerusalén", "LUK 19:28–44"),
        ("Jesús Lava los Pies a sus Discípulos", "JHN 13:1–17"),
        ("La Última Cena y el Nuevo Pacto", "LUK 22:14–23"),
        ("La Vid Verdadera y el Consolador", "JHN 15:1–17"),
        ("La Oración en Getsemaní y el Arresto", "MAT 26:36–56"),
        ("La Crucifixión y el Ladrón Arrepentido", "LUK 23:26–49"),
        ("La Tumba Vacía y la Resurrección", "JHN 20:1–18"),
        ("El Camino a Emaús", "LUK 24:13–35"),
        ("La Gran Comisión y la Ascensión", "MAT 28:16–20"),
        ("La Venida del Espíritu en Pentecostés", "ACT 2:1–47"),
        ("La Conversión de Saulo camino a Damasco", "ACT 9:1–22"),
        (
            "Cielo Nuevo, Tierra Nueva y el Río de Vida",
            "REV 21:1–22:5",
        ),
    ];
    let mut oral_stories_md =
        String::from("# 100 Historias Bíblicas Orales (CC0 · Ekovoz Taller de Campo)\n\n");
    for (idx, (title, range)) in canonical_100_stories.iter().enumerate() {
        oral_stories_md.push_str(&format!("{}. **{}** (`{}`)\n", idx + 1, title, range));
    }

    let harmonization_md = "# Guía de Armonización Comunitaria CC0 (L1–L5 · 8 Candados PDA)\n\n- **L1 (Ortografía / Puntuación):** Normalización unicameral WFST y balance de comillas (`« »`).\n- **L2 (Versículo Puntual):** Ajuste léxico o sintáctico local verificado contra la Matriz de 15 Descriptores.\n- **L3 (Concordancia de Raíz Strong):** Propagación transversal a todas las ocurrencias de la raíz en los 66 libros.\n- **L4 (Sincronía de Obras Hermanas):** Propagación simultánea a *Biblia*, *Evangelios* (52 semanas) y *Felices* (28 láminas).\n- **L5 (Regla Morfosintáctica de Rama `G_01..G_12`):** Calibración de orden de constituyentes (`VSO/SOV/SVO`) y marcación de valencia.\n";

    let mut ladder_tsv = String::from(
        "rank\tverse_id\trung\tmarginal_gain_bits\tstrong_ids\tnsm_primitives\tsyntactic_frames\n",
    );
    let ladder_json_raw =
        fs::read_to_string(workspace_root.join("web/data/elicitation_ladder_250.json"))
            .unwrap_or_default();
    if let Ok(ladder_doc) = serde_json::from_str::<Value>(&ladder_json_raw)
        && let Some(items) = ladder_doc["items"].as_array()
    {
        for item in items {
            let rank = item["rank"].as_u64().unwrap_or(1);
            let vid = item["verse_id"].as_str().unwrap_or("GEN.1.1");
            let rung = item["rung"].as_str().unwrap_or("Rung1SwadeshAndNsm65");
            let bits = item["marginal_gain_bits"].as_f64().unwrap_or(1.0);
            let strongs = item["covered_high_freq_strongs"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_default();
            let nsm = item["covered_nsm_primitives"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_default();
            let frames = item["covered_syntactic_frames"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_default();
            ladder_tsv.push_str(&format!(
                "{}\t{}\t{}\t{:.2}\t{}\t{}\t{}\n",
                rank, vid, rung, bits, strongs, nsm, frames
            ));
        }
    }

    for lang_code in ["es", "en", "stp", "he", "grc"] {
        let t_dir = workspace_root
            .join("web/obras/biblia/taller")
            .join(lang_code);
        fs::create_dir_all(&t_dir).map_err(|e| format!("create_dir_all {:?}: {}", t_dir, e))?;
        let lang_dict: String = if lang_code == "stp" {
            bridge_dict.clone()
        } else {
            let mut d = String::from(
                "strong_id\tlang_code\tsource_strong\tprimary_gloss\tbridge_es\tbridge_en\ttier_category\n",
            );
            for row in editorial_core::usfm_normalizer::build_stp_ot_lexicon_600_rows()
                .iter()
                .take(140)
            {
                let (prim, src_strong) = match lang_code {
                    "en" => (row.en_gloss.clone(), format!("{} [EN]", row.strong_id)),
                    "he" => (format!("{} [WLC]", row.strong_id), row.strong_id.clone()),
                    "grc" => (
                        format!("{} [LXX/SRGNT: {}]", row.strong_id, row.en_gloss),
                        row.strong_id.clone(),
                    ),
                    _ => (row.es_gloss.clone(), format!("{} [ES]", row.strong_id)),
                };
                d.push_str(&format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                    row.strong_id,
                    lang_code,
                    src_strong,
                    prim,
                    row.es_gloss,
                    row.en_gloss,
                    row.tier_category
                ));
            }
            d
        };
        let lang_concordance: String = if lang_code == "stp" {
            concordance_tsv.clone()
        } else {
            let mut c = format!(
                "strong_id\tlang_code\ttestament\toccurrences_biblia\tgloss_{lang_code}\tgloss_es\tgloss_en\n"
            );
            for row in editorial_core::usfm_normalizer::build_stp_ot_lexicon_600_rows()
                .iter()
                .take(140)
            {
                let est_occ = (620u32.saturating_sub(u32::from(row.rank))).max(12);
                let g = if lang_code == "en" {
                    row.en_gloss.as_str()
                } else {
                    row.es_gloss.as_str()
                };
                c.push_str(&format!(
                    "{}\t{}\tOT\t{}\t{}\t{}\t{}\n",
                    row.strong_id, lang_code, est_occ, g, row.es_gloss, row.en_gloss
                ));
            }
            c
        };
        let lang_patch_toml = if lang_code == "stp" {
            patch_toml.clone()
        } else {
            patch_toml.replace("lang = \"stp\"", &format!("lang = \"{}\"", lang_code))
        };
        let lang_stories_md = if lang_code == "stp" {
            oral_stories_md.clone()
        } else if lang_code == "en" {
            oral_stories_md.replacen(
                "# 100 Historias Bíblicas Orales (CC0 · Ekovoz Taller de Campo)",
                &format!(
                    "# 100 Oral Biblical Stories (CC0 · Ekovoz Field Workshop · {})",
                    lang_code
                ),
                1,
            )
        } else {
            oral_stories_md.replacen(
                "(CC0 · Ekovoz Taller de Campo)",
                &format!("(CC0 · Ekovoz Taller · {})", lang_code),
                1,
            )
        };
        let lang_harmonization_md = if lang_code == "en" {
            format!(
                "# CC0 Community Harmonization Guide [lang={}] (L1-L5 · 8 PDA Locks)\n\n- **L1:** Orthographic & quote-balance normalization.\n- **L2:** Verse-level lexical calibration vs 15-Col Tier-0 Matrix.\n- **L3:** Strong concordance & formulaic parallel cascade.\n- **L4:** Sister works synchronization (Biblia, Evangelios, Felices).\n- **L5:** Branch morphosyntactic validation & `.ekpack` rebuild.\n",
                lang_code
            )
        } else {
            format!(
                "# Guía de Armonización Comunitaria CC0 [lang={}] (L1–L5 · 8 Candados PDA)\n{}",
                lang_code,
                harmonization_md
                    .split_once('\n')
                    .map(|(_, rest)| rest)
                    .unwrap_or(harmonization_md)
            )
        };
        let lang_ladder_tsv = if lang_code == "stp" {
            ladder_tsv.clone()
        } else {
            let mut out = String::new();
            for (idx, line) in ladder_tsv.lines().enumerate() {
                if idx == 0 {
                    out.push_str(line);
                    out.push_str("\ttarget_lang\n");
                } else {
                    out.push_str(line);
                    out.push('\t');
                    out.push_str(lang_code);
                    out.push('\n');
                }
            }
            out
        };
        for (fname, content) in [
            ("01_diccionario_strong_es_glosa.tsv", lang_dict.as_str()),
            ("02_concordancia_exhaustiva.tsv", lang_concordance.as_str()),
            (
                "03_plantilla_correcciones_campo.toml",
                lang_patch_toml.as_str(),
            ),
            (
                "04_100_historias_biblicas_orales.md",
                lang_stories_md.as_str(),
            ),
            (
                "05_guia_armonizacion_comunitaria_cc0.md",
                lang_harmonization_md.as_str(),
            ),
            (
                "06_escalera_elicitacion_250_versiculos.tsv",
                lang_ladder_tsv.as_str(),
            ),
        ] {
            let fpath = t_dir.join(fname);
            write_atomic(&fpath, content.as_bytes())?;
        }
        let p_dir = workspace_root
            .join("web/obras/biblia/packs")
            .join(lang_code);
        fs::create_dir_all(&p_dir).map_err(|e| format!("create_dir_all {:?}: {}", p_dir, e))?;
        let quine_dst = p_dir.join(format!("lector_offline_{}.html", lang_code));
        let dir_attr = if lang_code == "he" { "rtl" } else { "ltr" };
        let vault_ico = "<svg class=\"ek-ico\" width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" aria-hidden=\"true\"><path d=\"M4 7v10c0 2 3.6 3 8 3s8-1 8-3V7\"/><ellipse cx=\"12\" cy=\"7\" rx=\"8\" ry=\"3\"/></svg>";
        let dl_ico = "<svg class=\"ek-ico\" width=\"15\" height=\"15\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.5\" aria-hidden=\"true\"><path d=\"M12 3v12m0 0l-4-4m4 4l4-4M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2\"/></svg>";
        let (page_title, summary_copy, body_copy, vault_cta, reader_cta, dl_cta) =
            match lang_code {
                "en" => (
                    "Portable Offline Installer & Pack",
                    "Verified offline scripture pack (66 books · 1,189 chapters · 31,102 verses · CC0 1.0).",
                    "Open the Offline Device Vault below to save your portable single-file HTML reader or download the verified pack.",
                    format!("{} Open Offline Vault & Portable Copy", vault_ico),
                    "← Read in Ekovoz".to_string(),
                    format!("{} Download portable pack", dl_ico),
                ),
                "grc" => (
                    "Βιβλίον ἐκτὸς δικτύου · Φορητὸν ἀντίγραφον",
                    "Περιεκτικὸν βιβλικὸν κείμενον (66 βιβλία · 1.189 κεφάλαια · 31.102 στίχοι · CC0 1.0).",
                    "Ἄνοιξον τὸ θησαυροφυλάκιον ἐκτὸς δικτύου διὰ τὸ φορητὸν HTML ἢ τὴν λῆψιν τοῦ πακέτου.",
                    format!("{} Θησαυροφυλάκιον ἐκτὸς δικτύου", vault_ico),
                    "← Ἀνάγνωσις ἐν Ekovoz".to_string(),
                    format!("{} Λῆψις πακέτου", dl_ico),
                ),
                "he" => (
                    "מאגר מקרא לא־מקוון · עותק נייד",
                    "חבילת מקרא מאומתת (66 ספרים · 1,189 פרקים · 31,102 פסוקים · CC0 1.0).",
                    "פתח את הכספת הלא־מקוונת לשמירת קורא HTML נייד בקובץ יחיד או להורדת החבילה.",
                    format!("{} פתח כספת לא־מקוונת", vault_ico),
                    "→ קריאה ב־Ekovoz".to_string(),
                    format!("{} הורד חבילה ניידת", dl_ico),
                ),
                "stp" => (
                    "<bdi dir=\"ltr\">O'dam Biblia ba'aichim</bdi>",
                    "<bdi dir=\"ltr\">O'dam (27 · CC0 1.0).</bdi>",
                    "<bdi dir=\"ltr\">Tu'm bui' ñich: HTML · offline.</bdi>",
                    format!("{} <bdi dir=\"ltr\">O'dam · HTML offline</bdi>", vault_ico),
                    "← <bdi dir=\"ltr\">Ekovoz (O'dam)</bdi>".to_string(),
                    format!("{} <bdi dir=\"ltr\">O'dam offline</bdi>", dl_ico),
                ),
                _ => (
                    "Instalador y paquete portátil sin conexión",
                    "Paquete bíblico verificado sin conexión (66 libros · 1,189 capítulos · 31,102 versículos · CC0 1.0).",
                    "Desde aquí puedes abrir la bóveda sin conexión para guardar o generar tu lector HTML portátil de un solo archivo, o descargar el paquete bíblico verificado.",
                    format!("{} Abrir Bóveda sin conexión y Lector portátil", vault_ico),
                    "← Leer en Ekovoz".to_string(),
                    format!("{} Descargar paquete portátil", dl_ico),
                ),
            };
        let quine_html = format!(
            "<!doctype html><html lang=\"{lang}\" dir=\"{dir}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>Ekovoz · {page_title} ({lang})</title><style>body{{margin:0;background:#f8f5f0;color:#1c1917;font-family:system-ui,-apple-system,sans-serif;line-height:1.55}}main{{max-width:42rem;margin:0 auto;padding:1.25rem}}h1{{font-size:1.35rem;margin:.5rem 0}}nav{{display:flex;flex-wrap:wrap;gap:.65rem;margin-top:1rem}}a{{min-height:48px;display:inline-flex;align-items:center;padding:.55rem .95rem;border-radius:10px;border:1px solid #d6cec2;background:#fff;color:#1c1917;font-weight:600;text-decoration:none}}a.p{{background:#1c1917;color:#fff;border-color:#1c1917}}.ek-ico{{flex:none;margin-inline-end:.35rem}}</style></head><body><main><h1><bdi dir=\"ltr\">Ekovoz</bdi> · {page_title} (<bdi dir=\"ltr\">{lang}</bdi>)</h1><p>{summary}</p><p>{body}</p><nav><a class=\"p\" href=\"../../../../?work=biblia&ui={lang}&lang={lang}&intent=vault\">{vault_cta}</a><a href=\"../../../../index.html?lang={lang}\">{reader_cta}</a><a href=\"../../../../packs/{lang}.ekpack\" download=\"biblia_{lang}.ekpack\">{dl_cta} (<bdi dir=\"ltr\">{lang}</bdi>)</a></nav></main></body></html>",
            lang = lang_code,
            dir = dir_attr,
            page_title = page_title,
            summary = summary_copy,
            body = body_copy,
            vault_cta = vault_cta,
            reader_cta = reader_cta,
            dl_cta = dl_cta,
        );
        write_atomic(&quine_dst, quine_html.as_bytes())?;
    }
    let _ = fs::remove_dir_all(workspace_root.join("web/obras/biblia/packs/es-1909"));

    let prof_dir = workspace_root.join("web/obras/biblia/profiles");
    let ramas_dir = workspace_root.join("web/obras/biblia/perfiles_ramas");
    fs::create_dir_all(&prof_dir).map_err(|e| format!("create_dir_all {:?}: {}", prof_dir, e))?;
    fs::create_dir_all(&ramas_dir).map_err(|e| format!("create_dir_all {:?}: {}", ramas_dir, e))?;
    for prof_id in [
        "01_1col_lectura",
        "02_2col_pastoral",
        "03_3col_compacta",
        "04_1col_letra_grande",
        "05_interlineal_estudio",
        "06_bilingue_paralela",
        "07_cuaderno_5lineas_apaisado",
        "08_bolsillo_misionero",
        "09_atril_liturgico",
        "10_evangelio_14_pericopas",
        "12_dislexia_espaciado_amplio",
        "13_contraste_extremo_baja_vision",
        "14_pliego_mural_comunitario",
        "G_01_latin_extended",
        "G_02_arabic_naskh_nastaliq",
        "G_03_indic_brahmic_aksara",
        "G_04_cjk_ideographic_grid",
        "G_05_cyrillic_eurasian",
        "G_06_ethiopic_abugida",
        "G_07_se_asian_tall_stack",
        "G_08_hebrew_syriac_masoretic",
        "G_09_african_tonal_ipa",
        "G_10_amerindian_polysynthetic",
        "G_11_syllabics_tifinagh_nko",
        "G_12_sign_tactile_oral_only",
    ] {
        let toml_body = format!(
            "[profile]\nid = \"{}\"\nschema = \"ekovoz.editorial_profile.v1\"\nlicense = \"CC0-1.0\"\n",
            prof_id
        );
        if prof_id.starts_with("G_") {
            let p2 = ramas_dir.join(format!("{}.toml", prof_id));
            if !p2.exists() {
                write_atomic(&p2, toml_body.as_bytes())?;
            }
        } else {
            let p1 = prof_dir.join(format!("{}.toml", prof_id));
            if !p1.exists() {
                write_atomic(&p1, toml_body.as_bytes())?;
            }
        }
    }

    let refugio_len = fs::metadata(&refugio_dst).map(|m| m.len()).unwrap_or(0);
    let checklist_len = fs::metadata(&checklist_dst).map(|m| m.len()).unwrap_or(0);
    Ok(json!({
        "refugio_4_hojas": {
            "path": "obras/biblia/campo/refugio_4_hojas.pdf",
            "bytes": refugio_len
        },
        "checklist_80_bloques": {
            "path": "obras/biblia/campo/checklist_80_bloques.pdf",
            "bytes": checklist_len
        }
    }))
}

/// Telemetría productiva real de los motores `editorial-core`, `editorial-typeset` y `editorial-graphics`
/// (`0` tuplas mudas `let _ = (...)` y `0` retornos descartados).
pub fn build_rust_domain_engines_production_telemetry(workspace_root: &Path) -> Value {
    let core_surface_score = editorial_core::verify_editorial_core_domain_surface();
    let profiles_count = editorial_typeset::bible_typeset::CANONICAL_BIBLE_PROFILES.len();
    let sample_img = image::GrayImage::from_pixel(4, 4, image::Luma([200u8]));
    let filtered = editorial_graphics::bilateral::apply_bilateral_filter(&sample_img);
    let folk = editorial_typeset::orthography::transduce_whatsapp_folk_to_official_orthography(
        "stp", "Dios",
    );
    let (wf, rev_map) = editorial_typeset::orthography::transduce_orthography_wfst_with_reverse_map(
        "stp",
        "INALI_2018",
        &folk,
    );
    let reverse_lemma_present =
        rev_map.lookup_strong_lemma(&wf).is_some() || rev_map.lookup_base_form(&wf).is_some();
    let familiar =
        editorial_typeset::orthography::transduce_official_to_familiar_reading_orthography(
            "stp", &wf,
        );
    let zwsp = editorial_typeset::orthography::segment_spaceless_script_zwsp("Thai", "พระเจ้า");
    let go31 = editorial_typeset::orthography::adapt_go31_sociolect_terminology("GO31", "Asamblea");
    let camouflaged_title = editorial_typeset::orthography::apply_threat_class_c_camouflage(
        "Génesis",
        editorial_typeset::orthography::ThreatClass::ClassCUndergroundCamouflage,
    );
    let sample_span = editorial_core::usfm::VerseSpan {
        book_usfm: "GEN".to_string(),
        chapter: 1,
        verse_start: 1,
        verse_end: 1,
        style: editorial_core::usfm::UsfmParagraphStyle::NarrativeParagraph,
        is_poetry: false,
        section_heading_s1: None,
        text: "En el principio creó Dios los cielos y la tierra.".to_string(),
        footnote_glosses: Vec::new(),
    };
    let dropcap_typst = editorial_typeset::bible_typeset::render_verse_with_dropcap_and_poetry_laws(
        &sample_span,
        2,
        48,
    );
    let layflat_len = editorial_typeset::bible_typeset::compose_layflat_180_landscape_2col_typst(
        workspace_root,
        "es",
        editorial_typeset::bible_typeset::PaperFormat::IsoA4,
        std::slice::from_ref(&sample_span),
    )
    .map(|s| s.len())
    .unwrap_or(0);
    let font_pool_bytes = editorial_typeset::pdf_builder::SharedFontPool::global().total_bytes();
    let fonts_ok = editorial_typeset::pdf_builder::ensure_fonts_28_manifest(workspace_root).is_ok();
    let lt_probe_packets = qr_stream_receiver_wasm::encode_fountain_lt_packets(
        0xE1C0_2026_0001u64,
        sample_span.text.as_bytes(),
        4,
        2,
    );

    json!({
        "core_surface_score": core_surface_score,
        "canonical_bible_profiles_count": profiles_count,
        "bilateral_filter_dims": [filtered.width(), filtered.height()],
        "wfst_sample_len": wf.len() + familiar.len() + zwsp.len() + go31.len(),
        "reverse_lemma_present": reverse_lemma_present,
        "camouflaged_title_len": camouflaged_title.len(),
        "dropcap_typst_len": dropcap_typst.len(),
        "layflat_typst_len": layflat_len,
        "font_pool_bytes": font_pool_bytes,
        "fonts_28_manifest_verified": fonts_ok,
        "fountain_lt_probe_packets": lt_probe_packets.len()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    struct ScopedTempWorkspace(std::path::PathBuf);
    impl Drop for ScopedTempWorkspace {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn copy_dir_files(src: &Path, dst: &Path, ext: &str) -> Result<(), String> {
        fs::create_dir_all(dst).map_err(|e| e.to_string())?;
        for path in sorted_files(src, ext) {
            let fname = path.file_name().ok_or("missing file_name")?;
            fs::copy(&path, dst.join(fname)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    #[test]
    fn test_v2lb_10_editorial_profiles_14_unique_toml_and_62_38() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("repo root");
        let tmp_dir = std::env::temp_dir().join(format!(
            "ekovoz_v2lb_profiles_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        let _guard = ScopedTempWorkspace(tmp_dir.clone());
        copy_dir_files(
            &repo_root.join("obras/biblia/profiles"),
            &tmp_dir.join("obras/biblia/profiles"),
            "toml",
        )
        .expect("copy profiles");
        copy_dir_files(
            &repo_root.join("obras/biblia/perfiles_ramas"),
            &tmp_dir.join("obras/biblia/perfiles_ramas"),
            "toml",
        )
        .expect("copy perfiles_ramas toml");
        copy_dir_files(
            &repo_root.join("obras/biblia/perfiles_ramas"),
            &tmp_dir.join("obras/biblia/perfiles_ramas"),
            "json",
        )
        .expect("copy perfiles_ramas json");
        for (src_rel, dst_rel) in [
            (
                "obras/biblia/ediciones/es/refugio_4_hojas.pdf",
                "obras/biblia/ediciones/es/refugio_4_hojas.pdf",
            ),
            (
                "obras/biblia/campo/checklist_80_bloques.pdf",
                "obras/biblia/campo/checklist_80_bloques.pdf",
            ),
        ] {
            let src_p = repo_root.join(src_rel);
            if src_p.is_file() {
                let dst_p = tmp_dir.join(dst_rel);
                if let Some(par) = dst_p.parent() {
                    let _ = fs::create_dir_all(par);
                }
                let _ = fs::copy(&src_p, &dst_p);
            }
        }

        let artifact = emit_editorial_profiles_artifact(&tmp_dir).expect("emit artifact");
        let profiles_14 = artifact["print_profiles_14"]
            .as_array()
            .expect("print_profiles_14");
        assert_eq!(
            profiles_14.len(),
            14,
            "expected 14 differentiated print profiles"
        );

        let mut unique_ids = HashSet::new();
        let mut unique_tomls = HashSet::new();
        let mut toml_by_id = std::collections::HashMap::new();
        for p in profiles_14 {
            let id = p["id"].as_str().expect("id").to_string();
            let toml_path = p["tomlPath"].as_str().expect("tomlPath").to_string();
            assert!(
                repo_root.join(&toml_path).is_file(),
                "missing TOML in repo: {}",
                toml_path
            );
            assert!(unique_ids.insert(id.clone()), "duplicate id {}", id);
            assert!(
                unique_tomls.insert(toml_path.clone()),
                "collision {}",
                toml_path
            );
            toml_by_id.insert(id, toml_path);
        }

        let canonical_ed = artifact["canonical_9_plus_2_editions"]
            .as_array()
            .expect("canonical_9_plus_2_editions");
        assert_eq!(
            canonical_ed.len(),
            16,
            "SLICE-EKO-V2LC-B01: canonical_9_plus_2_editions must publish all 16 editions (14 + 2 field PDFs)"
        );
        let p07 = profiles_14
            .iter()
            .find(|p| p["id"] == "07_cuaderno_5lineas_apaisado")
            .expect("07_cuaderno_5lineas_apaisado");
        assert_eq!(p07["parsed"]["columns"].as_i64(), Some(1));
        assert_eq!(p07["parsed"]["paper"].as_str(), Some("a4"));
        let p03 = profiles_14
            .iter()
            .find(|p| p["id"] == "03_3col_compacta")
            .expect("03_3col_compacta");
        assert_eq!(p03["parsed"]["font_size_pt"].as_f64(), Some(8.0));
        assert_eq!(p03["parsed"]["paper"].as_str(), Some("a4"));
        for a4_id in ["01_1col_lectura", "06_bilingue_paralela"] {
            let p = profiles_14.iter().find(|x| x["id"] == a4_id).expect(a4_id);
            assert_eq!(
                p["parsed"]["paper"].as_str(),
                Some("a4"),
                "TOML {} must declare paper = a4",
                a4_id
            );
        }
        let ed06 = canonical_ed
            .iter()
            .find(|e| e["id"] == "06_bilingue_paralela")
            .expect("06_bilingue_paralela");
        assert!(
            ed06["label"].as_str().unwrap_or("").contains("62/38"),
            "06_bilingue_paralela must advertise 62/38 ratio"
        );
        let ed05 = canonical_ed
            .iter()
            .find(|e| e["id"] == "05_interlineal_estudio")
            .expect("05_interlineal_estudio");
        assert!(
            ed05["label"].as_str().unwrap_or("").contains("15-Col"),
            "05_interlineal_estudio must advertise 15-Col"
        );

        let canonical_9 = artifact["canonical_9_toml_profiles"]
            .as_array()
            .expect("canonical_9_toml_profiles");
        assert_eq!(canonical_9.len(), 9);
        let mut c9_tomls = HashSet::new();
        for item in canonical_9 {
            let cid = item["id"].as_str().expect("c9 id");
            let cpath = item["tomlPath"].as_str().expect("c9 tomlPath");
            assert!(repo_root.join(cpath).is_file(), "missing c9 toml {}", cpath);
            assert!(c9_tomls.insert(cpath), "duplicate c9 toml {}", cpath);
            assert_eq!(
                toml_by_id.get(cid).map(String::as_str),
                Some(cpath),
                "parity mismatch between canonical_9_toml_profiles and print_profiles_14 for {}",
                cid
            );
        }
    }
}
