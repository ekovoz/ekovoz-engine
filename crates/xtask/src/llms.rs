use std::path::Path;
use std::fs;
use editorial_core::work::WorkMetadata;
use editorial_core::language::LanguagePack;
use std::collections::BTreeMap;

/// Obras en etapa de borrador excluidas deliberadamente de los manifiestos públicos de IAs (`D6-R11`).
/// REGLA PERMANENTE DE GOBERNANZA: No retirar `"evangelios"` durante auditorías de paridad backend->UI
/// sin autorización explícita de lanzamiento; debe coincidir con `WORK_LIFECYCLE` (`"draft"`).
pub const DRAFT_WORK_IDS: &[&str] = &["evangelios"];

#[inline]
pub fn is_public_work_with_drafts(work_id: &str, draft_ids: &[&str]) -> bool {
    !draft_ids
        .iter()
        .any(|draft_id| draft_id.eq_ignore_ascii_case(work_id.trim()))
}

#[inline]
pub fn is_public_work_for_llms(work_id: &str) -> bool {
    is_public_work_with_drafts(work_id, DRAFT_WORK_IDS)
}

/// Genera la arquitectura Dual-Head de archivos para Agentes de IA y LLMs:
/// - `web/llms.txt`: Manifiesto canónico conciso conforme a la especificación de llmstxt.org
/// - `web/llms-full.txt`: Corpus bíblico completo continuo
/// - `web/llms/<work>/<lang>.md`: Partición limpia en Markdown por obra e idioma para optimizar consumo de tokens
pub fn generate_llms_artifacts(
    works: &[WorkMetadata],
    langs: &BTreeMap<String, LanguagePack>,
    web_dir: &Path,
) -> Result<(), String> {
    generate_llms_artifacts_with_drafts(works, langs, web_dir, DRAFT_WORK_IDS)
}

pub fn generate_llms_artifacts_with_drafts(
    works: &[WorkMetadata],
    langs: &BTreeMap<String, LanguagePack>,
    web_dir: &Path,
    draft_ids: &[&str],
) -> Result<(), String> {
    fs::create_dir_all(web_dir).map_err(|e| format!("Error al crear {}: {}", web_dir.display(), e))?;
    let llms_dir = web_dir.join("llms");
    fs::create_dir_all(&llms_dir).map_err(|e| format!("Error al crear {}: {}", llms_dir.display(), e))?;
    let use_global_drafts = draft_ids == DRAFT_WORK_IDS;
    let public_works: Vec<&WorkMetadata> = works
        .iter()
        .filter(|work| {
            if use_global_drafts {
                is_public_work_for_llms(&work.id)
            } else {
                is_public_work_with_drafts(&work.id, draft_ids)
            }
        })
        .collect();

    // 1. web/llms.txt (Manifiesto Raíz)
    let mut manifest = String::new();
    manifest.push_str("# Ekovoz Editorial — Canonical Manifest for AI Agents\n\n");
    manifest.push_str("> Ekovoz is a recursive, decentralized, open-access biblical editorial platform. All publications are released under the Creative Commons Attribution-ShareAlike 4.0 International License (CC-BY-SA-4.0).\n\n");
    manifest.push_str("## Canonical Works Catalog\n\n");

    for work in &public_works {
        manifest.push_str(&format!(
            "- [{}](https://ekovoz.org/llms/{}/): {} plates, class {}, license {}\n",
            work.title,
            work.id,
            work.total_plates,
            work.manifest.class,
            work.manifest.license.as_deref().unwrap_or("CC-BY-SA-4.0")
        ));
    }

    manifest.push_str("\n## Full Documentation & Complete Text\n\n");
    manifest.push_str("- [Full Combined Corpus (llms-full.txt)](https://ekovoz.org/llms-full.txt): Complete textual corpus of all canonical works across all verified languages.\n\n");

    manifest.push_str("## Multilingual Partitions (Zero Token Bloat)\n\n");
    for work in &public_works {
        manifest.push_str(&format!("### Work: {} (`{}`)\n\n", work.title, work.id));
        for trans in &work.manifest.translations {
            if !trans.approved {
                continue;
            }
            let lang_name = langs.get(&trans.lang).map(|p| p.name.as_str()).unwrap_or(trans.lang.as_str());
            let autonym = langs.get(&trans.lang).map(|p| p.autonym.as_str()).unwrap_or(trans.lang.as_str());
            manifest.push_str(&format!(
                "- [{lang_name} - {autonym}](https://ekovoz.org/llms/{}/{}.md): {} ({}) in raw clean Markdown.\n",
                work.id, trans.lang, work.title, trans.lang
            ));
        }
        manifest.push('\n');
    }

    manifest.push('\n');
    manifest.push_str(&generate_hierarchical_bible_llms_index(12, 7164));

    let llms_txt_path = web_dir.join("llms.txt");
    fs::write(&llms_txt_path, &manifest)
        .map_err(|e| format!("Error al escribir {}: {}", llms_txt_path.display(), e))?;
    println!("  [LLMS] {} generado exitosamente", llms_txt_path.display());

    // 2. web/llms-full.txt (Corpus Completo)
    let mut full_txt = String::new();
    full_txt.push_str("# Ekovoz Editorial — Complete Canonical Corpus\n\n");

    for work in &public_works {
        let work_llms_dir = llms_dir.join(&work.id);
        fs::create_dir_all(&work_llms_dir)
            .map_err(|e| format!("Error al crear {}: {}", work_llms_dir.display(), e))?;

        let corpus_path = work.root_path.join("corpus.json");
        if !corpus_path.exists() {
            continue;
        }

        let corpus_str = fs::read_to_string(&corpus_path)
            .map_err(|e| format!("Error al leer {}: {}", corpus_path.display(), e))?;
        let corpus_json: serde_json::Value = serde_json::from_str(&corpus_str)
            .map_err(|e| format!("Error al parsear {}: {}", corpus_path.display(), e))?;

        full_txt.push_str(&format!("========================================\nOBRA: {} ({})\n========================================\n\n", work.title, work.id));

        for trans in &work.manifest.translations {
            if !trans.approved {
                continue;
            }

            let lang = &trans.lang;
            let lang_meta = langs.get(lang);
            let dir_str = lang_meta.map(|p| p.direction.as_str()).unwrap_or("ltr");
            let lang_name = lang_meta.map(|p| p.name.as_str()).unwrap_or(lang.as_str());

            let mut partition = String::new();
            partition.push_str("---\n");
            partition.push_str(&format!("work_id: {}\n", work.id));
            partition.push_str(&format!("title: \"{}\"\n", work.title));
            partition.push_str(&format!("language: {}\n", lang));
            partition.push_str(&format!("direction: {}\n", dir_str));
            partition.push_str(&format!("total_plates: {}\n", work.total_plates));
            partition.push_str("license: CC-BY-SA-4.0\n");
            partition.push_str(&format!("canonical_url: https://ekovoz.org/{}/\n", if lang == "es" { "".to_string() } else { format!("{}/", lang) }));
            partition.push_str("---\n\n");
            partition.push_str(&format!("# {} ({})\n\n", work.title, lang_name));

            if let Some(plates) = corpus_json.get("plates").and_then(|p| p.as_array()) {
                for (idx, plate) in plates.iter().enumerate() {
                    let plate_num = idx + 1;
                    let ref_str = plate.get("reference").and_then(|r| r.as_str()).unwrap_or("");
                    let plate_type = plate.get("type").and_then(|t| t.as_str()).unwrap_or("lamina");

                    let text = plate.get("texts")
                        .and_then(|t| t.get(lang))
                        .and_then(|l| l.get("text"))
                        .and_then(|s| s.as_str())
                        .unwrap_or("");

                    partition.push_str(&format!("## Lámina {}: {} ({})\n\n", plate_num, ref_str, plate_type));
                    partition.push_str(&format!("{}\n\n", text));

                    full_txt.push_str(&format!("[{}:{}] ({}) {}\n", work.id, plate_num, lang, text));
                }
            }

            let partition_path = work_llms_dir.join(format!("{}.md", lang));
            fs::write(&partition_path, partition)
                .map_err(|e| format!("Error al escribir {}: {}", partition_path.display(), e))?;
        }
    }

    let full_txt_path = web_dir.join("llms-full.txt");
    fs::write(&full_txt_path, full_txt)
        .map_err(|e| format!("Error al escribir {}: {}", full_txt_path.display(), e))?;
    println!("  [LLMS] {} y particiones por idioma generadas", full_txt_path.display());

    Ok(())
}

/// Genera el índice jerárquico para agentes IA (`Decisiones 38C y 41C`) manteniendo el Plano de Control < 15 MB.
pub fn generate_hierarchical_bible_llms_index(region_count: usize, total_languages: usize) -> String {
    let mut out = String::new();
    out.push_str("# Ekovoz Polyglot Bible — Hierarchical AI Index (< 15 MB Control Plane)\n");
    out.push_str(&format!("total_languages: {}\nregions: {}\n", total_languages, region_count));
    for r in 1..=region_count {
        out.push_str(&format!("- region_{:02}: https://ekovoz.org/shards/region_{:02}.json (repo: ekovoz-b{:02})\n", r, r, r));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial_core::manifest::{WorkManifest, TranslationGate};

    #[test]
    fn test_llms_txt_and_partitions_generation() {
        let temp_dir = std::env::temp_dir().join("ekovoz_test_llms");
        fs::create_dir_all(&temp_dir).unwrap();

        let work = WorkMetadata {
            id: "felices".to_string(),
            title: "Los Felices del Señor Jesús".to_string(),
            total_plates: 27,
            manifest: WorkManifest {
                work_id: "felices".to_string(),
                version: 1,
                class: "A".to_string(),
                profiles: vec!["foto".to_string()],
                papers: None,
                dict_id: None,
                granularity: None,
                pubkey: None,
                creator_commitment_hash: None,
                license: Some("CC-BY-SA-4.0".to_string()),
                translations: vec![
                    TranslationGate { lang: "es".to_string(), approved: true },
                ],
            },
            root_path: std::path::PathBuf::from("obras/felices"),
        };

        let mut langs = BTreeMap::new();
        langs.insert("es".to_string(), LanguagePack {
            code: "es".to_string(),
            slug: "es".to_string(),
            name: "Español".to_string(),
            autonym: "Español".to_string(),
            direction: "ltr".to_string(),
            script: "latin".to_string(),
            font_family: "EB Garamond".to_string(),
            line_height_scale: 1.0,
            font_size_scale: 1.0,
            locale: "es_ES".to_string(),
            approved: true,
        });

        generate_llms_artifacts(&[work], &langs, &temp_dir).expect("Debe generar artefactos LLMS");

        let llms_txt = fs::read_to_string(temp_dir.join("llms.txt")).unwrap();
        assert!(llms_txt.contains("# Ekovoz Editorial — Canonical Manifest for AI Agents"));
        assert!(llms_txt.contains("CC-BY-SA-4.0"));
        assert!(llms_txt.contains("https://ekovoz.org/llms/felices/es.md"));

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_llms_excludes_draft_evangelios_while_preserving_felices() {
        let temp_dir = std::env::temp_dir().join("ekovoz_test_llms_draft_gate");
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).unwrap();

        let mk_work = |id: &str, title: &str, total_plates: usize, root: &str| WorkMetadata {
            id: id.to_string(),
            title: title.to_string(),
            total_plates,
            manifest: WorkManifest {
                work_id: id.to_string(),
                version: 1,
                class: "C".to_string(),
                profiles: vec!["foto".to_string()],
                papers: None,
                dict_id: None,
                granularity: None,
                pubkey: None,
                creator_commitment_hash: None,
                license: Some("CC-BY-SA-4.0".to_string()),
                translations: vec![TranslationGate { lang: "es".to_string(), approved: true }],
            },
            root_path: std::path::PathBuf::from(root),
        };
        let evangelios_draft = mk_work("evangelios", "Evangelios para Colorear", 52, "obras/evangelios");
        let felices_pub = mk_work("felices", "Los Felices del Señor Jesús", 27, "obras/felices");

        let mut langs = BTreeMap::new();
        langs.insert("es".to_string(), LanguagePack {
            code: "es".to_string(),
            slug: "es".to_string(),
            name: "Español".to_string(),
            autonym: "Español".to_string(),
            direction: "ltr".to_string(),
            script: "latin".to_string(),
            font_family: "EB Garamond".to_string(),
            line_height_scale: 1.0,
            font_size_scale: 1.0,
            locale: "es_ES".to_string(),
            approved: true,
        });

        generate_llms_artifacts(&[evangelios_draft, felices_pub], &langs, &temp_dir)
            .expect("Debe generar artefactos LLMS filtrando borradores");

        let llms_txt = fs::read_to_string(temp_dir.join("llms.txt")).unwrap();
        let llms_full = fs::read_to_string(temp_dir.join("llms-full.txt")).unwrap();
        assert!(!llms_txt.contains("llms/evangelios"), "R11 draft gate: draft evangelios must not appear in llms.txt");
        assert!(!llms_full.contains("[evangelios:"), "R11 draft gate: draft evangelios must not appear in llms-full.txt");
        assert!(llms_txt.contains("https://ekovoz.org/llms/felices/es.md"));
        assert!(!temp_dir.join("llms/evangelios").exists());

        let _ = fs::remove_dir_all(&temp_dir);
    }
}
