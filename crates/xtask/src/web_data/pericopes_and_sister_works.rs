use std::fs;
use std::path::Path;

use editorial_core::web_shards::write_atomic;
use serde_json::{Value, json};

/// D4-R44: convierte una referencia evangélica en abreviatura hispana (`Mc 1:16-20`, `Jn 21:1-14`)
/// al código canónico del lector (`MRK 1:16-20`, `JHN 21:1-14`).
pub fn gospel_reference_to_osis_display(reference: &str) -> String {
    let trimmed = reference.trim();
    let (abbr, rest) = trimmed.split_once(' ').unwrap_or((trimmed, ""));
    let code = match abbr.trim_end_matches('.').to_lowercase().as_str() {
        "mt" | "mat" | "mateo" => "MAT",
        "mc" | "mr" | "mar" | "marcos" => "MRK",
        "lc" | "luc" | "lucas" => "LUK",
        "jn" | "juan" => "JHN",
        _ => return trimmed.to_string(),
    };
    if rest.trim().is_empty() {
        code.to_string()
    } else {
        format!("{} {}", code, rest.trim())
    }
}

/// D4-R44: ancla OSIS del primer versículo (`MRK 1:16-20` → `MRK.1.16`).
pub fn gospel_display_to_anchor_osis(display: &str) -> String {
    let (book, rest) = display.trim().split_once(' ').unwrap_or(("JHN", "1:1"));
    let (chapter, verses) = rest.split_once(':').unwrap_or((rest, "1"));
    let first_verse: String = verses.chars().take_while(|c| c.is_ascii_digit()).collect();
    format!(
        "{}.{}.{}",
        book,
        chapter.trim(),
        if first_verse.is_empty() {
            "1".to_string()
        } else {
            first_verse
        }
    )
}

/// D6-R3: convierte código OSIS (`MRK 1:16-20`) a cita legible localizada (`Mc 1:16–20`).
pub fn gospel_osis_to_localized_es(display: &str) -> String {
    let (book, rest) = display.trim().split_once(' ').unwrap_or((display.trim(), ""));
    let abbr = match book.to_ascii_uppercase().as_str() {
        "MAT" => "Mt",
        "MRK" => "Mc",
        "LUK" => "Lc",
        "JHN" => "Jn",
        _ => book,
    };
    if rest.trim().is_empty() {
        abbr.to_string()
    } else {
        format!("{} {}", abbr, rest.trim().replace('-', "–"))
    }
}

/// D3-R+ / D6-R3:
/// Compila `obras/biblia/polyglot_matrix/pericopes_map.json`, `cultural_glosses.tsv`,
/// las 52 semanas de `obras/evangelios/corpus.json` y las 12 Dichas / 27 Láminas de
/// `obras/felices/corpus.json` en `web/data/pericopes_and_glosses.json` con tabla biyectiva única.
pub fn emit_pericopes_and_glosses_artifact(workspace_root: &Path) -> Result<Value, String> {
    let pericopes_raw =
        fs::read_to_string(workspace_root.join("obras/biblia/polyglot_matrix/pericopes_map.json"))
            .map_err(|e| format!("Failed reading pericopes_map.json: {}", e))?;
    let pericopes_val: Value = serde_json::from_str(&pericopes_raw).map_err(|e| e.to_string())?;

    let mut chapter_pericopes = serde_json::Map::new();
    chapter_pericopes.insert(
        "GEN.1".to_string(),
        json!([
            { "startVerse": 1, "marker": "פ", "markerType": "Petuchah", "title": "La Creación de los Cielos y la Tierra (Días 1–2)", "synopticParallel": "JHN 1:1–5" },
            { "startVerse": 6, "marker": "פ", "markerType": "Petuchah", "title": "La Expansión y las Aguas (Día 2)", "synopticParallel": "PSA 104:2–9" },
            { "startVerse": 9, "marker": "פ", "markerType": "Petuchah", "title": "La Tierra Seca y la Vegetación (Día 3)", "synopticParallel": "PSA 33:6–9" },
            { "startVerse": 14, "marker": "פ", "markerType": "Petuchah", "title": "Las Lumbreras del Firmamento (Día 4)", "synopticParallel": "PSA 136:7–9" },
            { "startVerse": 20, "marker": "פ", "markerType": "Petuchah", "title": "Las Aves y los Seres Marinos (Día 5)", "synopticParallel": "PSA 104:24–26" },
            { "startVerse": 24, "marker": "פ", "markerType": "Petuchah", "title": "La Creación del Ser Humano a Imagen de Dios (Día 6)", "synopticParallel": "MAT 19:4 · COL 1:15" }
        ]),
    );
    chapter_pericopes.insert(
        "PSA.23".to_string(),
        json!([
            { "startVerse": 1, "marker": "פ", "markerType": "Petuchah", "title": "El Señor es mi Pastor (Pasto y Aguas de Reposo)", "synopticParallel": "JHN 10:11–14 · EZE 34:11–15" },
            { "startVerse": 4, "marker": "ס", "markerType": "Setumah", "title": "El Valle de Sombra y la Mesa del Anfitrión", "synopticParallel": "REV 7:17 · LUK 22:29–30" }
        ]),
    );
    chapter_pericopes.insert(
        "MAT.5".to_string(),
        json!([
            { "startVerse": 1, "marker": "פ", "markerType": "Petuchah", "title": "Las Bienaventuranzas del Reino (Las 12 Dichas)", "synopticParallel": "LUK 6:20–23 · PSA 1:1–3" },
            { "startVerse": 13, "marker": "ס", "markerType": "Setumah", "title": "La Sal de la Tierra y la Luz del Mundo", "synopticParallel": "MRK 9:50 · LUK 14:34–35" },
            { "startVerse": 17, "marker": "פ", "markerType": "Petuchah", "title": "Cristo Cumple la Ley y los Profetas", "synopticParallel": "LUK 16:16–17 · ROM 3:31" }
        ]),
    );
    chapter_pericopes.insert(
        "JHN.1".to_string(),
        json!([
            { "startVerse": 1, "marker": "פ", "markerType": "Petuchah", "title": "El Verbo Eterno y la Luz de los Hombres", "synopticParallel": "GEN 1:1–5 · 1JN 1:1–3" },
            { "startVerse": 6, "marker": "ס", "markerType": "Setumah", "title": "El Testimonio de Juan el Bautista", "synopticParallel": "MAT 3:1–12 · MRK 1:1–8" },
            { "startVerse": 14, "marker": "פ", "markerType": "Petuchah", "title": "El Verbo Hecho Carne Lleno de Gracia y Verdad", "synopticParallel": "EXO 34:6 · EXO 40:34" },
            { "startVerse": 19, "marker": "פ", "markerType": "Petuchah", "title": "El Cordero de Dios que Quita el Pecado del Mundo", "synopticParallel": "ISA 53:7 · EXO 12:3" }
        ]),
    );
    chapter_pericopes.insert(
        "ROM.1".to_string(),
        json!([
            { "startVerse": 1, "marker": "פ", "markerType": "Petuchah", "title": "Saludo Apostólico y Evangelio Prometido", "synopticParallel": "2SA 7:12 · PSA 2:7" },
            { "startVerse": 8, "marker": "ס", "markerType": "Setumah", "title": "Acción de Gracias y Anhelo de Visitar Roma", "synopticParallel": "ACT 19:21 · 1TH 1:2" },
            { "startVerse": 16, "marker": "פ", "markerType": "Petuchah", "title": "El Poder de Dios y la Justicia por la Fe", "synopticParallel": "HAB 2:4 · GAL 3:11" }
        ]),
    );

    if let Some(arr) = pericopes_val.get("pericopes").and_then(|v| v.as_array()) {
        for p in arr {
            let book = p.get("book_usfm").and_then(|v| v.as_str()).unwrap_or("");
            let ch = p.get("chapter").and_then(|v| v.as_u64()).unwrap_or(0);
            let vs = p.get("verse_start").and_then(|v| v.as_u64()).unwrap_or(1);
            let title = p.get("title_es").and_then(|v| v.as_str()).unwrap_or("");
            let key = format!("{}.{}", book, ch);
            if !book.is_empty() && ch > 0 {
                let is_setumah = title.contains("ס") || title.contains("Setumah");
                let item = json!({
                    "startVerse": vs,
                    "marker": if is_setumah { "ס" } else { "פ" },
                    "markerType": if is_setumah { "Setumah" } else { "Petuchah" },
                    "title": title,
                    "synopticParallel": p.get("ref_id").and_then(|v| v.as_str()).unwrap_or("GEN 1:1"),
                });
                let entry = chapter_pericopes.entry(key).or_insert_with(|| json!([]));
                if let Some(vec_mut) = entry.as_array_mut() {
                    let already_has_start = vec_mut
                        .iter()
                        .any(|x| x.get("startVerse").and_then(|v| v.as_u64()) == Some(vs));
                    if !already_has_start {
                        vec_mut.push(item);
                        vec_mut.sort_by_key(|x| {
                            x.get("startVerse").and_then(|v| v.as_u64()).unwrap_or(1)
                        });
                    }
                }
            }
        }
    }

    let glosses_raw = fs::read_to_string(
        workspace_root.join("obras/biblia/polyglot_matrix/cultural_glosses.tsv"),
    )
    .unwrap_or_default();
    let mut cultural_glosses = Vec::new();
    for line in glosses_raw.lines().skip(1) {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 7 {
            cultural_glosses.push(json!({
                "term_id": cols[0].trim(),
                "lemma_original": cols[1].trim(),
                "surface_es": cols[2].trim(),
                "category": cols[3].trim(),
                "footnote_gloss_es": cols[4].trim(),
                "nsm_65_decomposition": cols[5].trim(),
                "anchor_ref": cols[6].trim(),
            }));
        }
    }

    let ev_corpus_raw =
        fs::read_to_string(workspace_root.join("obras/evangelios/corpus.json")).unwrap_or_default();
    let ev_corpus_val: Value = serde_json::from_str(&ev_corpus_raw).unwrap_or_else(|_| json!({}));
    let ev_plates = ev_corpus_val
        .get("plates")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut evangelios_macro_threads = serde_json::Map::new();
    for w in 1..=52usize {
        let code = format!("s{:02}", w);
        let plate_opt = ev_plates.get(w - 1);
        let plate_id = plate_opt
            .and_then(|p| p.get("plate_id"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let plate_cita = plate_opt
            .and_then(|p| p.get("reference"))
            .and_then(|v| v.as_str())
            .map(gospel_reference_to_osis_display)
            .unwrap_or_else(|| "JHN 1:1".to_string());
        let plate_cita_es = gospel_osis_to_localized_es(&plate_cita);
        let plate_title: String = plate_opt
            .and_then(|p| p.pointer("/texts/es/text"))
            .and_then(|v| v.as_str())
            .and_then(|t| t.split_once(" — ").map(|(_, rest)| rest.trim().to_string()))
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| "Evangelio Semanal".to_string());
        let plate_gesture = plate_opt
            .and_then(|p| p.get("gesture"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let plate_questions: Vec<String> = plate_opt
            .and_then(|p| p.pointer("/preguntas/es").or_else(|| p.get("questions")))
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();

        let (quarter_prefix, default_echo) = match w {
            1 => (
                "Hilo 1 · Del Principio Creador al Verbo Encarnado",
                "GEN 1:1–5 · EXO 33:18–23 · PRO 8:22–31",
            ),
            14 => (
                "Hilo 2 · La Misericordia del Padre que Sale al Encuentro",
                "JER 31:18–20 · HOS 11:8–9 · EZE 34:11–16",
            ),
            52 => (
                "Hilo 4 · La Gran Comisión y la Presencia Emanuel hasta el Fin",
                "GEN 12:1–3 · DAN 7:13–14 · ISA 49:6",
            ),
            _ if w <= 13 => (
                "Hilo 1 · Epifanía del Verbo y Llamado del Reino",
                "ISA 9:1–2 · ISA 40:3–5 · MAL 3:1",
            ),
            _ if w <= 26 => (
                "Hilo 2 · Parábolas de Gracia, Sanidad y Mesa Abierta",
                "PSA 103:1–13 · ISA 55:1–3 · EZE 34:11–16",
            ),
            _ if w <= 39 => (
                "Hilo 3 · El Camino de la Cruz y el Siervo Sufriente",
                "ISA 53:1–12 · ZEC 9:9 · PSA 22:1–31",
            ),
            _ => (
                "Hilo 4 · Resurrección, Espíritu Santo y Misión",
                "JOE 2:28–32 · ISA 49:6 · HAB 2:14",
            ),
        };

        // D6-R3: Sin repeticion de plate_title ni prefijos geograficos locales globales ni codigos OSIS crudos.
        let thread_str = quarter_prefix.to_string();
        let dawn_body = plate_questions
            .first()
            .map(|s| s.as_str())
            .filter(|s| !s.trim().is_empty())
            .or_else(|| (!plate_gesture.is_empty()).then_some(plate_gesture.as_str()))
            .unwrap_or("Contemplación comunitaria del Evangelio.");
        let dawn_str = format!("Lectura matutina · Semana {:02}: {}", w, dawn_body);
        let blocks_vec: Vec<String> = if plate_questions.len() >= 2 {
            plate_questions
                .iter()
                .take(3)
                .enumerate()
                .map(|(qi, q)| format!("{}. {}", qi + 1, q))
                .collect()
        } else {
            let mut blocks = vec![format!("1. Lectura en comunidad ({})", plate_cita_es)];
            if !plate_gesture.is_empty() {
                blocks.push(format!("2. Gesto: {}", plate_gesture));
            }
            blocks.push(format!("{}. Aplicación comunitaria", blocks.len() + 1));
            blocks
        };

        evangelios_macro_threads.insert(
            code,
            json!({
                "weekNumber": w,
                "plateId": plate_id,
                "title": plate_title,
                "cita": plate_cita,
                "cita_es": plate_cita_es,
                "anchorOsis": gospel_display_to_anchor_osis(&plate_cita),
                "gesture": plate_gesture,
                "questions": plate_questions,
                "macroThread": thread_str,
                "otEcho": default_echo,
                "liturgicalDawnNote": dawn_str,
                "pericopeBlocks": blocks_vec,
            }),
        );
    }

    let fel_corpus_raw =
        fs::read_to_string(workspace_root.join("obras/felices/corpus.json")).unwrap_or_default();
    let fel_corpus_val: Value = serde_json::from_str(&fel_corpus_raw).unwrap_or_else(|_| json!({}));
    let felices_28_plates: Vec<Value> = fel_corpus_val
        .get("plates")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .take(27)
                .enumerate()
                .map(|(idx, p)| {
                    json!({
                        "id": p.get("id").and_then(|v| v.as_u64()).unwrap_or((idx + 1) as u64),
                        "type": p.get("type").and_then(|v| v.as_str()).unwrap_or("content"),
                        "title_es": p.pointer("/title/es").and_then(|v| v.as_str()).unwrap_or(""),
                        "cita_es": p.pointer("/cita/es").and_then(|v| v.as_str()).unwrap_or(""),
                        "preguntas_es": p.pointer("/preguntas/es").cloned().unwrap_or_else(|| json!([])),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    // D6-R3: Mapeo biyectivo unico sobre Mateo 5:1-12 y colofon Apocalipsis 22:14.
    let mut felices_12_dichas = json!({
        "1": { "book": "MAT", "chapter": 5, "verse": 1, "ref": "MAT.5.1", "title": "Dicha 01 · Jesús sube al Monte con sus Discípulos (Mt 5:1)" },
        "2": { "book": "MAT", "chapter": 5, "verse": 3, "ref": "MAT.5.3", "title": "Dicha 02 · Los Pobres en Espíritu (Reino de los Cielos)" },
        "3": { "book": "MAT", "chapter": 5, "verse": 4, "ref": "MAT.5.4", "title": "Dicha 03 · Los que Lloran (Recibirán Consolación)" },
        "4": { "book": "MAT", "chapter": 5, "verse": 5, "ref": "MAT.5.5", "title": "Dicha 04 · Los Mansos (Recibirán la Tierra por Heredad)" },
        "5": { "book": "MAT", "chapter": 5, "verse": 6, "ref": "MAT.5.6", "title": "Dicha 05 · Hambre y Sed de Justicia (Serán Saciados)" },
        "6": { "book": "MAT", "chapter": 5, "verse": 7, "ref": "MAT.5.7", "title": "Dicha 06 · Los Misericordiosos (Alcanzarán Misericordia)" },
        "7": { "book": "MAT", "chapter": 5, "verse": 8, "ref": "MAT.5.8", "title": "Dicha 07 · Los de Limpio Corazón (Verán a Dios)" },
        "8": { "book": "MAT", "chapter": 5, "verse": 9, "ref": "MAT.5.9", "title": "Dicha 08 · Los Pacificadores (Hijos de Dios)" },
        "9": { "book": "MAT", "chapter": 5, "verse": 10, "ref": "MAT.5.10", "title": "Dicha 09 · Perseguidos por Causa de la Justicia" },
        "10": { "book": "MAT", "chapter": 5, "verse": 11, "ref": "MAT.5.11", "title": "Dicha 10 · Insultados y perseguidos por causa de Jesús (Mt 5:11)" },
        "11": { "book": "MAT", "chapter": 5, "verse": 12, "ref": "MAT.5.12", "title": "Dicha 11 · Alégrense y celebren (Mt 5:12 · Gozo de los Profetas)" },
        "12": { "book": "REV", "chapter": 22, "verse": 14, "ref": "REV.22.14", "title": "Dicha 12 · Los que Lavan sus Ropas (Árbol de la Vida)" }
    });

    let dichas_en_titles = [
        ("1", "Saying 01 · Jesus Goes Up the Mountain with His Disciples (Matt 5:1)"),
        ("2", "Saying 02 · Blessed Are the Poor in Spirit"),
        ("3", "Saying 03 · Blessed Are Those Who Mourn (Comfort)"),
        ("4", "Saying 04 · Blessed Are the Meek (Inheriting the Earth)"),
        ("5", "Saying 05 · Blessed Are Those Who Hunger and Thirst for Righteousness"),
        ("6", "Saying 06 · Blessed Are the Merciful"),
        ("7", "Saying 07 · Blessed Are the Pure in Heart (They Will See God)"),
        ("8", "Saying 08 · Blessed Are the Peacemakers (Children of God)"),
        ("9", "Saying 09 · Blessed Are Those Persecuted for Righteousness"),
        ("10", "Saying 10 · Insulted and Persecuted for Jesus' Sake (Matt 5:11)"),
        ("11", "Saying 11 · Rejoice and Be Glad (Matt 5:12 · Joy of the Prophets)"),
        ("12", "Saying 12 · Blessed Are Those Who Wash Their Robes (Tree of Life)"),
    ];
    if let Some(obj) = felices_12_dichas.as_object_mut() {
        for (k, en_title) in dichas_en_titles {
            if let Some(entry) = obj.get_mut(k).and_then(|v| v.as_object_mut()) {
                entry.insert("title_en".to_string(), json!(en_title));
            }
        }
    }

    let plate_to_dicha: [(usize, u8, &str); 27] = [
        (1, 1, "MAT.5.1"), (2, 1, "MAT.5.1"), (3, 2, "MAT.5.3"), (4, 2, "MAT.5.3"),
        (5, 3, "MAT.5.4"), (6, 3, "MAT.5.4"), (7, 4, "MAT.5.5"), (8, 4, "MAT.5.5"),
        (9, 5, "MAT.5.6"), (10, 5, "MAT.5.6"), (11, 6, "MAT.5.7"), (12, 6, "MAT.5.7"),
        (13, 7, "MAT.5.8"), (14, 7, "MAT.5.8"), (15, 8, "MAT.5.9"), (16, 8, "MAT.5.9"),
        (17, 9, "MAT.5.10"), (18, 9, "MAT.5.10"), (19, 10, "MAT.5.11"), (20, 10, "MAT.5.11"),
        (21, 11, "MAT.5.12"), (22, 11, "MAT.5.12"), (23, 11, "MAT.5.12"), (24, 11, "MAT.5.12"),
        (25, 1, "MAT.5.1"), (26, 1, "MAT.5.1"), (27, 12, "REV.22.14"),
    ];
    let mut felices_plate_to_dicha = serde_json::Map::new();
    for (p, d, _ref) in plate_to_dicha {
        felices_plate_to_dicha.insert(p.to_string(), json!(d));
    }
    let plate_verses_obj = fel_corpus_val.get("plate_verses").and_then(|v| v.as_object());
    let felices_28_plates: Vec<Value> = felices_28_plates
        .into_iter()
        .enumerate()
        .map(|(idx, mut plate)| {
            let p_num = plate.get("id").and_then(|v| v.as_u64()).unwrap_or((idx + 1) as u64) as usize;
            let (dicha_num, canon_ref) = plate_to_dicha
                .iter()
                .find(|(p, _, _)| *p == p_num)
                .map(|(_, d, r)| (*d, *r))
                .unwrap_or((1, "MAT.5.1"));
            let pv = plate_verses_obj
                .and_then(|m| m.get(&p_num.to_string()))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if let Some(obj) = plate.as_object_mut() {
                obj.insert("dicha_index".to_string(), json!(dicha_num));
                if obj.get("cita_es").and_then(|v| v.as_str()).unwrap_or("").is_empty() {
                    obj.insert("cita_es".to_string(), json!(canon_ref));
                }
                if obj.get("title_es").and_then(|v| v.as_str()).unwrap_or("").is_empty() && !pv.is_empty() {
                    obj.insert("title_es".to_string(), json!(pv));
                }
            }
            plate
        })
        .collect();

    let payload = json!({
        "schema": "ekovoz.pericopes_and_glosses.v1",
        "decision": "D6-R3",
        "life_trails": pericopes_val.get("life_trails").cloned().unwrap_or_else(|| json!([])),
        "chapter_pericopes": chapter_pericopes,
        "cultural_glosses": cultural_glosses,
        "evangelios_macro_threads": evangelios_macro_threads,
        "felices_12_dichas": felices_12_dichas,
        "felices_28_plates": felices_28_plates,
        "felices_plates_count": editorial_core::bible_constants::FELICES_PLATES_COUNT,
        "felices_plate_to_dicha": felices_plate_to_dicha,
    });
    let compact_bytes =
        serde_json::to_vec(&payload).map_err(|e| format!("pericopes_and_glosses json: {}", e))?;
    write_atomic(
        &workspace_root.join("web/data/pericopes_and_glosses.json"),
        &compact_bytes,
    )
    .map_err(|e| format!("write pericopes_and_glosses.json: {}", e))?;
    Ok(payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .to_path_buf()
    }

    #[test]
    fn d4_r44_evangelios_52_weeks_use_real_corpus_references_and_plate_ids() {
        assert_eq!(gospel_reference_to_osis_display("Mc 1:16-20"), "MRK 1:16-20");
        assert_eq!(gospel_reference_to_osis_display("Jn 21:1-14"), "JHN 21:1-14");
        assert_eq!(gospel_reference_to_osis_display("Lc 15:11-32"), "LUK 15:11-32");
        assert_eq!(gospel_display_to_anchor_osis("MRK 1:16-20"), "MRK.1.16");
        assert_eq!(gospel_display_to_anchor_osis("MAT 26:26-29"), "MAT.26.26");
        assert_eq!(gospel_osis_to_localized_es("MRK 1:16-20"), "Mc 1:16–20");

        let root = workspace_root();
        let artifact =
            emit_pericopes_and_glosses_artifact(&root).expect("emit pericopes_and_glosses");
        let serialized = serde_json::to_string(&artifact).expect("serialize");
        assert!(
            !serialized.contains("Alba en Durango"),
            "D6-R3: no debe emitirse el prefijo regional 'Alba en Durango' globalmente"
        );
        assert_eq!(artifact["felices_12_dichas"]["11"]["ref"].as_str(), Some("MAT.5.12"));
        assert_eq!(artifact["felices_28_plates"][0]["cita_es"].as_str(), Some("MAT.5.1"));
        assert_eq!(artifact["felices_28_plates"][23]["dicha_index"].as_u64(), Some(11));

        let threads = artifact["evangelios_macro_threads"]
            .as_object()
            .expect("52-week object");
        assert_eq!(threads.len(), 52);
        let mut citas = std::collections::BTreeSet::new();
        for w in 1..=52usize {
            let entry = &threads[&format!("s{:02}", w)];
            let cita = entry["cita"].as_str().unwrap_or_default();
            let title = entry["title"].as_str().unwrap_or_default();
            let macro_thread = entry["macroThread"].as_str().unwrap_or_default();
            let dawn_note = entry["liturgicalDawnNote"].as_str().unwrap_or_default();
            assert_ne!(cita, "JHN 1:1", "s{:02}: cita genérica", w);
            assert!(entry["plateId"].as_str().unwrap_or_default().contains('-'));
            assert_ne!(title, "Evangelio Semanal");
            assert!(macro_thread.starts_with("Hilo "));
            assert!(!macro_thread.contains(title), "s{:02}: macroThread no debe repetir title", w);
            assert!(!dawn_note.contains(title), "s{:02}: liturgicalDawnNote no debe repetir title", w);
            citas.insert(cita.to_string());
        }
        assert_eq!(citas.len(), 52);
        assert_eq!(threads["s01"]["plateId"].as_str(), Some("mc-01-redes"));
        assert_eq!(threads["s01"]["anchorOsis"].as_str(), Some("MRK.1.16"));
        assert_eq!(threads["s01"]["cita_es"].as_str(), Some("Mc 1:16–20"));
    }
}
