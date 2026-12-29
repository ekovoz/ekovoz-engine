//! Sincronización incremental $O(\Delta)$ de manifiestos web, catálogo de packs, Merkle root
//! y reporte consolidado de cuarentenas (`SLICE-EKO-ESC-07`, `D4-ESC`, `D10-ESC`), sin recompilar PDFs (`< 3 s`).

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use editorial_core::pack::{EkpackSeekableContainer, EkpackVerificationPolicy};
use editorial_core::polyglot::fold_crdt_wal_and_build_master_census;
use editorial_core::web_shards::write_downloads_manifest_and_merkle_root;
use serde_json::{Value, json};

use crate::web_data::catalog_builder::{
    book_names_for_lang, build_catalog, build_downloads_manifest, is_core_web_book_names_lang,
    resolve_book_names_disk_path, web_lang_specs, write_json,
};
use crate::web_data::corpora_registry::{
    CorporaRegistryEntry, display_name_for_corpus, load_and_validate_corpora_registry,
};

pub fn classify_quarantine_lane(reason: &str) -> &'static str {
    let low = reason.to_ascii_lowercase();
    if low.contains("shannon bound") || low.contains("bytes >") || low.contains("max_bound") {
        "size_bound"
    } else if low.contains("uax24") || low.contains("bom") || low.contains("feff") {
        "hygiene"
    } else if low.contains("z-score") || low.contains("p2 ") || low.contains("family bounds") {
        "p2_variant"
    } else {
        "hard_fail"
    }
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ConsolidatedQuarantineEntry {
    pub lang_code: String,
    pub ebible_id: String,
    pub tier: u8,
    pub status: String,
    pub lane: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct ConsolidatedQuarantineReport {
    pub total_attempted: usize,
    pub active_succeeded: usize,
    pub archaic_hold_count: usize,
    pub quarantined_by_lane: BTreeMap<String, usize>,
    pub quarantined: Vec<ConsolidatedQuarantineEntry>,
}

/// Proyecta una versión delgada (~0.45 KB/pack, `-85%`) del manifiesto maestro para `web/data/offline_packs_catalog.json`
/// (`D3-HRV2`, patrón `danzuep/UsfmBible`): conserva los metadatos UI y routing `mount_base`, mueve `ed25519PublicKeyHex`
/// a nivel raíz y omite `signingMessage`, firmas repetidas y 6 alias redundantes (mantenidos en `packs/packs_manifest.json`).
pub fn project_slim_offline_packs_catalog(full_manifest: &Value) -> Value {
    let raw_packs = full_manifest
        .get("packs")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let root_pk = full_manifest
        .get("packs")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
        .and_then(|p| p.get("ed25519PublicKeyHex"))
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(editorial_core::pack::sovereign_ekpack_ed25519_public_key_hex);

    let slim_packs: Vec<Value> = raw_packs
        .iter()
        .map(|p| {
            let mut obj = serde_json::Map::new();
            for key in [
                "lang",
                "name",
                "autonym",
                "tier",
                "script",
                "booksCount",
                "versesCount",
                "bytes",
                "sha256",
                "mount_base",
                "spdxLicense",
                "ebibleId",
                "translationName",
                "publicationYear",
                "readingRegister",
                "sourceProvider",
            ] {
                if let Some(val) = p.get(key) {
                    obj.insert(key.to_string(), val.clone());
                }
            }
            if !obj.contains_key("mount_base") {
                obj.insert("mount_base".to_string(), json!("packs"));
            }
            Value::Object(obj)
        })
        .collect();

    json!({
        "schema": "ekovoz.offline_packs_catalog.v5",
        "decision": "D3-HRV2",
        "mountRepo": full_manifest.get("mountRepo").cloned().unwrap_or_else(|| json!("packs")),
        "pack_mounts": full_manifest.get("pack_mounts").cloned().unwrap_or_else(|| json!([])),
        "available_pack_langs": full_manifest.get("available_pack_langs").cloned().unwrap_or_else(|| json!([])),
        "matrixTier0Url": full_manifest.get("matrixTier0Url").cloned().unwrap_or_else(|| json!("data/packs/matrix_tier0.ekpack")),
        "matrixTier0Bytes": full_manifest.get("matrixTier0Bytes").cloned().unwrap_or_else(|| json!(0)),
        "ed25519PublicKeyHex": root_pk,
        "packs": slim_packs,
    })
}

/// Consolida el reporte real de cuarentenas y retenciones arcaicas desde `corpora_registry.toml`
/// para que `build-web-data` no sobrescriba con `quarantined: []` (`D10-ESC`).
pub fn write_consolidated_quarantine_report(
    workspace_root: &Path,
) -> Result<ConsolidatedQuarantineReport, String> {
    let reg = load_and_validate_corpora_registry(workspace_root)?;
    let mut rep = ConsolidatedQuarantineReport::default();

    for entry in &reg.corpus {
        match entry.status.as_str() {
            "active" => {
                if entry.tier >= 1 && !matches!(entry.lang_code.as_str(), "es" | "en" | "stp") {
                    rep.total_attempted += 1;
                    rep.active_succeeded += 1;
                }
            }
            "archaic_hold" => {
                rep.archaic_hold_count += 1;
            }
            "quarantined" => {
                rep.total_attempted += 1;
                let lane = classify_quarantine_lane(&entry.quarantine_reason).to_string();
                *rep.quarantined_by_lane.entry(lane.clone()).or_insert(0) += 1;
                rep.quarantined.push(ConsolidatedQuarantineEntry {
                    lang_code: entry.lang_code.clone(),
                    ebible_id: entry.ebible_id.clone(),
                    tier: entry.tier,
                    status: entry.status.clone(),
                    lane,
                    reason: entry.quarantine_reason.clone(),
                });
            }
            _ => {}
        }
    }

    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let val = serde_json::to_value(&rep).map_err(|e| e.to_string())?;
    write_json(&build_dir.join("quarantine_report.json"), &val)?;
    Ok(rep)
}

#[derive(Debug, Clone, Default)]
pub struct ManifestSyncReport {
    pub packs_synced: usize,
    pub manifest_entries: usize,
    pub quarantined_count: usize,
    pub pruned_orphan_packs: Vec<String>,
}

fn build_pack_entry_from_disk(
    entry: &CorporaRegistryEntry,
    pack_bytes: &[u8],
) -> Result<Value, String> {
    let (preamble, hdr, ev3) = EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(
        pack_bytes,
        EkpackVerificationPolicy::ProductionStrict,
    )?;
    let sha = crate::web_data::catalog_builder::sha256_hex(pack_bytes);
    let signing_msg = ev3.signing_message_ev3_hex(hdr.codec_id)?;
    let rebase_hex = format!("0x{:04X}", hdr.unicode_block_base);
    let sovereign_tier = match entry.tier {
        0 => "TIER_0_ORIGINAL_WITNESS",
        1 => "TIER_1_HUMAN_COMPLETE",
        2 => "TIER_2_NT_HUMAN",
        _ => "TIER_3_PORTION_LADDER",
    };
    let autonym = if entry.autonym.trim().is_empty() {
        display_name_for_corpus(&entry.lang_code, &entry.iso639_3)
    } else {
        entry.autonym.clone()
    };
    let route = crate::releases::resolve_ekpack_federation_route(
        &entry.lang_code,
        entry.macro_region_id as usize,
    );
    Ok(json!({
        "lang": entry.lang_code,
        "name": display_name_for_corpus(&entry.lang_code, &entry.iso639_3),
        "ebibleId": entry.ebible_id,
        "sourceProvider": entry.source_provider,
        "tier": entry.tier,
        "sovereignTier": sovereign_tier,
        "spdxLicense": entry.spdx_license,
        "spdxProofUrl": entry.spdx_proof_url,
        "copyrightNotice": entry.copyright_notice,
        "translationName": entry.translation_name,
        "publicationYear": entry.publication_year,
        "readingRegister": entry.reading_register,
        "autonym": autonym,
        "script": editorial_core::language::normalize_iso15924_script(&entry.script, &entry.lang_code),
        "booksCount": hdr.books.len(),
        "versesCount": hdr.books.iter().map(|b| b.verse_count as usize).sum::<usize>(),
        "file": format!("{}.ekpack", entry.lang_code),
        "url": format!("packs/{}.ekpack", entry.lang_code),
        "ekpackFile": format!("{}.ekpack", entry.lang_code),
        "ekpackUrl": format!("packs/{}.ekpack", entry.lang_code),
        "sameOriginShardUrl": format!("/packs/{}.ekpack", entry.lang_code),
        "remoteShardUrl": route.remote_url,
        "mountId": route.mount_id,
        "bytes": pack_bytes.len(),
        "ekpackBytes": pack_bytes.len(),
        "sha256": sha,
        "ekpackSha256": sha,
        "codec": "EKPACK_SEEKABLE_FSST_ZSTD",
        "codecId": hdr.codec_id,
        "versificationTradition": hdr.versification_tradition,
        "bookEpistemicTiers": hdr.book_epistemic_tiers,
        "bookEpistemicTiersLen": hdr.book_epistemic_tiers.len(),
        "scriptRebaseHex": rebase_hex,
        "frame0Offset": preamble.frame0_offset,
        "frame0ByteLen": preamble.frame0_byte_len,
        "contentDigestSha256": hdr.content_digest_sha256_hex,
        "signingMessage": signing_msg,
        "merkleRootSha256": hdr.merkle_root_sha256_hex,
        "metaZstdSha256": hdr.meta_zstd_sha256_hex,
        "ed25519PublicKeyHex": hdr.ed25519_public_key_hex,
        "ed25519SignatureHex": hdr.ed25519_signature_hex,
    }))
}

/// Proyecta una versión compacta y perezosa de `obras/biblia/campo/ooni_github_io_snapshot.json`
/// hacia `web/data/ooni_reachability_snapshot.json` (~2 KB) para hidratar `se_bridge_core.js`.
pub fn emit_ooni_reachability_snapshot_json(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<usize, String> {
    let src_path = workspace_root.join("obras/biblia/campo/ooni_github_io_snapshot.json");
    let raw = match fs::read_to_string(&src_path) {
        Ok(s) => s,
        Err(_) => return Ok(0),
    };
    let parsed: Value = serde_json::from_str(&raw).map_err(|e| format!("ooni snapshot JSON: {e}"))?;
    let mut countries = serde_json::Map::new();
    let mut blocked_countries: Vec<String> = Vec::new();
    if let Some(terrs) = parsed.get("territories").and_then(|v| v.as_object()) {
        let mut keys: Vec<&String> = terrs.keys().collect();
        keys.sort();
        for iso in keys {
            let t = &terrs[iso];
            let regime = t.get("regime").and_then(|v| v.as_str()).unwrap_or("R1");
            let status = t.get("status").and_then(|v| v.as_str()).unwrap_or("no_sample");
            let se_raw = t
                .get("scriptureearth_status")
                .and_then(|v| v.as_str())
                .unwrap_or("no_sample");
            let se_status = if se_raw == "blocked" { "blocked" } else { "ok" };
            if se_status == "blocked" || status == "blocked" {
                blocked_countries.push(iso.clone());
            }
            if regime != "R1" || se_status != "ok" || status != "ok" {
                countries.insert(
                    iso.clone(),
                    json!({
                        "regime": regime,
                        "status": status,
                        "se_status": se_status,
                    }),
                );
            }
        }
    }
    let out = json!({
        "schema_version": "1.0.0",
        "fetched_at": parsed.get("fetched_at").cloned().unwrap_or_else(|| json!("")),
        "territories_checked": parsed.get("territories_checked").cloned().unwrap_or_else(|| json!(0)),
        "status_counts": parsed.get("status_counts").cloned().unwrap_or_else(|| json!({})),
        "default_regime": "R1",
        "default_se_status": "ok",
        "blocked_countries": blocked_countries,
        "countries": countries,
    });
    let data_dir = web_dir.join("data");
    fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
    write_json(&data_dir.join("ooni_reachability_snapshot.json"), &out)?;
    Ok(out["countries"].as_object().map(|m| m.len()).unwrap_or(0))
}

/// Poda determinista de `.ekpack` huérfanos en `packs/` fuera del conjunto `active` (`D2-RC`).
pub fn prune_orphan_ekpacks(
    packs_dir: &Path,
    active_pack_set: &std::collections::HashSet<&str>,
) -> Vec<String> {
    let mut pruned: Vec<String> = Vec::new();
    if let Ok(entries) = fs::read_dir(packs_dir) {
        for dir_entry in entries.flatten() {
            let p = dir_entry.path();
            if p.is_file()
                && p.extension().and_then(|s| s.to_str()) == Some("ekpack")
                && let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                && stem != "matrix_tier0"
                && !active_pack_set.contains(stem)
                && fs::remove_file(&p).is_ok()
            {
                pruned.push(stem.to_string());
            }
        }
    }
    pruned.sort();
    pruned
}

/// Actualiza en $O(\Delta)$ (`< 3 s`, 0 PDFs) todos los manifiestos Same-Origin, Merkle root, censo
/// y reporte de cuarentenas tras `promote-queued` o `clean-debris` (`SLICE-EKO-ESC-07`, `D4-ESC`).
pub fn sync_web_manifests_only(workspace_root: &Path) -> Result<ManifestSyncReport, String> {
    let reg = load_and_validate_corpora_registry(workspace_root)?;
    let q_rep = write_consolidated_quarantine_report(workspace_root)?;

    let root_packs_manifest_path = workspace_root.join("packs/packs_manifest.json");
    let existing_manifest: Value = fs::read_to_string(&root_packs_manifest_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}));

    let mut existing_by_lang: HashMap<String, Value> = HashMap::new();
    if let Some(arr) = existing_manifest.get("packs").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(lang) = item.get("lang").and_then(|v| v.as_str()) {
                existing_by_lang.insert(lang.to_string(), item.clone());
            }
        }
    }

    let mut synced_packs: Vec<Value> = Vec::new();
    let packs_dir = workspace_root.join("packs");
    for entry in reg.corpus.iter().filter(|e| e.status == "active") {
        let pack_path = packs_dir.join(format!("{}.ekpack", entry.lang_code));
        if !pack_path.is_file() {
            continue;
        }
        let disk_bytes = fs::read(&pack_path)
            .map_err(|e| format!("Failed reading {}: {}", pack_path.display(), e))?;
        let disk_sha = crate::web_data::catalog_builder::sha256_hex(&disk_bytes);

        let item = if let Some(prev) = existing_by_lang.get(&entry.lang_code)
            && prev.get("sha256").and_then(|v| v.as_str()) == Some(disk_sha.as_str())
            && prev.get("bytes").and_then(|v| v.as_u64()) == Some(disk_bytes.len() as u64)
        {
            let mut updated = prev.clone();
            updated["name"] = json!(display_name_for_corpus(&entry.lang_code, &entry.iso639_3));
            updated["ebibleId"] = json!(entry.ebible_id);
            updated["tier"] = json!(entry.tier);
            updated["spdxLicense"] = json!(entry.spdx_license);
            updated["spdxProofUrl"] = json!(entry.spdx_proof_url);
            updated["copyrightNotice"] = json!(entry.copyright_notice);
            updated["translationName"] = json!(entry.translation_name);
            updated["publicationYear"] = json!(entry.publication_year);
            updated["readingRegister"] = json!(entry.reading_register);
            let raw_script = prev
                .get("script")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(entry.script.as_str());
            updated["script"] = json!(editorial_core::language::normalize_iso15924_script(
                raw_script,
                &entry.lang_code
            ));
            updated
        } else {
            build_pack_entry_from_disk(entry, &disk_bytes)?
        };
        synced_packs.push(item);
    }

    let region_by_lang: HashMap<String, u8> = reg
        .corpus
        .iter()
        .map(|e| (e.lang_code.clone(), e.macro_region_id))
        .collect();
    let partition_inputs: Vec<(String, u8, u64)> = synced_packs
        .iter()
        .filter_map(|p| {
            let lang = p.get("lang")?.as_str()?.to_string();
            let region = region_by_lang.get(&lang).copied().unwrap_or(1);
            let bytes = p.get("bytes").and_then(|v| v.as_u64()).unwrap_or(0);
            Some((lang, region, bytes))
        })
        .collect();
    let mount_base_map = crate::releases::resolve_mount_base_map(&partition_inputs);
    for p in &mut synced_packs {
        if let Some(lang) = p.get("lang").and_then(|v| v.as_str()).map(String::from)
            && let Some(mount_base) = mount_base_map.get(&lang)
        {
            p["mount_base"] = json!(mount_base);
            p["sameOriginShardUrl"] = json!(format!("/{}/{}.ekpack", mount_base, lang));
        }
    }

    let available_pack_langs: Vec<String> = synced_packs
        .iter()
        .filter_map(|p| p.get("lang").and_then(|v| v.as_str()).map(str::to_string))
        .collect();
    let active_pack_set: std::collections::HashSet<&str> =
        available_pack_langs.iter().map(String::as_str).collect();
    let pruned_orphan_packs = prune_orphan_ekpacks(&packs_dir, &active_pack_set);
    let matrix_bytes = existing_manifest
        .get("matrixTier0Bytes")
        .and_then(|v| v.as_u64())
        .or_else(|| {
            fs::metadata(workspace_root.join("web/data/packs/matrix_tier0.ekpack"))
                .ok()
                .map(|m| m.len())
        })
        .unwrap_or(0);

    let packs_manifest_json = json!({
        "schema": "ekovoz.packs_manifest.v4",
        "decision": "D1-V2H+D2-V2H",
        "mountRepo": "packs",
        "pack_mounts": [
            {
                "id": "same_origin_packs",
                "base_url": "packs",
                "origin_url": "https://ekovoz.github.io/packs",
                "priority": 1
            },
            {
                "id": "embedded_seeds",
                "base_url": "data/packs",
                "origin_url": "https://ekovoz.github.io/data/packs",
                "priority": 2
            }
        ],
        "available_pack_langs": available_pack_langs,
        "matrixTier0Url": "data/packs/matrix_tier0.ekpack",
        "matrixTier0Bytes": matrix_bytes,
        "packs": synced_packs,
    });

    write_json(&root_packs_manifest_path, &packs_manifest_json)?;
    let slim_catalog_json = project_slim_offline_packs_catalog(&packs_manifest_json);
    write_json(
        &workspace_root.join("web/data/offline_packs_catalog.json"),
        &slim_catalog_json,
    )?;
    let _ = fs::remove_file(workspace_root.join("web/data/packs/packs_manifest.json"));

    let specs = web_lang_specs();
    write_json(
        &workspace_root.join("web/data/catalog.json"),
        &build_catalog(&specs),
    )?;
    if let Ok(targets) = super::open_licensing_radar::write_open_licensing_targets(workspace_root) {
        let _ = targets;
    }
    let _ = fold_crdt_wal_and_build_master_census(workspace_root)?;

    let web_dir = workspace_root.join("web");
    let _ = crate::direct_pdfs_and_og::emit_distribution_mirrors_json(workspace_root, &web_dir)?;
    let _ = emit_ooni_reachability_snapshot_json(workspace_root, &web_dir)?;
    let _ = crate::seo_landings::emit_verified_pdf_landing_pages(
        workspace_root,
        &web_dir,
    )?;

    for lang in &available_pack_langs {
        let target_bn = resolve_book_names_disk_path(workspace_root, lang);
        if !target_bn.is_file() {
            let mut val = book_names_for_lang(lang);
            let usfm_titles_path = workspace_root
                .join("obras/biblia/build/usfm_book_names")
                .join(format!("{}.json", lang));
            if let Ok(raw) = fs::read_to_string(&usfm_titles_path)
                && let Ok(titles) = serde_json::from_str::<BTreeMap<String, String>>(&raw)
                && !titles.is_empty()
                && let Some(books) = val.get_mut("books").and_then(|v| v.as_array_mut())
            {
                for b in books {
                    if let Some(code) = b
                        .get("code")
                        .or_else(|| b.get("usfm"))
                        .and_then(|v| v.as_str())
                        && let Some(native_title) = titles.get(code).cloned()
                        && !native_title.trim().is_empty()
                    {
                        b["name"] = Value::String(native_title);
                    }
                }
                val["name_source"] = Value::String("usfm_toc2".to_string());
            }
            let _ = write_json(&target_bn, &val);
        }
    }
    if let Ok(entries) = fs::read_dir(workspace_root.join("packs/book_names")) {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Some(stem) = p.file_stem().and_then(|s| s.to_str())
                && (is_core_web_book_names_lang(stem)
                    || !available_pack_langs.iter().any(|l| l == stem))
            {
                let _ = fs::remove_file(&p);
            }
        }
    }

    let manifest = build_downloads_manifest(workspace_root, &specs)?;
    let manifest_entries = manifest.len();
    let manifest_bytes =
        serde_json::to_vec(&Value::Array(manifest)).map_err(|e| e.to_string())?;
    let _ = write_downloads_manifest_and_merkle_root(workspace_root, &manifest_bytes)?;
    let _ = crate::llms::emit_polyglot_bible_llms_files(workspace_root, &web_dir)?;
    let _ = crate::sitemap::generate_canonical_sitemap_from_disk(workspace_root, &web_dir)?;
    crate::dag_pipeline::refresh_dag_manifest_hashes_in_place(workspace_root)?;

    Ok(ManifestSyncReport {
        packs_synced: available_pack_langs.len(),
        manifest_entries,
        quarantined_count: q_rep.quarantined.len(),
        pruned_orphan_packs,
    })
}

/// Verifica en modo Fail-Collect invariantes de paridad entre `packs/packs_manifest.json`,
/// `web/data/offline_packs_catalog.json`, `web/data/catalog.json` y ausencia de debris en `web/data/packs/`.
#[cfg(test)]
pub(crate) fn audit_manifest_sync_parity_fail_collect(workspace_root: &Path) -> Result<(), String> {
    let mut errors: Vec<String> = Vec::new();
    let root_manifest_path = workspace_root.join("packs/packs_manifest.json");
    let slim_catalog_path = workspace_root.join("web/data/offline_packs_catalog.json");
    let catalog_path = workspace_root.join("web/data/catalog.json");

    let parse_json_file = |p: &Path, label: &str, errs: &mut Vec<String>| -> Option<Value> {
        match fs::read_to_string(p) {
            Err(e) => {
                errs.push(format!("Missing/unreadable {}: {}", label, e));
                None
            }
            Ok(raw) => match serde_json::from_str::<Value>(&raw) {
                Err(e) => {
                    errs.push(format!("Invalid JSON in {}: {}", label, e));
                    None
                }
                Ok(v) => Some(v),
            },
        }
    };

    let full_opt = parse_json_file(&root_manifest_path, "packs/packs_manifest.json", &mut errors);
    let slim_opt = parse_json_file(
        &slim_catalog_path,
        "web/data/offline_packs_catalog.json",
        &mut errors,
    );
    let _catalog_opt = parse_json_file(&catalog_path, "web/data/catalog.json", &mut errors);

    if let (Some(full), Some(slim)) = (full_opt, slim_opt) {
        let full_len = full.get("packs").and_then(|v| v.as_array()).map(|a| a.len());
        let slim_len = slim.get("packs").and_then(|v| v.as_array()).map(|a| a.len());
        match (full_len, slim_len) {
            (Some(fl), Some(sl)) if fl == 0 || sl == 0 => {
                errors.push(format!(
                    "Empty packs list in manifests (packs_manifest={}, offline_packs_catalog={})",
                    fl, sl
                ));
            }
            (Some(fl), Some(sl)) if fl != sl => {
                errors.push(format!(
                    "Pack count parity drift: packs_manifest.json has {} vs offline_packs_catalog.json {}",
                    fl, sl
                ));
            }
            (None, _) | (_, None) => {
                errors.push("Missing 'packs' array in packs_manifest.json or offline_packs_catalog.json".to_string());
            }
            _ => {}
        }
        let full_avail = full
            .get("available_pack_langs")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        let slim_avail = slim
            .get("available_pack_langs")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        if full_avail != slim_avail {
            errors.push(format!(
                "available_pack_langs count drift: packs_manifest={} vs offline_packs_catalog={}",
                full_avail, slim_avail
            ));
        }
    }

    let seed_packs = workspace_root.join("web/data/packs");
    if seed_packs.is_dir()
        && let Ok(entries) = fs::read_dir(&seed_packs)
    {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".eco.zst") || name == "es-1909.ekpack" || name == "packs_manifest.json" {
                errors.push(format!("Obsolete debris artifact in web/data/packs/: {}", name));
            }
        }
    }

    if !errors.is_empty() {
        return Err(format!(
            "Manifest sync Fail-Collect ({} defect(s)):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{classify_quarantine_lane, write_consolidated_quarantine_report};
    use std::fs;

    #[test]
    fn test_esc07_consolidated_quarantine_report_preserves_lanes_and_archaic_hold() {
        assert_eq!(
            classify_quarantine_lane("ARB-EKOVOZ-87 Shannon bound exceeded: 1170876 B"),
            "size_bound"
        );
        assert_eq!(
            classify_quarantine_lane("P3 UAX24 failure at GEN.50.26"),
            "hygiene"
        );
        assert_eq!(
            classify_quarantine_lane("P2 catastrophic entropic Z-score failure: z=-14.31"),
            "p2_variant"
        );
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join("obras/biblia")).unwrap();
        fs::write(
            root.join("obras/biblia/corpora_registry.toml"),
            r#"schema_version = "2.0.0"
[[corpus]]
lang_code="he"
iso639_3="heb"
ebible_id="wlc-delitzsch"
source_provider="local"
tier=0
ot_books=39
nt_books=27
expected_books=66
script="Hebr"
spdx_license="PD"
macro_region_id=6
entropy_class="SemiticAbjad"
versification_hint="org"
status="active"

[[corpus]]
lang_code="ces"
iso639_3="ces"
ebible_id="ces1613"
source_provider="ebible"
tier=1
ot_books=39
nt_books=27
expected_books=66
script="Latn"
spdx_license="PD"
macro_region_id=4
entropy_class="IndoEuropeanAlphabetic"
versification_hint="eng"
status="archaic_hold"

[[corpus]]
lang_code="tha"
iso639_3="tha"
ebible_id="thaKJV"
source_provider="ebible"
tier=1
ot_books=39
nt_books=27
expected_books=66
script="Thai"
spdx_license="PD"
macro_region_id=11
entropy_class="ScriptioContinuaCjk"
versification_hint="eng"
status="quarantined"
quarantine_reason="ARB-EKOVOZ-87 Shannon bound exceeded"
"#,
        )
        .unwrap();
        let rep = write_consolidated_quarantine_report(root).unwrap();
        assert_eq!(rep.archaic_hold_count, 1);
        assert_eq!(rep.quarantined.len(), 1);
        assert_eq!(rep.quarantined[0].lane, "size_bound");
        assert!(root.join("obras/biblia/build/quarantine_report.json").is_file());
    }

    #[test]
    fn test_hrv2_03_slim_offline_catalog_drops_signing_message_and_duplicate_keys() {
        let full = serde_json::json!({
            "schema": "ekovoz.packs_manifest.v4",
            "mountRepo": "packs",
            "pack_mounts": [{"id": "same_origin_packs", "base_url": "packs"}],
            "available_pack_langs": ["es", "mya"],
            "matrixTier0Url": "data/packs/matrix_tier0.ekpack",
            "matrixTier0Bytes": 12345,
            "packs": [
                {
                    "lang": "es",
                    "name": "Spanish (es)",
                    "autonym": "Español",
                    "tier": 1,
                    "script": "Latn",
                    "booksCount": 66,
                    "versesCount": 31102,
                    "bytes": 1150000,
                    "sha256": "a".repeat(64),
                    "mount_base": "packs",
                    "spdxLicense": "PD",
                    "ebibleId": "es-rv1909-sxxi",
                    "translationName": "RV1909 SXXI",
                    "publicationYear": "1909",
                    "readingRegister": "classic",
                    "sourceProvider": "local",
                    "file": "es.ekpack",
                    "url": "packs/es.ekpack",
                    "ekpackFile": "es.ekpack",
                    "ekpackUrl": "packs/es.ekpack",
                    "sameOriginShardUrl": "/packs/es.ekpack",
                    "ekpackBytes": 1150000,
                    "ekpackSha256": "a".repeat(64),
                    "signingMessage": "EV3_LONG_MESSAGE_".repeat(30),
                    "ed25519PublicKeyHex": "b".repeat(64),
                    "ed25519SignatureHex": "c".repeat(128)
                }
            ]
        });
        let slim = super::project_slim_offline_packs_catalog(&full);
        let serialized = serde_json::to_string(&slim).unwrap();
        assert!(!serialized.contains("signingMessage"));
        assert!(!serialized.contains("ekpackSha256"));
        assert!(!serialized.contains("ekpackUrl"));
        assert!(slim["ed25519PublicKeyHex"].as_str().is_some());
        let row = &slim["packs"][0];
        let row_bytes = serde_json::to_string(row).unwrap().len();
        assert!(row_bytes < 520, "La fila delgada debe pesar < 520 B, obtuvo {}", row_bytes);
        assert_eq!(row["mount_base"], "packs");
    }

    #[test]
    fn test_d2_rc_prune_orphan_ekpacks_preserves_active_and_matrix_tier0() {
        let dir = tempfile::tempdir().unwrap();
        let packs_dir = dir.path().join("packs");
        std::fs::create_dir_all(&packs_dir).unwrap();
        std::fs::write(packs_dir.join("es.ekpack"), b"ACTIVE").unwrap();
        std::fs::write(packs_dir.join("ghost_orphan.ekpack"), b"ORPHAN").unwrap();
        std::fs::write(packs_dir.join("matrix_tier0.ekpack"), b"MATRIX").unwrap();

        let active: std::collections::HashSet<&str> = ["es"].into_iter().collect();
        let pruned = super::prune_orphan_ekpacks(&packs_dir, &active);
        assert_eq!(pruned, vec!["ghost_orphan".to_string()]);
        assert!(packs_dir.join("es.ekpack").is_file());
        assert!(packs_dir.join("matrix_tier0.ekpack").is_file());
        assert!(!packs_dir.join("ghost_orphan.ekpack").exists());
    }

    #[test]
    fn test_hrv_eko_06_manifest_sync_fail_collect_reports_all_defects() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("packs")).unwrap();
        std::fs::create_dir_all(root.join("web/data/packs")).unwrap();
        std::fs::write(
            root.join("packs/packs_manifest.json"),
            r#"{"packs":[{"lang":"es"},{"lang":"en"}],"available_pack_langs":["es","en"]}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("web/data/offline_packs_catalog.json"),
            r#"{"packs":[{"lang":"es"}],"available_pack_langs":["es"]}"#,
        )
        .unwrap();
        std::fs::write(root.join("web/data/packs/es-1909.ekpack"), b"stale").unwrap();

        let err = super::audit_manifest_sync_parity_fail_collect(root)
            .expect_err("Fail-Collect must report all manifest sync defects");
        assert!(err.contains("web/data/catalog.json"));
        assert!(err.contains("Pack count parity drift"));
        assert!(err.contains("available_pack_langs count drift"));
        assert!(err.contains("es-1909.ekpack"));
    }
}
