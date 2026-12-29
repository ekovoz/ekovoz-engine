//! Ingesta determinista de Biblias humanas abiertas `eBible.org` (`USFM 3.0`), traza constructiva
//! de contenedores buscables `.ekpack` (`codec_id = 2`, Zstd-19 + `Frame 67` `RLZ` `es-1909`) y
//! materialización de `packs_manifest.json` (`SLICE-EKO-V2H-04` + `SLICE-EKO-V2H-07`, `D1-V2H / D2-V2H`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use editorial_core::web_shards::write_atomic;
use serde_json::{Value, json};

use super::catalog_builder::{sha256_hex, write_json};
pub use super::usfm_provider_fetch::{
    extract_usfm_book_titles_dir, load_or_fetch_open_usfm_spans_with_provider,
    provider_archive_urls,
};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub(crate) struct EkpackConstructiveTraceEntry {
    pub(crate) trace_key_sha256: String,
    pub(crate) pack_sha256: String,
    pub(crate) bytes: usize,
    #[serde(default)]
    pub(crate) verses_count: usize,
}

pub(crate) fn fast_source_fingerprint_for_ebible_entry(
    workspace_root: &Path,
    entry: &crate::web_data::corpora_registry::CorporaRegistryEntry,
    tier: u8,
    min_cached_books: usize,
) -> Result<Option<String>, String> {
    use sha2::{Digest, Sha256};

    let cache_dir = workspace_root
        .join(".cache/ekovoz/ebible_usfm")
        .join(&entry.lang_code);
    if !cache_dir.is_dir() {
        return Ok(None);
    }
    let mut usfm_meta: Vec<(String, u64, u128)> = fs::read_dir(&cache_dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_file()
                || !p
                    .extension()
                    .and_then(|s| s.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("usfm"))
            {
                return None;
            }
            let meta = fs::metadata(&p).ok()?;
            let modified_ns = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            Some((
                p.file_name()?.to_string_lossy().into_owned(),
                meta.len(),
                modified_ns,
            ))
        })
        .collect();
    if usfm_meta.len() < min_cached_books.max(1) {
        return Ok(None);
    }
    usfm_meta.sort();

    let mut hasher = Sha256::new();
    hasher.update(b"EKOVOZ_FAST_EBIBLE_PREPARSE_FP_V1:");
    hasher.update(entry.lang_code.as_bytes());
    hasher.update(b"|");
    hasher.update(entry.ebible_id.as_bytes());
    hasher.update(b"|");
    hasher.update(entry.spdx_license.as_bytes());
    hasher.update(b"|");
    hasher.update(entry.script.as_bytes());
    hasher.update(b"|");
    hasher.update(entry.entropy_class.as_bytes());
    hasher.update(b"|");
    hasher.update(&entry.expected_books.to_le_bytes());
    hasher.update([tier]);
    for codec_rel in [
        "crates/editorial-core/src/usfm.rs",
        "crates/editorial-core/src/pack/myte_fsst_core.rs",
        "crates/editorial-core/src/pack/ekpack_seekable.rs",
        "crates/editorial-core/src/versification_eng_org.rs",
        "crates/editorial-core/src/usfm_normalizer/versification_bicanonical.rs",
    ] {
        if let Ok(b) = fs::read(workspace_root.join(codec_rel)) {
            hasher.update(codec_rel.as_bytes());
            hasher.update(&b);
        }
    }
    for (name, len, mtime_ns) in usfm_meta {
        hasher.update(name.as_bytes());
        hasher.update(&len.to_le_bytes());
        hasher.update(&mtime_ns.to_le_bytes());
    }
    Ok(Some(format!("{:x}", hasher.finalize())))
}

/// Calcula la traza constructiva determinista `H(sorted_corpus_usfm || myte_fsst_core.rs || ekpack_seekable.rs || usfm.rs)`
/// (`Mokhov et al. ICFP 2018`, `D1-V2D` + `D1-V2H`).
/// Cualquier mutación de `1 byte` en el corpus USFM o en las constantes/implementación del códec invalida la caché al instante.
pub fn compute_ekpack_constructive_trace_key(
    workspace_root: &Path,
    lang_code: &str,
    include_es1909_rlz: bool,
) -> Result<String, String> {
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(b"EKOVOZ_CONSTRUCTIVE_TRACE_V2H:");
    hasher.update(lang_code.as_bytes());
    hasher.update(b"\0");

    for codec_rel in [
        "crates/editorial-core/src/pack/myte_fsst_core.rs",
        "crates/editorial-core/src/pack/ekpack_rlz_dict.rs",
        "crates/editorial-core/src/pack/ekpack_seekable.rs",
        "crates/editorial-core/src/pack/pax_v2_codec.rs",
    ] {
        let p = workspace_root.join(codec_rel);
        let bytes = fs::read(&p).map_err(|e| {
            format!(
                "Constructive trace missing codec source '{}': {e}",
                p.display()
            )
        })?;
        hasher.update(codec_rel.as_bytes());
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }

    for opt_rel in [
        "crates/editorial-core/src/usfm.rs",
        "crates/editorial-core/src/versification_eng_org.rs",
    ] {
        if let Ok(extra_bytes) = fs::read(workspace_root.join(opt_rel)) {
            hasher.update(opt_rel.as_bytes());
            hasher.update((extra_bytes.len() as u64).to_le_bytes());
            hasher.update(&extra_bytes);
        }
    }

    let hash_usfm_dir = |dir: &Path, tag: &str, h: &mut Sha256| -> Result<usize, String> {
        if !dir.is_dir() {
            h.update(tag.as_bytes());
            h.update(b":MISSING\0");
            return Ok(0);
        }
        let mut files: Vec<std::path::PathBuf> = fs::read_dir(dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .and_then(|x| x.to_str())
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("usfm"))
            })
            .collect();
        files.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
        h.update(tag.as_bytes());
        h.update((files.len() as u64).to_le_bytes());
        for f in &files {
            let fname = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let fbytes = fs::read(f).map_err(|e| e.to_string())?;
            h.update(fname.as_bytes());
            h.update((fbytes.len() as u64).to_le_bytes());
            h.update(&fbytes);
        }
        Ok(files.len())
    };

    let corpus_dir = workspace_root.join("obras/biblia/corpus").join(lang_code);
    let _ = hash_usfm_dir(&corpus_dir, &format!("corpus:{lang_code}"), &mut hasher)?;
    if include_es1909_rlz {
        let es1909_dir = workspace_root.join("obras/biblia/corpus/es-1909");
        let _ = hash_usfm_dir(&es1909_dir, "corpus:es-1909", &mut hasher)?;
    }

    Ok(format!("{:x}", hasher.finalize()))
}

/// Cotas estratificadas por familia tipológica (`D7-V2LAP`, `ARB-EKOVOZ-87`) desde la SSOT `bible_constants`.
pub use editorial_core::bible_constants::{extensive_max_ekpack_bytes, typological_max_ekpack_bytes};

/// Regenera canónicamente los contenedores `.ekpack` (`codec_id = 2`, Zstd-19, con `Frame 67`
/// `es-1909` incrustado dentro de `es.ekpack`), las `16` Biblias abiertas `eBible.org` en `packs/` y `matrix_tier0.ekpack`.
pub fn emit_canonical_ekpacks_and_matrix_tier0(
    workspace_root: &Path,
) -> Result<(Vec<Value>, usize), String> {
    editorial_core::usfm_normalizer::sanitize_stp_ot_and_grc_lxx_corpora_on_disk(workspace_root)?;
    let web_packs_dir = workspace_root.join("web/data/packs");
    let root_packs_dir = workspace_root.join("packs");
    let obras_packs_dir = workspace_root.join("obras/biblia/packs");
    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&web_packs_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&root_packs_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&obras_packs_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;

    let traces_path = build_dir.join("ekpack_constructive_traces.json");
    let mut trace_store: BTreeMap<String, EkpackConstructiveTraceEntry> =
        fs::read_to_string(&traces_path)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();

    for stale_dir in [&web_packs_dir, &obras_packs_dir, &root_packs_dir] {
        let _ = fs::remove_file(stale_dir.join("es-1909.ekpack"));
        if let Ok(rd) = fs::read_dir(stale_dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if let Some(name) = p.file_name().and_then(|s| s.to_str())
                    && (name.ends_with(".eco.zst") || name.ends_with(".delta.zst"))
                {
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }

    crate::releases::persist_unified_same_origin_packs_plan(workspace_root)?;

    let mut es1909_spans_lazy: Option<Vec<editorial_core::usfm::VerseSpan>> = None;
    let mut packs_manifest_entries = Vec::new();

    for (rank_idx, lang_code) in ["es", "en", "stp", "he", "grc"].iter().enumerate() {
        let route = crate::releases::resolve_ekpack_federation_route(lang_code, rank_idx * 128);
        let src_ekpack = obras_packs_dir.join(format!("{}.ekpack", lang_code));
        let dst_ekpack = web_packs_dir.join(format!("{}.ekpack", lang_code));
        if dst_ekpack.exists() {
            let _ = fs::remove_file(&dst_ekpack);
        }
        let mount_ekpack = root_packs_dir.join(format!("{}.ekpack", lang_code));
        let trace_key =
            compute_ekpack_constructive_trace_key(workspace_root, lang_code, *lang_code == "es")?;

        let cached_ek_bytes = trace_store.get(*lang_code).and_then(|cached| {
            if cached.trace_key_sha256 != trace_key || !src_ekpack.is_file() {
                return None;
            }
            let disk_bytes = fs::read(&src_ekpack).ok()?;
            if disk_bytes.len() != cached.bytes || sha256_hex(&disk_bytes) != cached.pack_sha256 {
                return None;
            }
            editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(
                &disk_bytes,
            )
            .ok()?;
            Some(disk_bytes)
        });

        let ek_bytes = if let Some(reused) = cached_ek_bytes {
            let matches = fs::read(&mount_ekpack)
                .ok()
                .is_some_and(|b| b.len() == reused.len() && b == reused);
            if !matches {
                write_atomic(&mount_ekpack, &reused)?;
            }
            reused
        } else {
            let books = editorial_core::usfm_normalizer::load_or_hydrate_language_usfm_corpus(
                workspace_root,
                lang_code,
            )?;
            let mut spans = editorial_core::usfm_normalizer::flatten_usfm_corpus_spans(&books);
            for sp in &mut spans {
                if crate::invariants::eight_locks::contains_parenthetical_crossref_leak(&sp.text) {
                    sp.text =
                        super::usfm_text_hygiene::sanitize_ebible_parenthetical_crossrefs(&sp.text);
                }
                if sp.text.contains('\\') {
                    return Err(format!(
                        "D1-V2H USFM backslash leak in seed {} {}",
                        lang_code,
                        sp.osis_id()
                    ));
                }
            }
            let opt_var = if *lang_code == "es" {
                if es1909_spans_lazy.is_none() {
                    es1909_spans_lazy = editorial_core::usfm_normalizer::parse_usfm_directory(
                        &workspace_root.join("obras/biblia/corpus/es-1909"),
                    )
                    .ok();
                }
                es1909_spans_lazy.as_deref().map(|s| ("es-1909", s))
            } else {
                None
            };
            let built =
                editorial_core::pack::EkpackSeekableContainer::build_canonical_production_ekpack(
                    lang_code,
                    &spans,
                    opt_var,
                    &src_ekpack,
                )?;
            write_atomic(&mount_ekpack, &built)?;
            built
        };

        let pack_sha = sha256_hex(&ek_bytes);
        trace_store.insert(
            (*lang_code).to_string(),
            EkpackConstructiveTraceEntry {
                trace_key_sha256: trace_key,
                pack_sha256: pack_sha.clone(),
                bytes: ek_bytes.len(),
                verses_count: if *lang_code == "stp" { 7_957 } else { 31_102 },
            },
        );

        let (preamble, hdr, ev3) =
            editorial_core::pack::EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(
                &ek_bytes,
                editorial_core::pack::EkpackVerificationPolicy::ProductionStrict,
            )?;
        let _wasm_ok = super::wasm_ekpack_gate::verify_ekpack_bytes_with_hdr(&ek_bytes, &hdr)?;
        let autonomous_end = hdr
            .books
            .last()
            .map(|b| (b.frame_byte_offset + b.frame_byte_len) as usize)
            .unwrap_or(ek_bytes.len());
        let seed_script = match *lang_code {
            "he" => "Hebr",
            "grc" => "Grek",
            _ => "Latn",
        };
        let seed_verses: usize = hdr.books.iter().map(|b| b.verse_count as usize).sum();
        let max_bound = extensive_max_ekpack_bytes(seed_verses, seed_script, hdr.intralang_rlz.is_some());
        if autonomous_end > max_bound || ek_bytes.len() > max_bound {
            return Err(format!(
                "ARB-EKOVOZ-87 Shannon bound exceeded for {}.ekpack: autonomous={} B, total={} B > {} B",
                lang_code,
                autonomous_end,
                ek_bytes.len(),
                max_bound
            ));
        }
        if *lang_code == "es" {
            let rlz_desc = hdr
                .intralang_rlz
                .as_ref()
                .ok_or_else(|| "es.ekpack missing Frame 67 es-1909 RLZ".to_string())?;
            if rlz_desc.frame_byte_len > 195_000 {
                return Err(format!(
                    "D4-A+ Frame 67 RLZ bound exceeded: {} B > 195,000 B",
                    rlz_desc.frame_byte_len
                ));
            }
        }
        let signing_msg = ev3.signing_message_ev3_hex(hdr.codec_id)?;
        let rebase_hex = format!("0x{:04X}", hdr.unicode_block_base);

        let autonym = crate::web_data::corpora_registry::display_name_for_corpus(
            lang_code,
            crate::web_data::corpora_registry::canonical_iso639_3(lang_code).as_str(),
        );
        let translation_name = match *lang_code {
            "es" => "Español Siglo XXI (Dual-Anchor)",
            "en" => "Berean Standard Bible (Contemporary)",
            "he" => "WLC + Delitzsch",
            "grc" => "LXX + SRGNT",
            "stp" => "O'dam Tepehuano",
            _ => *lang_code,
        };
        let pub_year: u16 = match *lang_code {
            "es" => 2026,
            "en" => 2023,
            "stp" => 2026,
            _ => 0,
        };
        let spdx_proof = match *lang_code {
            "es" | "he" | "grc" => "https://creativecommons.org/publicdomain/zero/1.0/",
            "en" => "https://ebible.org/engbsb/copr.htm",
            "stp" => "https://creativecommons.org/licenses/by/4.0/",
            _ => "https://ebible.org/",
        };
        let spdx_license = match *lang_code {
            "stp" => "CC-BY-4.0",
            _ => "PD",
        };
        let copyright_notice = match *lang_code {
            "he" => "Westminster Leningrad Codex & Delitzsch Hebrew NT (Public Domain)",
            "grc" => "Swete LXX / CATSS & Statistical Restoration Greek NT (Public Domain / CC BY 4.0)",
            "es" => "Reina-Valera 1909 (Public Domain) & Ekovoz Español Siglo XXI (CC0-1.0)",
            "en" => "Berean Standard Bible (Public Domain / CC0-1.0, berean.bible)",
            "stp" => "SIL International / Liga Bíblica O'dam Tepehuano del Sureste (CC BY 4.0)",
            _ => "",
        };
        packs_manifest_entries.push(json!({
            "lang": lang_code,
            "autonym": autonym,
            "translationName": translation_name,
            "publicationYear": pub_year,
            "readingRegister": "contemporary",
            "spdxLicense": spdx_license,
            "spdxProofUrl": spdx_proof,
            "copyrightNotice": copyright_notice,
            "file": format!("{}.ekpack", lang_code),
            "url": format!("packs/{}.ekpack", lang_code),
            "ekpackFile": format!("{}.ekpack", lang_code),
            "ekpackUrl": format!("packs/{}.ekpack", lang_code),
            "sameOriginShardUrl": format!("/packs/{}.ekpack", lang_code),
            "remoteShardUrl": route.remote_url,
            "mountId": route.mount_id,
            "bytes": ek_bytes.len(),
            "ekpackBytes": ek_bytes.len(),
            "sha256": pack_sha,
            "ekpackSha256": sha256_hex(&ek_bytes),
            "codec": "EKPACK_SEEKABLE_FSST_ZSTD",
            "codecId": hdr.codec_id,
            "versificationTradition": hdr.versification_tradition,
            "bookEpistemicTiers": hdr.book_epistemic_tiers,
            "bookEpistemicTiersLen": hdr.book_epistemic_tiers.len(),
            "scriptRebaseHex": rebase_hex,
            "frame0Offset": preamble.frame0_offset,
            "frame0ByteLen": preamble.frame0_byte_len,
            "diachronicVariants": hdr.diachronic_variants.iter().map(|v| v.variant_code.clone()).collect::<Vec<_>>(),
            "contentDigestSha256": hdr.content_digest_sha256_hex,
            "signingMessage": signing_msg,
            "merkleRootSha256": hdr.merkle_root_sha256_hex,
            "metaZstdSha256": hdr.meta_zstd_sha256_hex,
            "ed25519PublicKeyHex": hdr.ed25519_public_key_hex,
            "ed25519SignatureHex": hdr.ed25519_signature_hex,
        }));
    }

    let mut matrix_by_ref_lazy: Option<
        std::collections::HashMap<String, editorial_core::polyglot::MatrixRow14>,
    > = None;

    let corpora_reg =
        crate::web_data::corpora_registry::load_and_validate_corpora_registry(workspace_root)?;
    crate::web_data::corpora_registry::validate_production_active_attributions(&corpora_reg)?;
    let mut quarantine_report = crate::web_data::corpora_registry::QuarantineReport::default();

    for tier in [1u8, 2u8, 3u8] {
        let entries =
            crate::web_data::corpora_registry::active_ebible_entries_for_tier(&corpora_reg, tier);
        for (idx, entry) in entries.iter().enumerate() {
            quarantine_report.total_attempted += 1;
            match ingest_single_ebible_entry(
                workspace_root,
                &root_packs_dir,
                &mut matrix_by_ref_lazy,
                &mut trace_store,
                entry,
                tier,
                (tier as usize) * 100 + idx + 5,
            ) {
                Ok(manifest_entry) => {
                    quarantine_report.active_succeeded += 1;
                    packs_manifest_entries.push(manifest_entry);
                }
                Err(reason) => {
                    eprintln!(
                        "  [QUARANTINE Tier {}] '{}' ({}) isolated without aborting wave: {}",
                        tier, entry.lang_code, entry.ebible_id, reason
                    );
                    quarantine_report.quarantined.push(
                        crate::web_data::corpora_registry::QuarantineEntry {
                            lang_code: entry.lang_code.clone(),
                            ebible_id: entry.ebible_id.clone(),
                            tier,
                            reason,
                        },
                    );
                }
            }
        }
    }

    let _ = crate::web_data::manifest_sync::write_consolidated_quarantine_report(workspace_root);

    if let Ok(trace_json) = serde_json::to_value(&trace_store) {
        let _ = write_json(&traces_path, &trace_json);
    }

    let matrix_ekpack_path = web_packs_dir.join("matrix_tier0.ekpack");
    let matrix_report =
        editorial_core::web_shards::emit_matrix_tier0_ekpack(workspace_root, &matrix_ekpack_path)?;

    let region_by_lang: std::collections::HashMap<String, u8> = corpora_reg
        .corpus
        .iter()
        .map(|e| (e.lang_code.clone(), e.macro_region_id))
        .collect();
    let iso_by_lang: std::collections::HashMap<String, String> = corpora_reg
        .corpus
        .iter()
        .map(|e| (e.lang_code.clone(), e.iso639_3.clone()))
        .collect();
    let partition_inputs: Vec<(String, u8, u64)> = packs_manifest_entries
        .iter()
        .filter_map(|p| {
            let lang = p.get("lang")?.as_str()?.to_string();
            let region = region_by_lang.get(&lang).copied().unwrap_or(1);
            let bytes = p.get("bytes").and_then(|v| v.as_u64()).unwrap_or(0);
            Some((lang, region, bytes))
        })
        .collect();
    let mount_base_map = crate::releases::resolve_mount_base_map(&partition_inputs);
    for p in &mut packs_manifest_entries {
        if let Some(lang) = p.get("lang").and_then(|v| v.as_str()).map(String::from) {
            let iso3 = iso_by_lang.get(&lang).map(String::as_str).unwrap_or("");
            p["name"] = json!(crate::web_data::corpora_registry::display_name_for_corpus(
                &lang, iso3
            ));
            let raw_script = p.get("script").and_then(|v| v.as_str()).unwrap_or("");
            p["script"] = json!(editorial_core::language::normalize_iso15924_script(
                raw_script, &lang
            ));
            if let Some(mount_base) = mount_base_map.get(&lang) {
                p["mount_base"] = json!(mount_base);
                p["sameOriginShardUrl"] = json!(format!("/{}/{}.ekpack", mount_base, lang));
            }
        }
    }

    let available_pack_langs: Vec<String> = packs_manifest_entries
        .iter()
        .filter_map(|p| {
            p.get("lang")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
        })
        .collect();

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
        "matrixTier0Bytes": matrix_report.bytes_written,
        "packs": packs_manifest_entries,
    });
    let slim_catalog_json =
        crate::web_data::manifest_sync::project_slim_offline_packs_catalog(&packs_manifest_json);
    write_json(
        &workspace_root.join("web/data/offline_packs_catalog.json"),
        &slim_catalog_json,
    )?;
    let _ = fs::remove_file(web_packs_dir.join("packs_manifest.json"));
    if let Ok(dl_entries) =
        super::build_downloads_manifest(workspace_root, &super::web_lang_specs())
    {
        let _ = write_json(
            &workspace_root.join("web/downloads_manifest.json"),
            &Value::Array(dl_entries),
        );
    }

    editorial_core::web_shards::materialize_unified_same_origin_packs_mount(
        workspace_root,
        &root_packs_dir,
    )?;
    write_json(
        &root_packs_dir.join("packs_manifest.json"),
        &packs_manifest_json,
    )?;

    Ok((packs_manifest_entries, matrix_report.files_written))
}

fn ensure_matrix_by_ref_lazy<'a>(
    workspace_root: &Path,
    slot: &'a mut Option<std::collections::HashMap<String, editorial_core::polyglot::MatrixRow14>>,
) -> Result<&'a std::collections::HashMap<String, editorial_core::polyglot::MatrixRow14>, String> {
    if slot.is_none() {
        let matrix_seed_for_audit =
            editorial_core::original_matrix::ensure_and_unpack_31102_canonical_matrix_zst(
                workspace_root,
            )?;
        let mut map = std::collections::HashMap::with_capacity(31_102);
        for (_, _, rows) in &matrix_seed_for_audit.rows_by_book {
            for r in rows {
                map.insert(r.col01_verse_id.clone(), r.clone());
            }
        }
        *slot = Some(map);
    }
    Ok(slot.as_ref().expect("lazy matrix initialized"))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ingest_single_ebible_entry(
    workspace_root: &Path,
    root_packs_dir: &Path,
    matrix_by_ref_lazy: &mut Option<
        std::collections::HashMap<String, editorial_core::polyglot::MatrixRow14>,
    >,
    trace_store: &mut BTreeMap<String, EkpackConstructiveTraceEntry>,
    entry: &crate::web_data::corpora_registry::CorporaRegistryEntry,
    tier: u8,
    rank_offset: usize,
) -> Result<Value, String> {
    let lang_code = entry.lang_code.as_str();
    let ebible_id = entry.ebible_id.as_str();
    let route = crate::releases::resolve_ekpack_federation_route(lang_code, rank_offset);
    let min_cached_books: usize = match tier {
        1 => 66,
        2 => (entry.expected_books as usize).max(27),
        _ => 1,
    };
    let pack_path = root_packs_dir.join(format!("{}.ekpack", lang_code));
    let trace_key = format!("ebible:{}:{}:t{}", lang_code, ebible_id, tier);

    // O(Delta) Early-Cutoff Pre-Parse (SLICE-EKO-TIER-A05): evita parsear 66 USFM y evita cargar Matrix Tier 0 en hits exactos.
    let pre_fp =
        fast_source_fingerprint_for_ebible_entry(workspace_root, entry, tier, min_cached_books)?;
    if let (Some(fp), Some(cached)) = (&pre_fp, trace_store.get(lang_code))
        && cached.trace_key_sha256 == *fp
        && cached.verses_count > 0
        && pack_path.is_file()
        && let Ok(disk_bytes) = fs::read(&pack_path)
        && disk_bytes.len() == cached.bytes
        && sha256_hex(&disk_bytes) == cached.pack_sha256
        && let Ok((preamble, hdr, ev3)) =
            editorial_core::pack::EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(
                &disk_bytes,
                editorial_core::pack::EkpackVerificationPolicy::ProductionStrict,
            )
    {
        if !workspace_root
            .join(format!(
                "obras/biblia/build/usfm_book_names/{}.json",
                lang_code
            ))
            .is_file()
        {
            let _ = extract_usfm_book_titles_dir(workspace_root, lang_code);
        }
        let book_count = hdr.books.len();
        let signing_msg = ev3.signing_message_ev3_hex(hdr.codec_id)?;
        let rebase_hex = format!("0x{:04X}", hdr.unicode_block_base);
        let sovereign_tier = match tier {
            1 => "TIER_1_HUMAN_COMPLETE",
            2 => "TIER_2_NT_HUMAN",
            _ => "TIER_3_PORTION_LADDER",
        };
        let autonym = if entry.autonym.trim().is_empty() {
            crate::web_data::corpora_registry::display_name_for_corpus(lang_code, &entry.iso639_3)
        } else {
            entry.autonym.clone()
        };
        return Ok(json!({
            "lang": lang_code,
            "ebibleId": ebible_id,
            "sourceProvider": entry.source_provider,
            "tier": tier,
            "sovereignTier": sovereign_tier,
            "spdxLicense": entry.spdx_license,
            "spdxProofUrl": entry.spdx_proof_url,
            "copyrightNotice": entry.copyright_notice,
            "translationName": entry.translation_name,
            "publicationYear": entry.publication_year,
            "readingRegister": entry.reading_register,
            "autonym": autonym,
            "script": entry.script,
            "booksCount": book_count,
            "versesCount": cached.verses_count,
            "file": format!("{}.ekpack", lang_code),
            "url": format!("packs/{}.ekpack", lang_code),
            "ekpackFile": format!("{}.ekpack", lang_code),
            "ekpackUrl": format!("packs/{}.ekpack", lang_code),
            "sameOriginShardUrl": format!("/packs/{}.ekpack", lang_code),
            "remoteShardUrl": route.remote_url,
            "mountId": route.mount_id,
            "bytes": disk_bytes.len(),
            "ekpackBytes": disk_bytes.len(),
            "sha256": cached.pack_sha256,
            "ekpackSha256": cached.pack_sha256,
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
        }));
    }

    let (spans, corpus_trace_key) = load_or_fetch_open_usfm_spans_with_provider(
        workspace_root,
        lang_code,
        ebible_id,
        &entry.source_provider,
        min_cached_books,
    )?;
    let _ = extract_usfm_book_titles_dir(workspace_root, lang_code);

    for sp in &spans {
        if sp.text.contains('\\') || sp.text.contains("[UNMAPPED:") || sp.text.contains("wlc]") {
            return Err(format!(
                "Tier {} USFM/annotation leak in {} {}",
                tier,
                lang_code,
                sp.osis_id()
            ));
        }
    }

    let verse_pairs: Vec<(String, String)> = spans
        .iter()
        .map(|sp| (sp.osis_id(), sp.text.clone()))
        .collect();
    let empirical_script =
        crate::invariants::script_and_entropy_gates::resolve_empirical_script_for_corpus(
            entry.script.as_str(),
            &verse_pairs,
        );
    let _ = reconcile_registry_script_if_needed(
        workspace_root,
        lang_code,
        entry.script.as_str(),
        empirical_script,
    );
    let batch_summary = crate::invariants::audit_corpora_batch_with_registry_metadata(&[
        crate::invariants::RegistryAuditInput {
            lang_code,
            spdx_license: entry.spdx_license.as_str(),
            verses: &verse_pairs,
            expected_books: entry.expected_books as usize,
            entropy_class: entry.entropy_class.as_str(),
            script: empirical_script,
        },
    ]);
    if let Some(q) = batch_summary.quarantined.first() {
        return Err(q.reason.clone());
    }
    let matrix_by_ref_for_audit = ensure_matrix_by_ref_lazy(workspace_root, matrix_by_ref_lazy)?;
    let _ = crate::invariants::eight_locks::audit_usfm_corpus_verses_against_locks(
        matrix_by_ref_for_audit,
        lang_code,
        &verse_pairs,
    )?;

    if tier == 1 {
        let covered_verses: usize = spans
            .iter()
            .map(|sp| {
                (sp.verse_end
                    .max(sp.verse_start)
                    .saturating_sub(sp.verse_start)
                    + 1) as usize
            })
            .sum();
        if !(30_500..=31_300).contains(&covered_verses) {
            return Err(format!(
                "Tier 1 {} covered verses {} (spans={}) outside [30500, 31300]",
                lang_code,
                covered_verses,
                spans.len()
            ));
        }
        let (_na28, total_missing) =
            editorial_core::versification_eng_org::audit_critical_apparatus_omissions(&spans);
        if total_missing > 260 {
            return Err(format!(
                "Tier 1 {} missing {} verses > 260 apparatus bound",
                lang_code, total_missing
            ));
        }
    }

    let final_fp =
        fast_source_fingerprint_for_ebible_entry(workspace_root, entry, tier, min_cached_books)?
            .unwrap_or(corpus_trace_key);

    let cached_ek_bytes = trace_store.get(lang_code).and_then(|cached| {
        if cached.trace_key_sha256 != final_fp || !pack_path.is_file() {
            return None;
        }
        let disk_bytes = fs::read(&pack_path).ok()?;
        if disk_bytes.len() != cached.bytes || sha256_hex(&disk_bytes) != cached.pack_sha256 {
            return None;
        }
        editorial_core::pack::EkpackSeekableContainer::parse_header_and_verify_ed25519(&disk_bytes)
            .ok()?;
        Some(disk_bytes)
    });

    let ek_bytes = if let Some(reused) = cached_ek_bytes {
        reused
    } else {
        editorial_core::pack::EkpackSeekableContainer::build_canonical_production_ekpack(
            lang_code, &spans, None, &pack_path,
        )?
    };

    let pack_sha = sha256_hex(&ek_bytes);
    trace_store.insert(
        lang_code.to_string(),
        EkpackConstructiveTraceEntry {
            trace_key_sha256: final_fp,
            pack_sha256: pack_sha.clone(),
            bytes: ek_bytes.len(),
            verses_count: spans.len(),
        },
    );

    let (preamble, hdr, ev3) =
        editorial_core::pack::EkpackSeekableContainer::parse_header_ev3_and_verify_with_policy(
            &ek_bytes,
            editorial_core::pack::EkpackVerificationPolicy::ProductionStrict,
        )?;
    let _wasm_ok = super::wasm_ekpack_gate::verify_ekpack_bytes_with_hdr(&ek_bytes, &hdr)?;
    if hdr.content_digest_sha256_hex.len() != 64
        || hdr.merkle_root_sha256_hex.len() != 64
        || hdr.ed25519_signature_hex.len() != 128
    {
        return Err(format!(
            "{}.ekpack EV3 signature/hash metadata malformed ({})",
            lang_code, trace_key
        ));
    }

    let book_count = hdr.books.len();
    match tier {
        1 => {
            if book_count != 66 {
                return Err(format!(
                    "Tier 1 {} expected 66 books, got {}",
                    lang_code, book_count
                ));
            }
        }
        2 => {
            if !(27..=65).contains(&book_count) {
                return Err(format!(
                    "Tier 2 {} expected 27..=65 books, got {}",
                    lang_code, book_count
                ));
            }
        }
        _ => {
            if !(1..=65).contains(&book_count) {
                return Err(format!(
                    "Tier 3 {} expected 1..=65 books, got {}",
                    lang_code, book_count
                ));
            }
        }
    }

    let max_bound = editorial_core::bible_constants::extensive_max_ekpack_bytes_for_profile(
        spans.len(),
        empirical_script,
        &entry.entropy_class,
        false,
    );
    if ek_bytes.len() > max_bound {
        return Err(format!(
            "ARB-EKOVOZ-87 Shannon bound exceeded for {}.ekpack: {} B > {} B",
            lang_code,
            ek_bytes.len(),
            max_bound
        ));
    }

    let signing_msg = ev3.signing_message_ev3_hex(hdr.codec_id)?;
    let rebase_hex = format!("0x{:04X}", hdr.unicode_block_base);
    let sovereign_tier = match tier {
        1 => "TIER_1_HUMAN_COMPLETE",
        2 => "TIER_2_NT_HUMAN",
        _ => "TIER_3_PORTION_LADDER",
    };

    let autonym = if entry.autonym.trim().is_empty() {
        crate::web_data::corpora_registry::display_name_for_corpus(lang_code, &entry.iso639_3)
    } else {
        entry.autonym.clone()
    };
    Ok(json!({
        "lang": lang_code,
        "ebibleId": ebible_id,
        "sourceProvider": entry.source_provider,
        "tier": tier,
        "sovereignTier": sovereign_tier,
        "spdxLicense": entry.spdx_license,
        "spdxProofUrl": entry.spdx_proof_url,
        "copyrightNotice": entry.copyright_notice,
        "translationName": entry.translation_name,
        "publicationYear": entry.publication_year,
        "readingRegister": entry.reading_register,
        "autonym": autonym,
        "script": empirical_script,
        "booksCount": book_count,
        "versesCount": spans.len(),
        "file": format!("{}.ekpack", lang_code),
        "url": format!("packs/{}.ekpack", lang_code),
        "ekpackFile": format!("{}.ekpack", lang_code),
        "ekpackUrl": format!("packs/{}.ekpack", lang_code),
        "sameOriginShardUrl": format!("/packs/{}.ekpack", lang_code),
        "remoteShardUrl": route.remote_url,
        "mountId": route.mount_id,
        "bytes": ek_bytes.len(),
        "ekpackBytes": ek_bytes.len(),
        "sha256": pack_sha,
        "ekpackSha256": pack_sha,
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

/// Persiste el script ISO 15924 empírico en `obras/biblia/corpora_registry.toml` cuando el registro
/// declaraba `"Zzzz"`, `"Code for uncoded script"`, `"Latin"` sin normalizar o `"Latn"` erróneo (`SLICE-EKO-HRV2-09`).
pub fn reconcile_registry_script_if_needed(
    workspace_root: &Path,
    lang_code: &str,
    declared_script: &str,
    empirical_script: &str,
) -> Result<bool, String> {
    let decl_raw = declared_script.trim();
    let decl_norm = crate::invariants::typology_catalog::normalize_declared_iso15924_script(decl_raw)
        .unwrap_or("Zzzz");
    let needs_update = decl_raw.is_empty()
        || decl_norm == "Zzzz"
        || !decl_raw.eq(decl_norm)
        || (empirical_script != "Latn" && decl_norm == "Latn");
    if !needs_update || empirical_script.eq_ignore_ascii_case(decl_raw) {
        return Ok(false);
    }
    let reg_path = workspace_root.join("obras/biblia/corpora_registry.toml");
    if !reg_path.is_file() {
        return Ok(false);
    }
    let raw = fs::read_to_string(&reg_path).map_err(|e| format!("read corpora_registry: {e}"))?;
    let blocks: Vec<&str> = raw.split("[[corpus]]").collect();
    if blocks.len() < 2 {
        return Ok(false);
    }
    let mut out = String::with_capacity(raw.len() + 32);
    out.push_str(blocks[0]);
    let mut changed = false;
    for block in &blocks[1..] {
        out.push_str("[[corpus]]");
        let is_target = block.lines().any(|ln| {
            ln.trim().starts_with("lang_code")
                && ln
                    .split_once('=')
                    .is_some_and(|(_, v)| v.trim().trim_matches('"') == lang_code)
        });
        if !is_target {
            out.push_str(block);
            continue;
        }
        let mut saw_script = false;
        let mut rebuilt = String::with_capacity(block.len() + 32);
        for ln in block.lines() {
            let trimmed = ln.trim();
            if trimmed.starts_with("script")
                && !trimmed.starts_with("script_")
                && trimmed.contains('=')
            {
                rebuilt.push_str(&format!("script             = \"{}\"\n", empirical_script));
                saw_script = true;
                changed = true;
            } else {
                rebuilt.push_str(ln);
                rebuilt.push('\n');
            }
        }
        if !saw_script {
            rebuilt.push_str(&format!("script             = \"{}\"\n", empirical_script));
            changed = true;
        }
        out.push_str(&rebuilt);
    }
    if changed {
        editorial_core::web_shards::write_atomic(&reg_path, out.as_bytes())?;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::super::usfm_text_hygiene::sanitize_ebible_parenthetical_crossrefs;
    use super::extensive_max_ekpack_bytes;

    #[test]
    fn test_v2lc_a07_strips_hindi_ebible_parenthetical_crossrefs_gen1_1() {
        let dirty_hi = "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की। (इब्रा. 1:10, इब्रा. 11:3)";
        let clean_hi = sanitize_ebible_parenthetical_crossrefs(dirty_hi);
        assert_eq!(clean_hi, "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।");
        assert!(!crate::invariants::eight_locks::contains_parenthetical_crossref_leak(&clean_hi));
        assert!(crate::invariants::eight_locks::contains_parenthetical_crossref_leak(dirty_hi));

        let genuine_pt = "vinte geras (o siclo tem vinte geras) será o vosso siclo.";
        assert_eq!(
            sanitize_ebible_parenthetical_crossrefs(genuine_pt),
            genuine_pt
        );
    }

    #[test]
    fn test_v2lap_08_typological_max_ekpack_bytes_stratification() {
        assert!(extensive_max_ekpack_bytes(31_102, "Mymr", false) >= 1_615_349);
        assert!(extensive_max_ekpack_bytes(18_000, "Latn", false) >= 676 * 1024);
        assert!(extensive_max_ekpack_bytes(1_000, "Latn", false) < 320 * 1024);
        assert!(extensive_max_ekpack_bytes(31_102, "Hebr", false) >= 1_220 * 1024);
        assert!(extensive_max_ekpack_bytes(31_102, "Latn", true) >= 1_175 * 1024);
    }

    #[test]
    fn test_r13_ebible_bundles_parity_with_corpora_registry_and_versification_detector() {
        let root = editorial_core::language::resolve_workspace_root();
        let reg = crate::web_data::corpora_registry::load_and_validate_corpora_registry(&root)
            .expect("corpora_registry.toml must load cleanly");
        let tier1_active =
            crate::web_data::corpora_registry::active_ebible_entries_for_tier(&reg, 1);
        let tier2_active =
            crate::web_data::corpora_registry::active_ebible_entries_for_tier(&reg, 2);
        let tier3_active =
            crate::web_data::corpora_registry::active_ebible_entries_for_tier(&reg, 3);
        assert!(
            tier1_active.len() >= 16,
            "Expected >= 16 eBible Tier 1 active entries in registry, found {}",
            tier1_active.len()
        );
        assert!(
            tier3_active.len() >= 3,
            "Expected >= 3 eBible Tier 3 active entries in registry, found {}",
            tier3_active.len()
        );
        assert!(
            tier1_active.len() + tier2_active.len() + tier3_active.len() >= 19,
            "Registry must expose at least 19 active non-seed eBible entries"
        );
    }

    #[test]
    fn test_early_cutoff_skips_usfm_parse_and_matrix_load_when_trace_matches() {
        let real_root = editorial_core::language::resolve_workspace_root();
        let ron_pack = real_root.join("packs/ron.ekpack");
        if !ron_pack.is_file() {
            return;
        }
        let disk_bytes = std::fs::read(&ron_pack).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let cache_dir = root.join(".cache/ekovoz/ebible_usfm/ron");
        let packs_dir = root.join("packs");
        std::fs::create_dir_all(&cache_dir).unwrap();
        std::fs::create_dir_all(&packs_dir).unwrap();
        std::fs::write(packs_dir.join("ron.ekpack"), &disk_bytes).unwrap();
        std::fs::write(
            cache_dir.join("01GEN.usfm"),
            "\\id GEN\n\\toc2 Geneza\n\\c 1\n\\v 1 Intentional \\leak would fail if parsed\n",
        )
        .unwrap();
        std::fs::write(
            cache_dir.join("02EXO.usfm"),
            "\\id EXO\n\\h Exodul\n\\c 1\n\\v 1 x\n",
        )
        .unwrap();

        let entry = crate::web_data::corpora_registry::CorporaRegistryEntry {
            lang_code: "ron".to_string(),
            iso639_3: "ron".to_string(),
            ebible_id: "ron1924".to_string(),
            source_provider: "ebible".to_string(),
            tier: 1,
            ot_books: 39,
            nt_books: 27,
            expected_books: 66,
            script: "Latn".to_string(),
            spdx_license: "PD".to_string(),
            macro_region_id: 4,
            entropy_class: "IndoEuropeanAlphabetic".to_string(),
            versification_hint: "eng".to_string(),
            status: "active".to_string(),
            quarantine_reason: String::new(),
            ..Default::default()
        };
        let fp = super::fast_source_fingerprint_for_ebible_entry(root, &entry, 1, 2)
            .unwrap()
            .expect("preparse fingerprint");
        let mut trace_store = super::BTreeMap::new();
        trace_store.insert(
            "ron".to_string(),
            super::EkpackConstructiveTraceEntry {
                trace_key_sha256: fp,
                pack_sha256: super::sha256_hex(&disk_bytes),
                bytes: disk_bytes.len(),
                verses_count: 31102,
            },
        );
        // Overwrite min_cached_books by testing helper directly + calling ingest with a 66-file count
        for idx in 3..=66 {
            std::fs::write(
                cache_dir.join(format!("{:02}BOK.usfm", idx)),
                "\\id GEN\n\\c 1\n\\v 1 a\n",
            )
            .unwrap();
        }
        let fp_66 = super::fast_source_fingerprint_for_ebible_entry(root, &entry, 1, 66)
            .unwrap()
            .unwrap();
        trace_store.get_mut("ron").unwrap().trace_key_sha256 = fp_66;

        let mut matrix_lazy = None;
        let out = super::ingest_single_ebible_entry(
            root,
            &packs_dir,
            &mut matrix_lazy,
            &mut trace_store,
            &entry,
            1,
            105,
        )
        .expect("early-cutoff cache hit must succeed without USFM parsing");
        assert!(
            matrix_lazy.is_none(),
            "Matrix Tier 0 must stay unloaded on early-cutoff hit"
        );
        assert_eq!(out["versesCount"], 31102);
        let titles_json: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(root.join("obras/biblia/build/usfm_book_names/ron.json"))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(titles_json["EXO"], "Exodul");
    }
    #[test]
    fn test_extract_toc2_book_names_and_family_dryer_profile() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(".cache/ekovoz/ebible_usfm/tha");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("40MAT.usfm"),
            "\\id MAT\n\\h มัทธิว\n\\toc2 พระกิตติคุณมัทธิว\n\\c 1\n\\v 1 x\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("41MRK.usfm"),
            "\\id MRK\n\\h มาระโก\n\\c 1\n\\v 1 x\n",
        )
        .unwrap();
        let map = super::extract_usfm_book_titles_dir(tmp.path(), "tha").unwrap();
        assert_eq!(map.get("MAT").map(String::as_str), Some("พระกิตติคุณมัทธิว"));
        assert_eq!(map.get("MRK").map(String::as_str), Some("มาระโก"));
        let drav = crate::invariants::p8_dryer_lexicons::dryer_profile_for_family("Dravidian");
        assert_eq!(
            drav.vo_order,
            crate::invariants::p8_dryer_lexicons::DryerVerbObjectOrder::Ov
        );
        let tha_prof = crate::invariants::p8_dryer_lexicons::dryer_profile_for_lang("tha");
        assert_eq!(
            tha_prof.vo_order,
            crate::invariants::p8_dryer_lexicons::DryerVerbObjectOrder::Vo
        );
    }

    #[test]
    fn test_hrv08_ingest_reconciles_empirical_script_over_zzzz() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("obras/biblia")).unwrap();
        let reg = r#"[[corpus]]
lang_code          = "bdv"
iso639_3           = "bdv"
ebible_id          = "bdv"
tier               = 1
script             = "Zzzz"
status             = "active"
"#;
        let reg_path = root.join("obras/biblia/corpora_registry.toml");
        std::fs::write(&reg_path, reg).unwrap();
        let bdv_verses = vec![("MAT.1.1".to_string(), "ଇସା ମସିହଙ୍କ ବଂଶାବଳୀ".to_string())];
        let empirical = crate::invariants::script_and_entropy_gates::resolve_empirical_script_for_corpus(
            "Zzzz",
            &bdv_verses,
        );
        assert_eq!(empirical, "Orya");
        let changed = super::reconcile_registry_script_if_needed(root, "bdv", "Zzzz", empirical)
            .expect("reconcile script");
        assert!(changed);
        let updated = std::fs::read_to_string(&reg_path).unwrap();
        assert!(updated.contains("script             = \"Orya\""));
        assert!(!updated.contains("\"Zzzz\""));
        assert_eq!(
            editorial_core::polyglot::population_hrv::classify_quarantine_lane(
                "SecurityError: Zstd decompressed output exceeded 262144 B"
            ),
            "zstd_bound"
        );
        assert_eq!(
            editorial_core::polyglot::population_hrv::classify_quarantine_lane(
                "P3 UAX#24 failure: foreign script codepoint"
            ),
            "script_fallback"
        );
    }
}
