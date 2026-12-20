use editorial_core::pack::{EkpackFrame0Header, EkpackSeekableContainer};
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::Path;

pub const MAX_SEO_LANDINGS_TOTAL_BYTES: usize = 4 * 1024 * 1024;
pub const MAX_SINGLE_LANDING_BYTES: usize = 12 * 1024;
pub const MAX_WEB_TREE_BYTES: u64 = 30_000_000;

#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
pub struct ArchiveFullEditionEntry {
    pub lang: String,
    pub identifier: String,
    pub archive_item_url: String,
    pub archive_pdf_url: String,
    pub bytes: usize,
    pub sha256: String,
    pub total_pages: usize,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub scope_es: String,
    #[serde(default)]
    pub spdx_license: String,
}

#[derive(Debug, serde::Deserialize)]
struct ArchiveFullEditionsFile {
    #[serde(default)]
    editions: std::collections::BTreeMap<String, ArchiveFullEditionEntry>,
}

fn default_engine_rev_1() -> u32 {
    1
}

#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
pub struct ArchiveEvangeliosV2Entry {
    pub book: String,
    pub identifier: String,
    pub archive_item_url: String,
    pub archive_pdf_url: String,
    pub bytes: usize,
    pub sha256: String,
    pub total_pages: usize,
    #[serde(default)]
    pub is_portion: bool,
    #[serde(default = "default_engine_rev_1")]
    pub engine_rev: u32,
}

#[derive(Debug, serde::Deserialize)]
struct ArchiveEvangeliosV2File {
    #[serde(default)]
    languages: std::collections::BTreeMap<String, std::collections::BTreeMap<String, ArchiveEvangeliosV2Entry>>,
}

pub fn load_archive_evangelios_v2(
    workspace_root: &Path,
) -> std::collections::BTreeMap<String, std::collections::BTreeMap<String, ArchiveEvangeliosV2Entry>> {
    let p = workspace_root.join("web/data/archive_evangelios_v2.json");
    let Ok(raw) = fs::read_to_string(&p) else {
        return std::collections::BTreeMap::new();
    };
    let Ok(file) = serde_json::from_str::<ArchiveEvangeliosV2File>(&raw) else {
        return std::collections::BTreeMap::new();
    };
    let mut out = std::collections::BTreeMap::new();
    for (lang, books) in file.languages {
        let filtered: std::collections::BTreeMap<String, ArchiveEvangeliosV2Entry> = books
            .into_iter()
            .filter(|(_, entry)| entry.engine_rev >= 2)
            .collect();
        if !filtered.is_empty() {
            out.insert(lang, filtered);
        }
    }
    out
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ArchiveFelicesEntry {
    pub identifier: String,
    pub item_url: String,
    pub booklet_url: String,
    pub sheets_url: String,
    #[serde(default)]
    pub booklet_bytes: usize,
    #[serde(default)]
    pub sheets_bytes: usize,
}

#[derive(Debug, serde::Deserialize)]
struct ArchiveFelicesFile {
    #[serde(default)]
    items: std::collections::BTreeMap<String, ArchiveFelicesEntry>,
}

pub fn load_archive_felices(
    workspace_root: &Path,
) -> std::collections::BTreeMap<String, ArchiveFelicesEntry> {
    let p = workspace_root.join("web/data/archive_felices.json");
    let Ok(raw) = fs::read_to_string(&p) else {
        return std::collections::BTreeMap::new();
    };
    serde_json::from_str::<ArchiveFelicesFile>(&raw)
        .map(|f| f.items)
        .unwrap_or_default()
}

pub fn load_archive_full_editions(
    workspace_root: &Path,
) -> std::collections::BTreeMap<String, ArchiveFullEditionEntry> {
    let p = workspace_root.join("web/data/archive_full_editions.json");
    let Ok(raw) = fs::read_to_string(&p) else {
        return std::collections::BTreeMap::new();
    };
    serde_json::from_str::<ArchiveFullEditionsFile>(&raw)
        .map(|f| f.editions)
        .unwrap_or_default()
}

#[derive(Debug, Clone)]
pub struct LandingSpec {
    pub(crate) lang: String,
    pub(crate) iso3: String,
    pub(crate) autonym: String,
    pub(crate) english_name: String,
    pub(crate) translation_name: String,
    pub(crate) spdx_license: String,
    pub(crate) tier: u8,
    pub(crate) macro_region_id: u8,
    pub(crate) script: String,
    pub(crate) l1_speakers: u64,
    pub(crate) pack_bytes: usize,
    pub(crate) sha256_prefix: String,
    pub(crate) books_count: usize,
    pub(crate) verses_count: usize,
    pub(crate) first_book: String,
    pub(crate) first_chapter: u16,
    pub(crate) available_books: Vec<String>,
    pub(crate) excerpts: Vec<(String, String)>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SeoParityReport {
    pub canonical_origin: String,
    pub total_packs: usize,
    pub capsules_verified: usize,
    pub sitemap_urls_verified: usize,
    pub pdf_total_bytes: u64,
    pub web_total_bytes: u64,
    pub submission_pack_path: String,
}

fn load_shard_english_names(workspace_root: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for r in 1..=12 {
        let p = workspace_root.join(format!("web/shards/region_{:02}.json", r));
        if let Ok(raw) = fs::read_to_string(&p)
            && let Ok(summary) = serde_json::from_str::<editorial_core::polyglot::RegionCensusSummary>(&raw)
        {
            for entry in summary.featured_languages {
                if !entry.0.is_empty() && !entry.1.is_empty() {
                    map.entry(entry.0).or_insert(entry.1);
                }
            }
        }
    }
    map
}

fn parse_chapter_from_osis(osis: &str) -> u16 {
    osis.split('.')
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|&c| c >= 1)
        .unwrap_or(1)
}

fn decode_book_cached<'a>(
    pack_bytes: &[u8],
    hdr: &EkpackFrame0Header,
    codec_id: u8,
    book_map: &HashMap<String, usize>,
    decoded_cache: &'a mut HashMap<String, Vec<(String, String)>>,
    usfm: &str,
) -> Option<&'a Vec<(String, String)>> {
    let key = usfm.to_ascii_uppercase();
    if !decoded_cache.contains_key(&key) {
        let idx = *book_map.get(&key)?;
        let b = &hdr.books[idx];
        let start = b.frame_byte_offset as usize;
        let end = start.saturating_add(b.frame_byte_len as usize);
        if end > pack_bytes.len() {
            return None;
        }
        let verses = EkpackSeekableContainer::decode_single_book_from_range(
            hdr,
            codec_id,
            &b.usfm_id,
            &pack_bytes[start..end],
        )
        .ok()?;
        decoded_cache.insert(key.clone(), verses);
    }
    decoded_cache.get(&key)
}

fn extract_pack_anchors(pack_bytes: &[u8]) -> Result<(EkpackFrame0Header, String, u16, Vec<(String, String)>), String> {
    let (preamble, hdr) = EkpackSeekableContainer::parse_header_and_verify_ed25519(pack_bytes)?;
    let mut book_map: HashMap<String, usize> = HashMap::with_capacity(hdr.books.len());
    for (idx, b) in hdr.books.iter().enumerate() {
        book_map.insert(b.usfm_id.to_ascii_uppercase(), idx);
    }

    let mut decoded_cache: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut first_book = String::new();
    let mut first_chapter = 1u16;
    for pref in ["JHN", "MAT", "MRK", "LUK", "GEN", "PSA", "ACT", "ROM"] {
        if let Some(verses) =
            decode_book_cached(pack_bytes, &hdr, preamble.codec_id, &book_map, &mut decoded_cache, pref)
            && let Some((osis, _)) = verses.iter().find(|(_, txt)| !txt.trim().is_empty())
        {
            first_book = pref.to_string();
            first_chapter = parse_chapter_from_osis(osis);
            break;
        }
    }
    if first_book.is_empty() {
        first_book = hdr
            .books
            .first()
            .map(|b| b.usfm_id.clone())
            .unwrap_or_else(|| "JHN".to_string());
        if let Some(verses) =
            decode_book_cached(pack_bytes, &hdr, preamble.codec_id, &book_map, &mut decoded_cache, &first_book)
            && let Some((osis, _)) = verses.iter().find(|(_, txt)| !txt.trim().is_empty())
        {
            first_chapter = parse_chapter_from_osis(osis);
        }
    }

    let mut excerpts: Vec<(String, String)> = Vec::new();
    for (bk, target_osis) in [
        ("JHN", "JHN.3.16"),
        ("PSA", "PSA.23.1"),
        ("GEN", "GEN.1.1"),
        ("MAT", "MAT.5.3"),
        ("ROM", "ROM.8.28"),
    ] {
        if excerpts.len() >= 4 {
            break;
        }
        if let Some(verses) =
            decode_book_cached(pack_bytes, &hdr, preamble.codec_id, &book_map, &mut decoded_cache, bk)
            && let Some((osis, txt)) = verses.iter().find(|(o, t)| o == target_osis && !t.trim().is_empty())
        {
            excerpts.push((osis.clone(), crate::seo_landings_html::truncate_chars(txt, 260)));
        }
    }

    if excerpts.len() < 3 {
        let fb = first_book.clone();
        if let Some(verses) =
            decode_book_cached(pack_bytes, &hdr, preamble.codec_id, &book_map, &mut decoded_cache, &fb)
        {
            for (osis, txt) in verses {
                if !txt.trim().is_empty() && !excerpts.iter().any(|(o, _)| o == osis) {
                    excerpts.push((osis.clone(), crate::seo_landings_html::truncate_chars(txt, 260)));
                }
                if excerpts.len() >= 3 {
                    break;
                }
            }
        }
    }

    if excerpts.len() < 3 {
        let book_ids: Vec<String> = hdr.books.iter().map(|b| b.usfm_id.clone()).collect();
        for bk in book_ids {
            if excerpts.len() >= 3 {
                break;
            }
            if let Some(verses) =
                decode_book_cached(pack_bytes, &hdr, preamble.codec_id, &book_map, &mut decoded_cache, &bk)
            {
                for (osis, txt) in verses {
                    if !txt.trim().is_empty() && !excerpts.iter().any(|(o, _)| o == osis) {
                        excerpts.push((osis.clone(), crate::seo_landings_html::truncate_chars(txt, 260)));
                    }
                    if excerpts.len() >= 3 {
                        break;
                    }
                }
            }
        }
    }

    Ok((hdr, first_book, first_chapter, excerpts))
}

pub(crate) fn collect_active_landing_specs(workspace_root: &Path) -> Result<Vec<LandingSpec>, String> {
    let manifest_path = workspace_root.join("packs/packs_manifest.json");
    let raw = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed reading {}: {e}", manifest_path.display()))?;
    let val: Value = serde_json::from_str(&raw)
        .map_err(|e| format!("Invalid JSON in {}: {e}", manifest_path.display()))?;
    let packs = val["packs"]
        .as_array()
        .ok_or_else(|| "packs_manifest.json missing 'packs' array".to_string())?;

    let mut reg_map = HashMap::new();
    if workspace_root.join("obras/biblia/corpora_registry.toml").is_file() {
        let reg = crate::web_data::corpora_registry::load_and_validate_corpora_registry(workspace_root)?;
        if reg.corpus.iter().any(|e| e.tier > 3 && e.status == "active") {
            return Err("Tier 4 entries must never be active in corpora_registry.toml".to_string());
        }
        for e in reg.corpus {
            if e.status == "active" && e.lang_code != "epo" {
                reg_map.insert(e.lang_code.clone(), e);
            }
        }
    }

    let shard_names = load_shard_english_names(workspace_root);
    let mut specs: Vec<LandingSpec> = Vec::with_capacity(packs.len());

    for item in packs {
        let lang = item["lang"].as_str().map(str::trim).unwrap_or("");
        if lang.is_empty() || lang == "epo" {
            continue;
        }
        let reg_entry = if !reg_map.is_empty() {
            match reg_map.get(lang) {
                Some(r) => Some(r),
                None => continue,
            }
        } else {
            None
        };

        let pack_file = workspace_root.join("packs").join(format!("{}.ekpack", lang));
        let pack_bytes = fs::read(&pack_file)
            .map_err(|e| format!("Failed reading {}: {e}", pack_file.display()))?;
        let (hdr, first_book, first_chapter, excerpts) = extract_pack_anchors(&pack_bytes)
            .map_err(|e| format!("Invalid .ekpack {}: {e}", pack_file.display()))?;
        if excerpts.is_empty() {
            return Err(format!("No real verses decoded from {}", pack_file.display()));
        }

        let iso3 = reg_entry
            .map(|r| r.iso639_3.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| lang.to_string());
        let tier = reg_entry
            .map(|r| r.tier)
            .or_else(|| item["tier"].as_u64().map(|t| t as u8))
            .unwrap_or(1);
        let iso_lookup = if !iso3.is_empty() && iso3 != lang {
            iso3.as_str()
        } else {
            lang
        };
        let norm_iso = editorial_core::language_iso639_3_table::normalize_to_iso639_3_key(lang);
        let key_for_table = if !norm_iso.is_empty() { norm_iso } else { iso_lookup };
        let table_region = editorial_core::language_iso639_3_table::classify_by_iso639_3_primary_key(key_for_table).0.clamp(1, 12);
        let reg_region = reg_entry.map(|r| r.macro_region_id).unwrap_or(0);
        let base_region_id = if table_region != 12 {
            table_region
        } else if (1..=11).contains(&reg_region) {
            reg_region
        } else {
            editorial_core::language_iso639_3_table::classify_by_iso639_3_primary_key(&iso3).0.clamp(1, 12)
        };
        let macro_region_id = match lang.to_ascii_lowercase().as_str() {
            "ydd" | "yid" | "yi" => 4,
            "twi" | "aka" | "tw" => 7,
            "cug" => 8,
            "tr" | "tur" | "uig" | "sce" | "uzn" | "kaz" | "kir" | "tuk" | "tgk" | "azj" | "kat" => 5,
            _ => match iso3.to_ascii_lowercase().as_str() {
                "ydd" | "yid" => 4,
                "twi" | "aka" => 7,
                "cug" => 8,
                "tur" | "uig" | "sce" | "uzn" | "kaz" | "kir" | "tuk" | "tgk" | "azj" | "kat" => 5,
                _ => base_region_id,
            },
        };
        let autonym = reg_entry
            .map(|r| r.autonym.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| item["autonym"].as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| lang.to_string());
        let english_name = shard_names
            .get(&iso3)
            .or_else(|| shard_names.get(lang))
            .cloned()
            .or_else(|| item["name"].as_str().map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| autonym.clone());
        let translation_name = reg_entry
            .map(|r| r.translation_name.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| item["translationName"].as_str().map(|s| s.trim().to_string()))
            .unwrap_or_default();
        let spdx_license = reg_entry
            .map(|r| r.spdx_license.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| item["spdxLicense"].as_str().map(|s| s.trim().to_string()))
            .unwrap_or_else(|| "PD".to_string());
        let script = reg_entry
            .map(|r| r.script.trim().to_string())
            .filter(|s| !s.is_empty())
            .or_else(|| item["script"].as_str().map(|s| s.trim().to_string()))
            .unwrap_or_else(|| "Latn".to_string());
        let l1_speakers =
            editorial_core::polyglot::population_hrv::l1_speakers_for_lang(lang, &iso3);
        let books_count = hdr.books.len();
        let verses_count: usize = hdr.books.iter().map(|b| b.verse_count as usize).sum();
        let available_books: Vec<String> = hdr.books.iter().map(|b| b.usfm_id.clone()).collect();
        let sha256_prefix = item["sha256"]
            .as_str()
            .unwrap_or("")
            .chars()
            .take(12)
            .collect::<String>();

        specs.push(LandingSpec {
            lang: lang.to_string(),
            iso3,
            autonym,
            english_name,
            translation_name,
            spdx_license,
            tier,
            macro_region_id,
            script,
            l1_speakers,
            pack_bytes: pack_bytes.len(),
            sha256_prefix,
            books_count,
            verses_count,
            first_book,
            first_chapter,
            available_books,
            excerpts,
        });
    }

    specs.sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then_with(|| b.l1_speakers.cmp(&a.l1_speakers))
            .then_with(|| a.lang.cmp(&b.lang))
    });
    Ok(specs)
}

/// Emite el hub estático cero-JS `web/pdf/index.html` y cápsulas ricas CLIR/GEO/OG/JSON-LD
/// para el 100% (`262/262`) de las Biblias activas ordenadas por `(tier ASC, l1_speakers DESC)` bajo techo `4 MiB` (`D3-SEO..D7-SEO`).
pub fn emit_verified_pdf_landing_pages(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<Vec<String>, String> {
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let specs = collect_active_landing_specs(workspace_root)?;
    let pdf_root = web_dir.join("pdf");
    fs::create_dir_all(&pdf_root).map_err(|e| e.to_string())?;

    let mut emitted_langs: Vec<String> = Vec::with_capacity(specs.len());
    let mut cumulative_bytes: usize = 0;

    let _ = crate::direct_pdfs_and_og::emit_8_og_script_cards(web_dir)?;
    let _ = crate::direct_pdfs_and_og::emit_distribution_mirrors_json(workspace_root, web_dir)?;
    let _ = crate::web_data::manifest_sync::emit_ooni_reachability_snapshot_json(workspace_root, web_dir)?;
    let direct_pdfs = crate::direct_pdfs_and_og::load_direct_pdf_entries(workspace_root);
    let archive_full_editions = load_archive_full_editions(workspace_root);
    let archive_evangelios_v2 = load_archive_evangelios_v2(workspace_root);
    let archive_felices = load_archive_felices(workspace_root);
    let regional_zips: Vec<crate::seo_landings_html::HubRegionalZipLink> =
        crate::regional_zips::load_regional_zip_entries(workspace_root)
            .into_iter()
            .map(|z| crate::seo_landings_html::HubRegionalZipLink {
                id: z.id,
                title: z.title,
                filename: z.filename,
                langs: z.langs,
                release_url: z.release_url,
                archive_url: z.archive_url,
                bytes: z.bytes,
                sha256: z.sha256,
            })
            .collect();
    let hub_html = crate::seo_landings_html::render_hub_html(&specs, &origin, &regional_zips);
    cumulative_bytes += hub_html.len();
    fs::write(pdf_root.join("index.html"), &hub_html).map_err(|e| e.to_string())?;

    let total_editions = specs.len();
    for spec in &specs {
        let neighbors = crate::seo_clir_graph::rank_neighbors_for_capsule(spec, &specs);
        let raw_html = crate::seo_landings_html::render_capsule_html_with_evangelios(
            spec,
            &origin,
            &neighbors,
            total_editions,
            direct_pdfs.get(&spec.lang),
            archive_full_editions.get(&spec.lang),
            archive_evangelios_v2.get(&spec.lang),
            archive_felices.get(&spec.lang),
        );
        let html = if raw_html.contains("dir=\"rtl\"") {
            collapse_and_cap_rtl_capsule(
                isolate_bidi_inline_html(&raw_html),
                MAX_SINGLE_LANDING_BYTES,
            )
        } else if raw_html.len() > MAX_SINGLE_LANDING_BYTES {
            collapse_and_cap_rtl_capsule(raw_html, MAX_SINGLE_LANDING_BYTES)
        } else {
            raw_html
        };
        if html.len() > MAX_SINGLE_LANDING_BYTES {
            return Err(format!(
                "Generated SEO page web/pdf/{}/index.html ({} B) exceeds {} B budget",
                spec.lang,
                html.len(),
                MAX_SINGLE_LANDING_BYTES
            ));
        }
        if cumulative_bytes + html.len() > MAX_SEO_LANDINGS_TOTAL_BYTES {
            break;
        }
        let dir = pdf_root.join(&spec.lang);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        fs::write(dir.join("index.html"), &html).map_err(|e| e.to_string())?;
        cumulative_bytes += html.len();
        emitted_langs.push(spec.lang.clone());
    }

    let emitted_set: BTreeSet<&str> = emitted_langs.iter().map(String::as_str).collect();
    if let Ok(existing) = fs::read_dir(&pdf_root) {
        for entry in existing.flatten() {
            let p = entry.path();
            if p.is_dir()
                && let Some(name) = p.file_name().and_then(|n| n.to_str())
                && !emitted_set.contains(name)
            {
                let _ = fs::remove_dir_all(&p);
            }
        }
    }

    let _ = crate::seo_work_landings_html::emit_verified_work_landing_pages(workspace_root, web_dir)?;
    let _ = crate::seo_sniper_passages::emit_sniper_passage_landings(workspace_root, web_dir, &origin)?;

    Ok(emitted_langs)
}

fn dir_size_bytes(dir: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                total = total.saturating_add(dir_size_bytes(&p));
            } else if let Ok(meta) = entry.metadata() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

/// Aísla magnitudes latinas/numéricas (`KB`, `MB`, `PDF`) y rangos entre paréntesis
/// con `<bdi dir="ltr">...</bdi>` en cápsulas RTL sin usar caracteres BiDi override
/// (`BidiLens` + reglas `UnisolatedLatin` / `NumberAdjacency` / `UnbalancedIsolates` / `bidilint`).
pub fn isolate_bidi_inline_text(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .filter(|c| !matches!(*c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'))
        .collect();
    let mut out = String::with_capacity(cleaned.len() + 32);
    let bytes = cleaned.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'('
            && let Some(rel_end) = cleaned[i + 1..].find(')')
            && rel_end <= 48
        {
            let inner = &cleaned[i + 1..i + 1 + rel_end];
            if !inner.contains('<')
                && inner.chars().any(|c| c.is_ascii_uppercase())
                && inner.is_ascii()
            {
                let norm = normalize_bidi_size_units(inner);
                out.push_str("<bdi dir=\"ltr\">(");
                out.push_str(&norm);
                out.push_str(")</bdi>");
                i += 1 + rel_end + 1;
                continue;
            }
        }
        if bytes[i].is_ascii_digit() {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_digit() || bytes[j] == b'.') {
                j += 1;
            }
            if j + 3 <= bytes.len() && bytes[j] == b' ' {
                let unit = &cleaned[j + 1..];
                let unit_len = if unit.starts_with("KB") || unit.starts_with("MB") {
                    2
                } else if unit.starts_with("pp.") {
                    3
                } else {
                    0
                };
                if unit_len > 0 {
                    let after_idx = j + 1 + unit_len;
                    let boundary_ok = after_idx == bytes.len()
                        || !bytes[after_idx].is_ascii_alphanumeric();
                    if boundary_ok {
                        let span = &cleaned[i..after_idx];
                        out.push_str("<bdi dir=\"ltr\">");
                        out.push_str(&normalize_bidi_size_units(span));
                        out.push_str("</bdi>");
                        i = after_idx;
                        continue;
                    }
                }
            }
        }
        if cleaned[i..].starts_with("PDF") {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let after_idx = i + 3;
            let next_ok = after_idx == bytes.len() || !bytes[after_idx].is_ascii_alphanumeric();
            if prev_ok && next_ok {
                out.push_str("<bdi dir=\"ltr\">PDF</bdi>");
                i = after_idx;
                continue;
            }
        }
        let ch = cleaned[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn normalize_bidi_size_units(span: &str) -> String {
    if let Some(kb_idx) = span.rfind(" KB") {
        let before = &span[..kb_idx];
        let num_start = before
            .rfind(|c: char| !c.is_ascii_digit() && c != '.')
            .map(|p| p + 1)
            .unwrap_or(0);
        if num_start < before.len()
            && let Ok(kb) = before[num_start..].parse::<f64>()
            && kb >= 1024.0
        {
            return format!("{}{:.1} MB{}", &before[..num_start], kb / 1024.0, &span[kb_idx + 3..]);
        }
    }
    span.to_string()
}

pub fn isolate_bidi_inline_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 128);
    let mut i = 0;
    let mut bdi_depth: usize = 0;
    let mut raw_depth: usize = 0;
    while i < html.len() {
        if let Some(rel_lt) = html[i..].find('<') {
            let text_chunk = &html[i..i + rel_lt];
            if !text_chunk.is_empty() {
                if raw_depth == 0 && bdi_depth == 0 {
                    out.push_str(&isolate_bidi_inline_text(text_chunk));
                } else {
                    out.push_str(text_chunk);
                }
            }
            let tag_start = i + rel_lt;
            let Some(rel_gt) = html[tag_start..].find('>') else {
                out.push_str(&html[tag_start..]);
                break;
            };
            let tag = &html[tag_start..=tag_start + rel_gt];
            let low = tag.to_ascii_lowercase();
            if low.starts_with("<bdi") {
                bdi_depth += 1;
            } else if low.starts_with("</bdi") {
                bdi_depth = bdi_depth.saturating_sub(1);
            } else if low.starts_with("<style") || low.starts_with("<script") || low.starts_with("<title") {
                raw_depth += 1;
            } else if low.starts_with("</style") || low.starts_with("</script") || low.starts_with("</title") {
                raw_depth = raw_depth.saturating_sub(1);
            }
            out.push_str(tag);
            i = tag_start + rel_gt + 1;
        } else {
            let rem = &html[i..];
            if raw_depth == 0 && bdi_depth == 0 {
                out.push_str(&isolate_bidi_inline_text(rem));
            } else {
                out.push_str(rem);
            }
            break;
        }
    }
    out
}

fn collapse_and_cap_rtl_capsule(mut html: String, max_bytes: usize) -> String {
    while let Some(pos) = html.find("<bdi dir=\"ltr\">PDF</bdi> (<bdi dir=\"ltr\">") {
        let after_start = pos + "<bdi dir=\"ltr\">PDF</bdi> (<bdi dir=\"ltr\">".len();
        if let Some(rel_end) = html[after_start..].find("</bdi>)") {
            let inner = html[after_start..after_start + rel_end].to_string();
            let full_end = after_start + rel_end + "</bdi>)".len();
            html.replace_range(pos..full_end, &format!("<bdi dir=\"ltr\">PDF ({})</bdi>", inner));
        } else {
            break;
        }
    }
    if let Some(bdg_s) = html.find("<span class=\"bdg\"><bdi dir=\"ltr\">")
        && let Some(bdg_e_rel) = html[bdg_s..].find("</bdi></span>")
    {
        let inner_s = bdg_s + "<span class=\"bdg\"><bdi dir=\"ltr\">".len();
        let inner_e = bdg_s + bdg_e_rel;
        let norm_bdg = normalize_bidi_size_units(&html[inner_s..inner_e]);
        if norm_bdg != html[inner_s..inner_e] {
            html = format!("{}{}{}", &html[..inner_s], norm_bdg, &html[inner_e..]);
        }
    }
    if html.len() <= max_bytes {
        return html;
    }
    if let Some(first_pos) = html.find("<bdi dir=\"ltr\">") {
        let split_at = first_pos + "<bdi dir=\"ltr\">".len();
        html = format!(
            "{}{}",
            &html[..split_at],
            html[split_at..].replace("<bdi dir=\"ltr\">", "<bdi>")
        );
    }
    if html.len() <= max_bytes {
        return html;
    }
    if let Some(sec_s) = html.find("<section class=\"tags\"")
        && let Some(sec_e_rel) = html[sec_s..].find("</section>")
    {
        let sec_e = sec_s + sec_e_rel;
        let block = &html[sec_s..sec_e];
        if let Some(sup_rel) = block.rfind("<a href=\"../../") {
            let head_and_links = &block[..sup_rel];
            let sup_tail = &block[sup_rel..];
            let mut kept = String::new();
            let mut cursor = 0usize;
            let mut count = 0usize;
            while let Some(a_rel) = head_and_links[cursor..].find("<a ") {
                let a_s = cursor + a_rel;
                kept.push_str(&head_and_links[cursor..a_s]);
                let Some(end_rel) = head_and_links[a_s..].find("</a>") else { break };
                let a_e = a_s + end_rel + 4;
                if count < 4 {
                    kept.push_str(&head_and_links[a_s..a_e]);
                    count += 1;
                }
                cursor = a_e;
            }
            kept.push_str(&head_and_links[cursor..]);
            html = format!("{}{}{}{}", &html[..sec_s], kept, sup_tail, &html[sec_e..]);
        }
    }
    html
}

/// Auditoría fail-closed de paridad SEO/GEO/CLIR y generación de `obras/biblia/build/seo_submission_pack.json` (`D12-SEO`).
pub fn verify_seo_parity(workspace_root: &Path) -> Result<SeoParityReport, String> {
    let web_dir = workspace_root.join("web");
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let forbid_ekovoz_org = !crate::seo_origin::has_custom_cname(workspace_root);

    if web_dir.join("sitemap_biblia.xml").exists() {
        return Err("D8-SEO violation: obsolete web/sitemap_biblia.xml (7,164 phantom URLs) must be purged".to_string());
    }

    let sitemap_path = web_dir.join("sitemap.xml");
    let sitemap_xml = fs::read_to_string(&sitemap_path)
        .map_err(|e| format!("Failed reading {}: {e}", sitemap_path.display()))?;
    if forbid_ekovoz_org && sitemap_xml.contains("ekovoz.org") {
        return Err("D2-SEO violation: web/sitemap.xml contains ekovoz.org without web/CNAME".to_string());
    }

    let mut sitemap_urls = Vec::new();
    let mut cursor = sitemap_xml.as_str();
    while let Some(s) = cursor.find("<loc>") {
        let rest = &cursor[s + 5..];
        let Some(e) = rest.find("</loc>") else { break };
        sitemap_urls.push(rest[..e].trim().to_string());
        cursor = &rest[e + 6..];
    }
    if sitemap_urls.is_empty() {
        return Err("D8-SEO violation: web/sitemap.xml contains zero <loc> URLs".to_string());
    }
    for url in &sitemap_urls {
        let Some(rel) = url.strip_prefix(&origin) else {
            return Err(format!("D2-SEO violation: sitemap URL '{}' does not match canonical origin '{}'", url, origin));
        };
        let clean = rel.trim_start_matches('/');
        let exists = if clean.is_empty() {
            web_dir.join("index.html").is_file()
        } else if clean.ends_with('/') {
            web_dir.join(clean).join("index.html").is_file()
        } else {
            web_dir.join(clean).is_file()
        };
        if !exists {
            return Err(format!("D8-SEO 404 violation: sitemap URL '{}' has no backing file under web/", url));
        }
    }

    let manifest_raw = fs::read_to_string(workspace_root.join("packs/packs_manifest.json"))
        .map_err(|e| format!("Failed reading packs/packs_manifest.json: {e}"))?;
    let manifest_val: Value = serde_json::from_str(&manifest_raw).map_err(|e| e.to_string())?;
    let pack_langs: Vec<String> = manifest_val["packs"]
        .as_array()
        .ok_or_else(|| "packs_manifest.json missing packs array".to_string())?
        .iter()
        .filter_map(|p| p["lang"].as_str().map(str::trim).map(String::from))
        .filter(|s| !s.is_empty() && s != "epo")
        .collect();
    if pack_langs.len() != 262 {
        return Err(format!("SLICE-PM parity violation: expected 262 active packs in packs_manifest.json, found {}", pack_langs.len()));
    }

    let hub_path = web_dir.join("pdf/index.html");
    let hub_html = fs::read_to_string(&hub_path)
        .map_err(|e| format!("Missing static SEO hub {}: {e}", hub_path.display()))?;
    if forbid_ekovoz_org && hub_html.contains("ekovoz.org") {
        return Err("D2-SEO violation: web/pdf/index.html contains ekovoz.org without web/CNAME".to_string());
    }
    for req_hreflang in ["hreflang=\"x-default\"", "hreflang=\"es\""] {
        if !hub_html.contains(req_hreflang) {
            return Err(format!("SLICE-SEO2-04 violation: web/pdf/index.html missing {}", req_hreflang));
        }
    }

    let root_index_path = web_dir.join("index.html");
    let root_index_html = fs::read_to_string(&root_index_path)
        .map_err(|e| format!("Missing {}: {e}", root_index_path.display()))?;
    if root_index_html.contains("?lang=") && root_index_html.lines().any(|l| l.contains("hreflang=") && l.contains("?lang=")) {
        return Err("SLICE-SEO2-06 violation: web/index.html still emits ?lang= hreflang alternates".to_string());
    }
    for req_link in ["href=\"pdf/\"", "href=\"evangelios/es/\"", "href=\"felices/es/\""] {
        if !root_index_html.contains(req_link) {
            return Err(format!("SLICE-SEO2-06 violation: web/index.html missing visible link {}", req_link));
        }
    }

    let direct_pdfs = crate::direct_pdfs_and_og::load_direct_pdf_entries(workspace_root);
    let archive_full_editions = load_archive_full_editions(workspace_root);
    let archive_evangelios_v2 = load_archive_evangelios_v2(workspace_root);
    let archive_felices = load_archive_felices(workspace_root);
    for lang in &pack_langs {
        let cap_path = web_dir.join("pdf").join(lang).join("index.html");
        let cap_html = fs::read_to_string(&cap_path)
            .map_err(|e| format!("D3-SEO violation: missing {}: {e}", cap_path.display()))?;
        if cap_html.len() > MAX_SINGLE_LANDING_BYTES {
            return Err(format!("D3-SEO violation: {} exceeds {} B", cap_path.display(), MAX_SINGLE_LANDING_BYTES));
        }
        for needle in ["<blockquote", "property=\"og:title\"", "application/ld+json", "rel=\"canonical\"", "Content-Security-Policy", "name=\"referrer\" content=\"no-referrer\""] {
            if !cap_html.contains(needle) {
                return Err(format!("D4-D6-SEO violation: {} missing '{}'", cap_path.display(), needle));
            }
        }
        if let Some(af) = archive_full_editions.get(lang)
            && !cap_html.contains(&af.archive_pdf_url)
        {
            return Err(format!("D13-PDF violation: {} missing full Archive.org PDF link '{}'", cap_path.display(), af.archive_pdf_url));
        }
        if let Some(dp) = direct_pdfs.get(lang)
            && !cap_html.contains(&dp.archive_url)
        {
            return Err(format!("D1-C77C violation: {} missing visible archive_url '{}'", cap_path.display(), dp.archive_url));
        }
        if archive_evangelios_v2.get(lang).is_some_and(|m| !m.is_empty())
            && !cap_html.contains(&format!("ekovoz-evangelios-{}", lang))
        {
            return Err(format!("D1-EVA-V2 violation: {} missing Evangelios V2 Archive link for {}", cap_path.display(), lang));
        }
        if let Some(fel) = archive_felices.get(lang)
            && !cap_html.contains(&fel.sheets_url)
        {
            return Err(format!("SLICE-FEL229B violation: {} missing Felices Archive link '{}'", cap_path.display(), fel.sheets_url));
        }
        if forbid_ekovoz_org && cap_html.contains("ekovoz.org") {
            return Err(format!("D2-SEO violation: {} contains ekovoz.org without web/CNAME", cap_path.display()));
        }
        if !hub_html.contains(&format!("./{}/", lang)) {
            return Err(format!("D7-SEO violation: web/pdf/index.html does not link './{}/'", lang));
        }
        let expected_loc = format!("{}/pdf/{}/", origin, lang);
        if !sitemap_urls.iter().any(|u| u == &expected_loc) {
            return Err(format!("D8-SEO violation: web/sitemap.xml missing {}", expected_loc));
        }
    }

    for work_rel in ["evangelios/", "evangelios/es/", "evangelios/en/", "felices/", "felices/es/", "felices/en/"] {
        let wp = web_dir.join(work_rel).join("index.html");
        let whtml = fs::read_to_string(&wp)
            .map_err(|e| format!("SLICE-PM-06 violation: missing {}: {e}", wp.display()))?;
        if whtml.len() > crate::seo_work_landings_html::MAX_WORK_LANDING_BYTES {
            return Err(format!("SLICE-PM-06 violation: {} exceeds {} B", wp.display(), crate::seo_work_landings_html::MAX_WORK_LANDING_BYTES));
        }
        for needle in ["Content-Security-Policy", "name=\"referrer\" content=\"no-referrer\"", "application/ld+json", "rel=\"canonical\""] {
            if !whtml.contains(needle) {
                return Err(format!("SLICE-PM-06 violation: {} missing '{}'", wp.display(), needle));
            }
        }
        if forbid_ekovoz_org && whtml.contains("ekovoz.org") {
            return Err(format!("D2-SEO violation: {} contains ekovoz.org without web/CNAME", wp.display()));
        }
        let expected_work_loc = format!("{}/{}", origin, work_rel);
        if !sitemap_urls.iter().any(|u| u == &expected_work_loc) {
            return Err(format!("SLICE-PM-07 violation: web/sitemap.xml missing {}", expected_work_loc));
        }
    }

    for llms_rel in ["llms.txt", "llms/biblia.md"] {
        let lp = web_dir.join(llms_rel);
        let txt = fs::read_to_string(&lp)
            .map_err(|e| format!("D10-SEO violation: missing {}: {e}", lp.display()))?;
        if forbid_ekovoz_org && txt.contains("ekovoz.org") {
            return Err(format!("D2-SEO violation: {} contains ekovoz.org without web/CNAME", lp.display()));
        }
    }

    let pdf_total_bytes = dir_size_bytes(&web_dir.join("pdf"));
    if pdf_total_bytes > MAX_SEO_LANDINGS_TOTAL_BYTES as u64 {
        return Err(format!("D3-SEO budget violation: web/pdf ({} B) > 4 MiB", pdf_total_bytes));
    }
    if web_dir.join(".ortho").exists() {
        return Err("D03-CLIR budget violation: orphan cache web/.ortho found inside web/ — remove it before parity check".to_string());
    }
    let web_total_bytes = dir_size_bytes(&web_dir);
    if web_total_bytes > MAX_WEB_TREE_BYTES {
        return Err(format!("D1-SEO budget violation: web/ ({} B) > {} B", web_total_bytes, MAX_WEB_TREE_BYTES));
    }

    let sub_pack = json!({
        "schema": "ekovoz.seo_submission_pack.v1",
        "canonical_origin": origin,
        "sitemap_index_url": format!("{}/sitemap_index.xml", origin),
        "sitemap_url": format!("{}/sitemap.xml", origin),
        "robots_url": format!("{}/robots.txt", origin),
        "llms_txt_url": format!("{}/llms.txt", origin),
        "llms_bible_index_url": format!("{}/llms/biblia.md", origin),
        "pdf_hub_url": format!("{}/pdf/", origin),
        "indexnow_key_url": format!("{}/{}.txt", origin, crate::indexnow::INDEXNOW_KEY),
        "verified_bible_editions": pack_langs.len(),
        "zero_404_sitemap_urls": sitemap_urls.len(),
        "pdf_total_bytes": pdf_total_bytes,
        "web_total_bytes": web_total_bytes,
        "consoles": [
            { "name": "Google Search Console", "submit": format!("{}/sitemap.xml", origin), "url": "https://search.google.com/search-console" },
            { "name": "Bing Webmaster Tools", "submit": format!("{}/sitemap.xml", origin), "url": "https://www.bing.com/webmasters" },
            { "name": "Yandex Webmaster", "submit": format!("{}/sitemap.xml", origin), "url": "https://webmaster.yandex.com/" },
            { "name": "IndexNow API", "command": "scripts/run_xtask.ps1 push-index", "endpoint": "https://api.indexnow.org/indexnow" }
        ]
    });
    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let sub_path = build_dir.join("seo_submission_pack.json");
    let sub_bytes = serde_json::to_vec_pretty(&sub_pack).map_err(|e| e.to_string())?;
    fs::write(&sub_path, sub_bytes).map_err(|e| e.to_string())?;

    Ok(SeoParityReport {
        canonical_origin: origin,
        total_packs: pack_langs.len(),
        capsules_verified: pack_langs.len(),
        sitemap_urls_verified: sitemap_urls.len(),
        pdf_total_bytes,
        web_total_bytes,
        submission_pack_path: sub_path.display().to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_all_262_rich_capsules_under_4mb_with_real_verses_og_jsonld_and_hub() {
        assert_eq!(MAX_WEB_TREE_BYTES, 30_000_000);
        let root = editorial_core::language::resolve_workspace_root();
        let tmp = tempfile::tempdir().unwrap();
        let tmp_web = tmp.path().join("web");
        for stale in ["pdf/tlh", "pdf/epo"] {
            let orphan_dir = tmp_web.join(stale);
            fs::create_dir_all(&orphan_dir).unwrap();
            fs::write(orphan_dir.join("index.html"), "stale").unwrap();
        }

        let langs = emit_verified_pdf_landing_pages(&root, &tmp_web)
            .expect("emit_verified_pdf_landing_pages must emit all 262 rich capsules");
        assert_eq!(langs.len(), 262, "Expected exact 262 capsules, got {}", langs.len());
        assert!(!langs.iter().any(|l| l == "jid"), "Quarantined jid must remain absent");
        assert!(!tmp_web.join("pdf/tlh").exists() && !tmp_web.join("pdf/epo").exists());

        let total_pdf = dir_size_bytes(&tmp_web.join("pdf"));
        assert!(
            total_pdf <= MAX_SEO_LANDINGS_TOTAL_BYTES as u64,
            "Total web/pdf ({} B) exceeds 4 MiB budget",
            total_pdf
        );

        let hub_html = fs::read_to_string(tmp_web.join("pdf/index.html")).unwrap();
        assert!(hub_html.contains("Printable Bible PDF") && hub_html.contains("Biblia PDF para imprimir"));
        for required in ["zh-Hans", "zh-Hant", "es", "mal", "kky", "arp"] {
            assert!(hub_html.contains(&format!("./{}/", required)), "Hub missing ./{}/", required);
            let cap = fs::read_to_string(tmp_web.join("pdf").join(required).join("index.html")).unwrap();
            assert!(cap.len() <= MAX_SINGLE_LANDING_BYTES);
            assert!(cap.contains("<blockquote"), "{} missing real verse quote", required);
            assert!(cap.contains("property=\"og:title\""), "{} missing og:title", required);
            assert!(cap.contains("@graph"), "{} missing JSON-LD @graph", required);
            assert!(cap.contains("Content-Security-Policy"), "{} missing meta-CSP", required);
            assert!(cap.contains("name=\"referrer\" content=\"no-referrer\""), "{} missing referrer policy", required);
            let nav_start = cap.find("<nav class=\"grid\"").expect("primary nav");
            let nav_end = cap[nav_start..].find("</nav>").expect("close nav") + nav_start;
            let primary_cta_count = cap[nav_start..nav_end].matches("class=\"btn").count();
            assert!(primary_cta_count <= 2, "{} above-the-fold nav has {} > 2 CTAs", required, primary_cta_count);
            assert!(!cap.contains("ekovoz.org/"), "{} leaked ekovoz.org without CNAME", required);
        }
        for work_rel in ["evangelios/index.html", "evangelios/es/index.html", "evangelios/en/index.html", "felices/index.html", "felices/es/index.html", "felices/en/index.html"] {
            let wp = tmp_web.join(work_rel);
            assert!(wp.is_file(), "Missing {}", work_rel);
            let whtml = fs::read_to_string(&wp).unwrap();
            assert!(whtml.len() <= crate::seo_work_landings_html::MAX_WORK_LANDING_BYTES);
            assert!(whtml.contains("Content-Security-Policy"));
            assert!(whtml.contains("name=\"referrer\" content=\"no-referrer\""));
        }

        let ar_cap = fs::read_to_string(tmp_web.join("pdf/ar/index.html")).unwrap();
        assert!(ar_cap.contains("<html lang=\"ar\" dir=\"rtl\">"));
        assert!(ar_cap.contains("border-inline-start:"));
        assert!(!ar_cap.contains("border-left:"));
        assert!(ar_cap.contains("<bdi dir=\"ltr\">"));
        assert!(ar_cap.contains("https://archive.org/download/ekovoz-open-bible-john-simplex-24/ekovoz_jhn_ar_simplex.pdf"));
        if load_archive_full_editions(&root).contains_key("es") {
            let es_cap = fs::read_to_string(tmp_web.join("pdf/es/index.html")).unwrap();
            assert!(es_cap.contains("https://archive.org/download/ekovoz-bible-es/ekovoz-bible-es.pdf"));
        }
        assert!(tmp_web.join("data/distribution_mirrors.json").is_file());
        // S-HIG17-A10: Verifica clasificación 3NF ISO 639-3 sin comodín Oceanía (12) para pol/hun/ukr/tel/tam/zh-Hant
        for (code, forbidden_region) in [("pol", 12u8), ("hun", 12), ("ukr", 12), ("tel", 12), ("tam", 12), ("zh-Hant", 12)] {
            let norm = editorial_core::language_iso639_3_table::normalize_to_iso639_3_key(code);
            let k = if norm.is_empty() { code } else { norm };
            let r = editorial_core::language_iso639_3_table::classify_by_iso639_3_primary_key(k).0;
            assert_ne!(r, forbidden_region, "{} fell back to Oceania region 12", code);
        }

        // SLICE-HIG17B-12: BiDi <bdi> isolation, unit unification (>= 1024 KB -> MB), zero override chars
        let mixed = "<p>تحميل PDF بحجم 1154 KB أو (39.5 MB) · (MAT 5:1-12)</p>";
        let iso = isolate_bidi_inline_html(mixed);
        assert!(iso.contains("<bdi dir=\"ltr\">PDF</bdi>"));
        assert!(iso.contains("<bdi dir=\"ltr\">1.1 MB</bdi>"));
        assert!(iso.contains("<bdi dir=\"ltr\">(39.5 MB)</bdi>"));
        assert!(iso.contains("<bdi dir=\"ltr\">(MAT 5:1-12)</bdi>"));
        assert!(!iso.chars().any(|c| matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')));
    }

    #[test]
    fn test_archive_evangelios_v2_filters_engine_rev_1() {
        let tmp = tempfile::tempdir().unwrap();
        let data_dir = tmp.path().join("web/data");
        fs::create_dir_all(&data_dir).unwrap();
        fs::write(
            data_dir.join("archive_evangelios_v2.json"),
            r#"{
              "languages": {
                "es": {
                  "MRK": {
                    "book": "MRK",
                    "identifier": "old-v1",
                    "archive_item_url": "https://archive.org/details/old-v1",
                    "archive_pdf_url": "https://archive.org/download/old-v1/old.pdf",
                    "bytes": 1000,
                    "sha256": "aaa",
                    "total_pages": 10,
                    "engine_rev": 1
                  },
                  "MAT": {
                    "book": "MAT",
                    "identifier": "omitted-rev",
                    "archive_item_url": "https://archive.org/details/omitted",
                    "archive_pdf_url": "https://archive.org/download/omitted/omitted.pdf",
                    "bytes": 1000,
                    "sha256": "bbb",
                    "total_pages": 12
                  },
                  "LUK": {
                    "book": "LUK",
                    "identifier": "v2-ok",
                    "archive_item_url": "https://archive.org/details/v2-ok",
                    "archive_pdf_url": "https://archive.org/download/v2-ok/v2.pdf",
                    "bytes": 2000,
                    "sha256": "ccc",
                    "total_pages": 20,
                    "engine_rev": 2
                  }
                },
                "en": {
                  "MRK": {
                    "book": "MRK",
                    "identifier": "en-v1-only",
                    "archive_item_url": "https://archive.org/details/en-v1",
                    "archive_pdf_url": "https://archive.org/download/en-v1/en.pdf",
                    "bytes": 1000,
                    "sha256": "ddd",
                    "total_pages": 10,
                    "engine_rev": 1
                  }
                }
              }
            }"#,
        )
        .unwrap();

        let filtered = load_archive_evangelios_v2(tmp.path());
        assert!(!filtered.contains_key("en"), "lang with only engine_rev=1 must be dropped");
        let es = filtered.get("es").expect("es with engine_rev=2 must remain");
        assert!(!es.contains_key("MRK"));
        assert!(!es.contains_key("MAT"));
        assert_eq!(es.get("LUK").expect("LUK v2").engine_rev, 2);
    }

    #[test]
    fn test_evangelios_v2_archive_prefix_matches_canonical_slug() {
        let root = editorial_core::language::resolve_workspace_root();
        let specs = collect_active_landing_specs(&root).expect("active specs");
        let es_spec = specs.iter().find(|s| s.lang == "es").expect("es spec");
        let mut eva = std::collections::BTreeMap::new();
        eva.insert(
            "MRK".to_string(),
            ArchiveEvangeliosV2Entry {
                book: "MRK".to_string(),
                identifier: "ekovoz-evangelios-es".to_string(),
                archive_item_url: "https://archive.org/details/ekovoz-evangelios-es".to_string(),
                archive_pdf_url: "https://archive.org/download/ekovoz-evangelios-es/ekovoz_evangelios_es_mrk_a4.pdf".to_string(),
                bytes: 120_000,
                sha256: "abc".to_string(),
                total_pages: 34,
                is_portion: false,
                engine_rev: 2,
            },
        );
        let html = crate::seo_landings_html::render_capsule_html_with_evangelios(
            es_spec,
            "https://ekovoz.github.io",
            &[],
            specs.len(),
            None,
            None,
            Some(&eva),
            None,
        );
        assert!(html.contains("ekovoz-evangelios-es"), "Debe incluir identificador canónico ekovoz-evangelios-es");
        assert!(!html.contains("ekovoz-evangelios-v2-"), "No debe emitir prefijo obsoleto ekovoz-evangelios-v2-");
    }

    #[test]
    fn test_load_archive_felices_and_capsule_button_under_budget() {
        let tmp = tempfile::tempdir().unwrap();
        let data_dir = tmp.path().join("web/data");
        fs::create_dir_all(&data_dir).unwrap();
        fs::write(
            data_dir.join("archive_felices.json"),
            r#"{"schema":"ekovoz-archive-felices-v1","total_languages":1,"items":{"es":{"identifier":"ekovoz-felices-es","item_url":"https://archive.org/details/ekovoz-felices-es","booklet_url":"https://archive.org/download/ekovoz-felices-es/felices-es-v2-booklet-a4.pdf","sheets_url":"https://archive.org/download/ekovoz-felices-es/felices-es-v2-sheets-a4.pdf","booklet_bytes":7530038,"sheets_bytes":7521273}}}"#,
        )
        .unwrap();
        let loaded = load_archive_felices(tmp.path());
        let es = loaded.get("es").expect("must parse es Felices entry");
        let spec = LandingSpec {
            lang: "es".to_string(),
            iso3: "spa".to_string(),
            autonym: "Español".to_string(),
            english_name: "Spanish".to_string(),
            translation_name: "Español Siglo XXI".to_string(),
            spdx_license: "CC-BY-SA-4.0".to_string(),
            tier: 1,
            macro_region_id: 1,
            script: "Latn".to_string(),
            l1_speakers: 485_000_000,
            pack_bytes: 1_149_181,
            sha256_prefix: "0056fcd3".to_string(),
            books_count: 66,
            verses_count: 31102,
            first_book: "JHN".to_string(),
            first_chapter: 1,
            available_books: vec!["GEN".to_string(), "MAT".to_string(), "JHN".to_string()],
            excerpts: vec![("JHN 1:1".to_string(), "En el principio".to_string())],
        };
        let html = crate::seo_landings_html::render_capsule_html_with_evangelios(
            &spec,
            "https://ekovoz.github.io",
            &[],
            262,
            None,
            None,
            None,
            Some(es),
        );
        assert!(html.contains(&es.sheets_url), "SEO capsule must link Archive.org Felices sheets PDF");
        assert!(html.len() <= MAX_SINGLE_LANDING_BYTES, "HTML exceeded 12288 B: {}", html.len());
    }
}
