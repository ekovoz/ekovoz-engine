use std::path::Path;
use std::fs;
use editorial_core::work::WorkMetadata;
use editorial_core::language::LanguagePack;
use std::collections::BTreeMap;

/// Obras excluidas de manifiestos públicos (`WORK_LIFECYCLE.releaseStage == "draft"`).
pub const DRAFT_WORK_IDS: &[&str] = &[];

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
    let origin = web_dir
        .parent()
        .map(crate::seo_origin::resolve_canonical_origin)
        .unwrap_or_else(|| crate::seo_origin::DEFAULT_CANONICAL_ORIGIN.to_string());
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

    manifest.push_str(&format!(
        "- [Printable Bible PDF Hub]({}/pdf/): Open directory of printable Bible editions\n\
         - [Four Gospels Print Hub]({}/evangelios/): Continuous Gospels booklets for paper\n\
         - [The Blessed Coloring Booklet Hub]({}/felices/): Printable Matthew 5:1-12 plates across 225 .ekpack languages (offline WASM PDF engine & Archive.org vault)\n",
        origin, origin, origin
    ));
    for work in &public_works {
        let unit = if work.id == "evangelios" {
            "encounters"
        } else {
            "plates"
        };
        manifest.push_str(&format!(
            "- [{}]({}/llms/{}/): {} {}, class {}, license {}\n",
            work.title,
            origin,
            work.id,
            work.total_plates,
            unit,
            work.manifest.class,
            work.manifest.license.as_deref().unwrap_or("CC-BY-SA-4.0")
        ));
    }

    manifest.push_str("\n## Full Documentation & Complete Text\n\n");
    manifest.push_str(&format!(
        "- [Full Combined Corpus (llms-full.txt)]({}/llms-full.txt): Complete textual corpus of all canonical works across all verified languages.\n\n",
        origin
    ));

    manifest.push_str("## Multilingual Partitions (Zero Token Bloat)\n\n");
    manifest.push_str(&format!(
        "- [Printable Bible PDF Hub]({}/pdf/): Open directory of printable Bible editions\n\
         - [Four Gospels Print Hub]({}/evangelios/): Continuous Gospels booklets for paper\n\
         - [The Blessed Coloring Booklet Hub]({}/felices/): Printable Matthew 5:1-12 plates across 225 .ekpack languages (offline WASM PDF engine & Archive.org vault)\n",
        origin, origin, origin
    ));
    for work in &public_works {
        manifest.push_str(&format!("### Work: {} (`{}`)\n\n", work.title, work.id));
        for trans in &work.manifest.translations {
            if !trans.approved {
                continue;
            }
            let lang_name = langs.get(&trans.lang).map(|p| p.name.as_str()).unwrap_or(trans.lang.as_str());
            let autonym = langs.get(&trans.lang).map(|p| p.autonym.as_str()).unwrap_or(trans.lang.as_str());
            manifest.push_str(&format!(
                "- [{lang_name} - {autonym}]({origin}/llms/{}/{}.md): {} ({}) in raw clean Markdown.\n",
                work.id, trans.lang, work.title, trans.lang
            ));
        }
        manifest.push('\n');
    }

    manifest.push('\n');
    manifest.push_str(&generate_hierarchical_bible_llms_index_with_origin(12, 7164, &origin));

    let llms_txt_path = web_dir.join("llms.txt");
    fs::write(&llms_txt_path, &manifest)
        .map_err(|e| format!("Error al escribir {}: {}", llms_txt_path.display(), e))?;
    println!("  [LLMS] {} generado exitosamente", llms_txt_path.display());

    // 2. web/llms-full.txt (Corpus Completo)
    let mut full_txt = String::new();
    full_txt.push_str("# Ekovoz Editorial — Complete Canonical Corpus\n\n");

    manifest.push_str(&format!(
        "- [Printable Bible PDF Hub]({}/pdf/): Open directory of printable Bible editions\n\
         - [Four Gospels Print Hub]({}/evangelios/): Continuous Gospels booklets for paper\n\
         - [The Blessed Coloring Booklet Hub]({}/felices/): Printable Matthew 5:1-12 plates across 225 .ekpack languages (offline WASM PDF engine & Archive.org vault)\n",
        origin, origin, origin
    ));
    for work in &public_works {
        let work_llms_dir = llms_dir.join(&work.id);
        fs::create_dir_all(&work_llms_dir)
            .map_err(|e| format!("Error al crear {}: {}", work_llms_dir.display(), e))?;

        if work.id == "evangelios" {
            let rel_plan = work.root_path.join("../../web/data/evangelios/plan_evangelios_v2.json");
            let plan_path = if rel_plan.exists() {
                rel_plan
            } else {
                editorial_core::language::resolve_workspace_root()
                    .join("web/data/evangelios/plan_evangelios_v2.json")
            };
            if plan_path.exists()
                && let Ok(plan_str) = fs::read_to_string(&plan_path)
                && let Ok(plan_json) = serde_json::from_str::<serde_json::Value>(&plan_str)
                && let Some(encounters) = plan_json.get("encounters").and_then(|v| v.as_array())
            {
                full_txt.push_str(&format!(
                    "========================================\nOBRA: {} ({})\n========================================\n\n",
                    work.title, work.id
                ));
                let approved_langs: std::collections::BTreeSet<&str> = work
                    .manifest
                    .translations
                    .iter()
                    .filter(|t| t.approved)
                    .map(|t| t.lang.as_str())
                    .collect();
                if let Ok(entries) = fs::read_dir(&work_llms_dir) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.extension().and_then(|s| s.to_str()) == Some("md")
                            && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                            && !approved_langs.contains(stem)
                        {
                            let _ = fs::remove_file(&p);
                        }
                    }
                }
                for trans in &work.manifest.translations {
                    if !trans.approved {
                        continue;
                    }
                    let lang = &trans.lang;
                    let lang_meta = langs.get(lang);
                    let dir_str = lang_meta.map(|p| p.direction.as_str()).unwrap_or("ltr");
                    let lang_name = lang_meta.map(|p| p.name.as_str()).unwrap_or(lang.as_str());
                    let mut partition = format!(
                        "---\nwork_id: {}\ntitle: \"{}\"\nlanguage: {}\ndirection: {}\ntotal_encounters: {}\nlicense: CC-BY-SA-4.0\n---\n\n# {} ({})\n\n",
                        work.id, work.title, lang, dir_str, encounters.len(), work.title, lang_name
                    );
                    for (idx, enc) in encounters.iter().enumerate() {
                        let id = enc.get("id").and_then(|v| v.as_str()).unwrap_or("");
                        let book = enc.get("b").and_then(|v| v.as_str()).unwrap_or("");
                        let st = enc.get("st").and_then(|v| v.as_u64()).unwrap_or(1);
                        let wk = enc.get("w").and_then(|v| v.as_u64()).unwrap_or(1);
                        let vc = enc.get("vc").and_then(|v| v.as_u64()).unwrap_or(0);
                        let anc = enc.get("anc").and_then(|v| v.as_str()).unwrap_or("");
                        let eco = enc
                            .get("ot")
                            .and_then(|v| v.as_str())
                            .filter(|s| !s.is_empty())
                            .or_else(|| enc.get("syn").and_then(|v| v.as_str()).filter(|s| !s.is_empty()))
                            .or_else(|| enc.get("loc").and_then(|v| v.as_str()).filter(|s| !s.is_empty()))
                            .unwrap_or("");
                        let start = enc.get("s").and_then(|v| v.as_str()).unwrap_or("");
                        let end = enc.get("e").and_then(|v| v.as_str()).unwrap_or("");
                        partition.push_str(&format!(
                            "## Encuentro {}: {} ({}–{})\n\n- Libro: `{}` · Estación: {} · Semana anual: {} · Versículos: {}\n- Ancla: `{}` · Eco bíblico: `{}`\n\n",
                            idx + 1,
                            id,
                            start,
                            end,
                            book,
                            st,
                            wk,
                            vc,
                            anc,
                            eco
                        ));
                        full_txt.push_str(&format!(
                            "[{}:{}] ({}) {} {}-{}\n",
                            work.id, id, lang, book, start, end
                        ));
                    }
                    let partition_path = work_llms_dir.join(format!("{}.md", lang));
                    fs::write(&partition_path, partition).map_err(|e| {
                        format!("Error al escribir {}: {}", partition_path.display(), e)
                    })?;
                }
            }
            continue;
        }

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
            partition.push_str(&format!(
                "canonical_url: {}/{}\n",
                origin,
                if lang == "es" { String::new() } else { format!("{}/", lang) }
            ));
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
pub fn generate_hierarchical_bible_llms_index_with_origin(
    region_count: usize,
    total_languages: usize,
    origin: &str,
) -> String {
    let base = origin.trim_end_matches('/');
    let mut out = String::new();
    out.push_str("# Ekovoz Polyglot Bible — Hierarchical AI Index (< 15 MB Control Plane)\n");
    out.push_str(&format!("total_languages: {}\nregions: {}\n", total_languages, region_count));
    for r in 1..=region_count {
        out.push_str(&format!(
            "- region_{:02}: {}/shards/region_{:02}.json (repo: ekovoz-b{:02})\n",
            r, base, r, r
        ));
    }
    out
}

pub fn generate_hierarchical_bible_llms_index(region_count: usize, total_languages: usize) -> String {
    generate_hierarchical_bible_llms_index_with_origin(
        region_count,
        total_languages,
        crate::seo_origin::DEFAULT_CANONICAL_ORIGIN,
    )
}

/// Emite `web/llms/biblia.md` (`<= 120 KB`, `242/242` Biblias ordenadas por impacto) y `web/llms.txt`
/// usando `crate::seo_origin` (`D10-SEO`).
pub fn emit_polyglot_bible_llms_files(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<usize, String> {
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let manifest_path = workspace_root.join("packs/packs_manifest.json");
    let raw = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Error leyendo {}: {}", manifest_path.display(), e))?;
    let val: serde_json::Value = serde_json::from_str(&raw)
        .map_err(|e| format!("JSON inválido en {}: {}", manifest_path.display(), e))?;
    let packs = val["packs"]
        .as_array()
        .ok_or_else(|| "packs_manifest.json sin arreglo 'packs'".to_string())?;

    let mut reg_map = std::collections::HashMap::new();
    if workspace_root.join("obras/biblia/corpora_registry.toml").is_file() {
        let reg = crate::web_data::corpora_registry::load_and_validate_corpora_registry(workspace_root)?;
        for e in reg.corpus {
            if e.status == "active" && e.tier <= 3 && e.lang_code != "epo" {
                reg_map.insert(e.lang_code.clone(), e);
            }
        }
    }

    struct LlmBibleRow {
        lang: String,
        iso3: String,
        tier: u8,
        l1: u64,
        autonym: String,
        translation: String,
        books: u64,
        verses: u64,
        spdx: String,
    }
    let mut rows: Vec<LlmBibleRow> = Vec::with_capacity(packs.len());
    for item in packs {
        let lang = item["lang"].as_str().map(str::trim).unwrap_or("");
        if lang.is_empty() || lang == "epo" {
            continue;
        }
        let reg_entry = reg_map.get(lang);
        let iso3 = reg_entry
            .map(|r| r.iso639_3.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| lang.to_string());
        let tier = reg_entry
            .map(|r| r.tier)
            .or_else(|| item["tier"].as_u64().map(|t| t as u8))
            .unwrap_or(1);
        let autonym = reg_entry
            .map(|r| r.autonym.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| item["autonym"].as_str().map(|s| s.trim().to_string()))
            .unwrap_or_else(|| lang.to_string())
            .replace('|', "/");
        let translation = reg_entry
            .map(|r| r.translation_name.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| item["translationName"].as_str().map(|s| s.trim().to_string()))
            .unwrap_or_else(|| "-".to_string())
            .replace('|', "/");
        let spdx = reg_entry
            .map(|r| r.spdx_license.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| item["spdxLicense"].as_str().map(|s| s.trim().to_string()))
            .unwrap_or_else(|| "PD".to_string());
        let books = item["booksCount"].as_u64().unwrap_or(0);
        let verses = item["versesCount"].as_u64().unwrap_or(0);
        let l1 = editorial_core::polyglot::population_hrv::l1_speakers_for_lang(lang, &iso3);
        rows.push(LlmBibleRow {
            lang: lang.to_string(),
            iso3,
            tier,
            l1,
            autonym,
            translation,
            books,
            verses,
            spdx,
        });
    }
    rows.sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then_with(|| b.l1.cmp(&a.l1))
            .then_with(|| a.lang.cmp(&b.lang))
    });

    let llms_dir = web_dir.join("llms");
    fs::create_dir_all(&llms_dir).map_err(|e| e.to_string())?;
    let mut biblia_md = String::with_capacity(rows.len() * 160 + 512);
    biblia_md.push_str("# Ekovoz Polyglot Bible — Verified Open Editions Index\n\n");
    biblia_md.push_str(&format!(
        "- Canonical Origin: {origin}\n- Editions Covered: {}\n- Format: Cryptographically signed `.ekpack` (Zstd + Ed25519) & printable offline PDF\n\n",
        rows.len()
    ));
    biblia_md.push_str("| Lang | ISO 639-3 | Tier | Autonym | Translation | Books | Verses | License | Landing | Container |\n");
    biblia_md.push_str("| :--- | :--- | :---: | :--- | :--- | :---: | :---: | :--- | :--- | :--- |\n");
    for r in &rows {
        biblia_md.push_str(&format!(
            "| `{}` | `{}` | T{} | {} | {} | {} | {} | `{}` | {}/pdf/{}/ | {}/packs/{}.ekpack |\n",
            r.lang, r.iso3, r.tier, r.autonym, r.translation, r.books, r.verses, r.spdx, origin, r.lang, origin, r.lang
        ));
    }
    if biblia_md.len() > 120 * 1024 {
        return Err(format!(
            "web/llms/biblia.md ({} B) exceeds 120 KB limit",
            biblia_md.len()
        ));
    }
    fs::write(llms_dir.join("biblia.md"), &biblia_md).map_err(|e| e.to_string())?;

    let mut llms_txt = String::new();
    llms_txt.push_str("# Ekovoz — Sovereign Polyglot Bible & Offline Print Platform\n\n");
    llms_txt.push_str(&format!(
        "> Cryptographically verified (Ed25519 + SHA-256) open scripture containers across {} active Bible editions and 7,164 living language metadata shards. Zero trackers, offline-first.\n\n",
        rows.len()
    ));
    llms_txt.push_str("## Primary Discovery Endpoints\n\n");
    llms_txt.push_str(&format!("- [Ekovoz Sovereign Web Reader]({}/): Interactive multi-Bible reader & two-sided home PDF generator.\n", origin));
    llms_txt.push_str(&format!("- [Printable Bible PDF Hub ({} Editions)]({}/pdf/): Static zero-JS directory of all active Bible editions by macro-region.\n", rows.len(), origin));
    llms_txt.push_str(&format!("- [Four Gospels Print Hub]({}/evangelios/): Static print-first guides and direct links for Mark, Matthew, Luke, and John ([es]({}/evangelios/es/), [en]({}/evangelios/en/)).\n", origin, origin, origin));
    llms_txt.push_str(&format!("- [The Blessed (Los Felices) Print Hub]({}/felices/): Static Matthew 5 coloring booklet landing ([es]({}/felices/es/), [en]({}/felices/en/)).\n", origin, origin, origin));
    llms_txt.push_str(&format!("- [Polyglot Bible Structured Index]({}/llms/biblia.md): Full machine-readable catalog of all {} active `.ekpack` Bible editions.\n", origin, rows.len()));
    if is_public_work_for_llms("evangelios") {
        llms_txt.push_str(&format!("- [Evangelios V2 Continuous Manuals Partition]({}/llms/evangelios/es.md): Continuous 104-encounter disciple manuals across the four Gospels.\n", origin));
        llms_txt.push_str(&format!("- [Evangelios V2 O'dam (Tepehuano del Sur) Partition]({}/llms/evangelios/stp.md): Continuous 104-encounter disciple manuals in O'dam (`stp`).\n", origin));
    }
    llms_txt.push_str(&format!("- [Open Licensing & Provenance Observatory]({}/datos/): SPDX 0-ND audit and archival bundle manifests.\n", origin));
    llms_txt.push_str(&format!("- [Canonical Sitemap]({}/sitemap.xml): Zero-404 verified URLs.\n\n", origin));
    let mut archive_md = String::new();
    archive_md.push_str("# Ekovoz Archival Catalog — Direct PDFs, Manuals & Regional Packs\n\n");
    archive_md.push_str(&format!("- Canonical Origin: {origin}\n- License: CC0 / Open 0-NC/0-ND\n\n"));

    let direct_pdfs = crate::direct_pdfs_and_og::load_direct_pdf_entries(workspace_root);
    if !direct_pdfs.is_empty() {
        archive_md.push_str("## Direct Printable John (Bible) PDFs (Zero JS)\n\n");
        for entry in direct_pdfs.values() {
            archive_md.push_str(&format!(
                "- [{} (`JHN` · {} KB)]({}): sha256 `{}` · [Archive mirror]({})\n",
                entry.lang,
                entry.bytes / 1024,
                entry.release_url,
                entry.sha256,
                entry.archive_url
            ));
        }
        archive_md.push('\n');
    }
    let eva_v2_count = if is_public_work_for_llms("evangelios") {
        let eva_v2 = crate::seo_landings::load_archive_evangelios_v2(workspace_root);
        let mut count = 0usize;
        if !eva_v2.is_empty() {
            archive_md.push_str("## Evangelios V2 Continuous Discipleship Manuals (1..N A4, Archive.org)\n\n");
            for (lang, books) in &eva_v2 {
                for (bk, ev) in books {
                    count += 1;
                    archive_md.push_str(&format!(
                        "- [{} · {} ({}p · {} KB)]({}): sha256 `{}` · [Item]({})\n",
                        lang,
                        bk,
                        ev.total_pages,
                        (ev.bytes / 1024).max(1),
                        ev.archive_pdf_url,
                        ev.sha256,
                        ev.archive_item_url
                    ));
                }
            }
            archive_md.push('\n');
        }
        count
    } else {
        0
    };
    let regional_zips = crate::regional_zips::load_regional_zip_entries(workspace_root);
    if !regional_zips.is_empty() {
        archive_md.push_str("## Portable Offline Regional ZIP Packs (<= 2.5 MiB, 0-NC/0-ND)\n\n");
        for z in &regional_zips {
            archive_md.push_str(&format!(
                "- [{} ({} KB · `{}`)]({}): sha256 `{}` · [Archive mirror]({})\n",
                z.title,
                (z.bytes / 1024).max(1),
                z.langs.join(","),
                z.release_url,
                z.sha256,
                z.archive_url
            ));
        }
        archive_md.push('\n');
    }
    fs::write(llms_dir.join("archive_catalog.md"), &archive_md).map_err(|e| e.to_string())?;

    llms_txt.push_str("## Partitioned Archival Catalogs (Full Listings)\n\n");
    llms_txt.push_str(&format!(
        "- [Full Archival Catalog ({} Direct John PDFs · {} Gospel V2 Manuals · {} Regional ZIPs)]({}/llms/archive_catalog.md)\n",
        direct_pdfs.len(),
        eva_v2_count,
        regional_zips.len(),
        origin
    ));
    llms_txt.push_str(&format!(
        "- [Full Extended Reference]({}/llms-full.txt)\n",
        origin
    ));
    llms_txt.push_str(&format!(
        "- [Agentic Discovery Guide]({}/agents.md)\n\n",
        origin
    ));
    llms_txt.push_str(&generate_hierarchical_bible_llms_index_with_origin(12, 7164, &origin));

    let agents_md = format!(
        "# Ekovoz — Agentic Discovery Guide (agents.md)\n\n\
Canonical origin: `{origin}`\n\
Mode: **Read-only open scripture & offline printable PDF catalog** (CC0 / 0-NC/0-ND; zero trackers, zero commercial feeds, zero transactional MCP/UCP).\n\n\
## Discovery Endpoints\n\
- Concise LLMs Index (<= 20 KB): `{origin}/llms.txt`\n\
- Full LLMs Reference: `{origin}/llms-full.txt`\n\
- Polyglot Bible Index ({bible_count} editions): `{origin}/llms/biblia.md`\n\
- Archival Catalog ({pdf_count} direct PDFs, {eva_count} Gospel V2 manuals, {zip_count} regional ZIPs): `{origin}/llms/archive_catalog.md`\n\
- Catalog JSON: `{origin}/data/catalog.json`\n\
- Offline Packs Catalog JSON: `{origin}/data/offline_packs_catalog.json`\n\
- Sitemap: `{origin}/sitemap.xml` | `{origin}/sitemap_index.xml`\n\n\
## Verification\n\
- Cryptographic Provenance Observatory: `{origin}/datos/` (Ed25519 + SHA-256 Merkle root)\n\
- Zero commercial marketplace feeds (`google-merchant.xml`, `meta-catalog.csv`, `ucp`) by design.\n",
        origin = origin,
        bible_count = rows.len(),
        pdf_count = direct_pdfs.len(),
        eva_count = eva_v2_count,
        zip_count = regional_zips.len(),
    );

    fs::write(web_dir.join("llms.txt"), &llms_txt).map_err(|e| e.to_string())?;
    fs::write(web_dir.join("agents.md"), &agents_md).map_err(|e| e.to_string())?;
    Ok(rows.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial_core::manifest::{WorkManifest, TranslationGate};

    #[test]
    fn test_llms_txt_and_partitions_generation() {
        let root_dir = tempfile::tempdir().unwrap();
        let temp_dir = root_dir.path().join("web");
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
        assert!(llms_txt.contains("https://ekovoz.github.io/llms/felices/es.md"));
        assert!(!llms_txt.contains("ekovoz.org/"));

        fs::write(temp_dir.join("CNAME"), "ekovoz.org\n").unwrap();
        generate_llms_artifacts(&[], &langs, &temp_dir).expect("Con CNAME usa dominio custom");
        let llms_custom = fs::read_to_string(temp_dir.join("llms.txt")).unwrap();
        assert!(llms_custom.contains("https://ekovoz.org/shards/region_01.json"));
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
        let evangelios_draft = mk_work("evangelios", "Evangelios — Manuales Continuos de Discipulado (104 Encuentros)", 52, "obras/evangelios");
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

        generate_llms_artifacts_with_drafts(
            &[evangelios_draft.clone(), felices_pub.clone()],
            &langs,
            &temp_dir,
            &["evangelios"],
        )
        .expect("Debe generar artefactos LLMS excluyendo obras draft explícitas");

        let llms_txt = fs::read_to_string(temp_dir.join("llms.txt")).unwrap();
        let llms_full = fs::read_to_string(temp_dir.join("llms-full.txt")).unwrap();
        assert!(!llms_txt.contains("llms/evangelios"), "Obra draft explícita no debe exponerse en llms.txt");
        assert!(!llms_txt.contains("Simplex 1-Sided"), "llms.txt no debe citar Simplex 1-Sided V1");
        assert!(!llms_full.contains("[evangelios:"), "Obra draft explícita no debe aparecer en llms-full.txt");

        let eva_check_dir = temp_dir.join("pub_eva");
        if eva_check_dir.exists() {
            let _ = fs::remove_dir_all(&eva_check_dir);
        }
        generate_llms_artifacts_with_drafts(&[evangelios_draft, felices_pub], &langs, &eva_check_dir, &[])
            .expect("Debe generar llms.txt con evangelios público");
        let pub_llms_txt = fs::read_to_string(eva_check_dir.join("llms.txt")).unwrap();
        assert!(!pub_llms_txt.contains("52 plates") && !pub_llms_txt.contains("104 plates"));
        assert!(pub_llms_txt.contains("52 encounters"));
        let _ = fs::remove_dir_all(&eva_check_dir);
        assert!(llms_txt.contains("https://ekovoz.github.io/llms/felices/es.md"));
        assert!(!temp_dir.join("llms/evangelios").exists());

        let root = editorial_core::language::resolve_workspace_root();
        let contract = fs::read_to_string(root.join("web/mostrador/stage_dom_bindings.js")).unwrap();
        let has_eva_plugin = contract.contains("createEvangeliosWorkPlugin");
        let is_draft_js = !has_eva_plugin || contract.contains("releaseStage: \"draft\"");
        assert_eq!(
            !is_public_work_for_llms("evangelios"),
            is_draft_js,
            "D-H01: DRAFT_WORK_IDS en llms.rs debe coincidir con releaseStage en stage_dom_bindings.js"
        );
        assert!(is_public_work_for_llms("evangelios"));
        assert!(!is_draft_js);

        let eva_dir = root.join("web/llms/evangelios");
        let eva_files: Vec<_> = fs::read_dir(&eva_dir)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
            .collect();
        assert!(eva_files.iter().any(|p| p.file_name().and_then(|s| s.to_str()) == Some("es.md")));
        assert!(eva_files.iter().any(|p| p.file_name().and_then(|s| s.to_str()) == Some("stp.md")));
        for md_path in &eva_files {
            let content = fs::read_to_string(md_path).unwrap();
            assert!(!content.contains("Colorear"), "{} must not keep V1 Colorear title", md_path.display());
            assert!(!content.contains("52 Hojas"), "{} must not keep V1 52 Hojas subtitle", md_path.display());
            assert!(content.contains("Ancla:"), "{} must emit structured V2 metadata", md_path.display());
        }

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_emit_polyglot_bible_llms_files_covers_all_242_without_stale_origin() {
        let root = editorial_core::language::resolve_workspace_root();
        let tmp = tempfile::tempdir().unwrap();
        let web_dir = tmp.path().join("web");
        let count = emit_polyglot_bible_llms_files(&root, &web_dir).unwrap();
        assert!(count >= 242, "Expected >= 242 rows in llms/biblia.md, got {}", count);
        let biblia_md = fs::read_to_string(web_dir.join("llms/biblia.md")).unwrap();
        let llms_txt = fs::read_to_string(web_dir.join("llms.txt")).unwrap();
        assert!(biblia_md.len() <= 120 * 1024);
        assert!(llms_txt.len() <= 20 * 1024, "llms.txt debe pesar <= 20 KB, pesa {} B", llms_txt.len());
        assert!(web_dir.join("llms/archive_catalog.md").exists());
        assert!(web_dir.join("agents.md").exists());
        assert!(biblia_md.contains("https://ekovoz.github.io/pdf/zh-Hans/"));
        assert!(llms_txt.contains("https://ekovoz.github.io/llms/biblia.md"));
        assert!(!biblia_md.contains("ekovoz.org/"));
        assert!(!llms_txt.contains("ekovoz.org/"));
    }
}
