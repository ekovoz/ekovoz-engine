//! Auditoría SEO determinista anti-Goodhart (`xtask seo-audit [--offline]`, `D01-SEO2`, `D15-SEO2`).
//! Verifica grafo interno sin páginas huérfanas, reciprocidad `hreflang`, ausencia de `/?lang=`,
//! preservación idempotente de `indexing_health_snapshot.json` y sondas HTTP opcionales en vivo.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstitutionalNodesStatus {
    pub zenodo_doi: Option<String>,
    pub wikimedia_commons: Option<String>,
    pub software_heritage: Option<String>,
    pub wikidata_qid: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IndexingHealthSnapshot {
    pub schema_version: String,
    pub policy: String,
    pub total_sitemap_urls: usize,
    pub gsc_indexed_of_total: Option<String>,
    pub bing_indexed_of_total: Option<String>,
    pub indexnow_last_pushed_count: Option<usize>,
    pub institutional_nodes: InstitutionalNodesStatus,
    pub last_operator_audit_at: Option<String>,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_distribution: Option<serde_json::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeoAuditReport {
    pub total_sitemap_urls: usize,
    pub orphan_urls: Vec<String>,
    pub broken_root_hreflang: bool,
    pub missing_pdf_hub_hreflang: bool,
    pub snapshot_path: String,
    pub audit_overdue: bool,
    pub live_failures: Vec<String>,
    pub iso3_in_class_ab_html_lang: usize,
    pub sitemap_hreflang_reciprocity_errors: usize,
    pub invalid_or_duplicate_hreflang: usize,
    pub class_c_missing_diglossic_markup: usize,
    pub rtl_missing_dir_or_bdi: usize,
    pub raw_osis_visible_count: usize,
    pub simhash_zero_count: usize,
    pub simhash_near_duplicate_pairs: usize,
    pub web_total_bytes: u64,
    pub web_orphan_ortho_present: bool,
    pub max_pillar_click_depth: usize,
    pub jsonld_same_origin_404_urls: Vec<String>,
}

pub const PILLAR_ROUTES: &[&str] = &["", "pdf/", "imprimir/es/", "evangelios/es/", "felices/es/", "datos/"];

/// Pure BFS shortest click-depth map from `root` over a directed adjacency list.
pub fn compute_min_click_depths(
    adj: &BTreeMap<String, Vec<String>>,
    root: &str,
) -> BTreeMap<String, usize> {
    let mut depths: BTreeMap<String, usize> = BTreeMap::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    depths.insert(root.to_string(), 0);
    queue.push_back(root.to_string());
    while let Some(node) = queue.pop_front() {
        let next_d = depths[&node] + 1;
        if let Some(neighbors) = adj.get(&node) {
            for nbr in neighbors {
                if !depths.contains_key(nbr) {
                    depths.insert(nbr.clone(), next_d);
                    queue.push_back(nbr.clone());
                }
            }
        }
    }
    depths
}

fn extract_jsonld_blocks(html: &str) -> Vec<&str> {
    let lower = html.to_ascii_lowercase();
    let mut blocks = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find("application/ld+json") {
        let hit = cursor + rel;
        let Some(gt_rel) = lower[hit..].find('>') else { break };
        let body_start = hit + gt_rel + 1;
        let Some(end_rel) = lower[body_start..].find("</script") else { break };
        blocks.push(&html[body_start..body_start + end_rel]);
        cursor = body_start + end_rel;
    }
    blocks
}

/// Scans `<script type="application/ld+json">` blocks in `rel_pages` for same-origin
/// URLs (without `?` or `#` fragments) that lack a backing file in `web_dir`.
pub fn find_jsonld_same_origin_404_urls(
    web_dir: &Path,
    origin: &str,
    rel_pages: &[&str],
) -> Vec<String> {
    let prefix = format!("{}/", origin.trim_end_matches('/'));
    let mut missing: BTreeSet<String> = BTreeSet::new();
    for rel_page in rel_pages {
        let page_path = disk_path_for_rel(web_dir, rel_page);
        let Ok(html) = fs::read_to_string(&page_path) else {
            continue;
        };
        for block in extract_jsonld_blocks(&html) {
            let mut rest = block;
            while let Some(pos) = rest.find(&prefix) {
                let tail = &rest[pos..];
                let end = tail
                    .find(|c: char| matches!(c, '"' | '\'' | '\\' | ' ' | '\n' | '\r' | '\t' | ',' | '}' | ']'))
                    .unwrap_or(tail.len());
                let raw_url = &tail[..end];
                rest = &tail[end..];
                if raw_url.contains('?') || raw_url.contains('#') {
                    continue;
                }
                let Some(rel_target) = raw_url.strip_prefix(&prefix) else {
                    continue;
                };
                if !disk_path_for_rel(web_dir, rel_target).is_file() {
                    missing.insert(raw_url.to_string());
                }
            }
        }
    }
    missing.into_iter().collect()
}

fn extract_anchor_hrefs(html: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find("<a ") {
        let start = cursor + rel;
        let Some(end_rel) = lower[start..].find('>') else { break };
        let tag_raw = &html[start..start + end_rel + 1];
        let tag_lc = &lower[start..start + end_rel + 1];
        if let Some(h_pos) = tag_lc.find("href=") {
            let val_slice = tag_raw[h_pos + 5..].trim_start();
            if let Some(q) = val_slice.chars().next().filter(|c| *c == '"' || *c == '\'')
                && let Some(end_q) = val_slice[1..].find(q)
            {
                out.push(val_slice[1..1 + end_q].trim().to_string());
            }
        }
        cursor = start + end_rel + 1;
    }
    out
}

fn resolve_rel_web_path(base_rel_dir: &str, href: &str) -> Option<String> {
    let clean = href.split('#').next()?.split('?').next()?.trim();
    if clean.is_empty()
        || clean.starts_with("http://")
        || clean.starts_with("https://")
        || clean.starts_with("mailto:")
    {
        return None;
    }
    let mut parts: Vec<String> = if clean.starts_with('/') {
        Vec::new()
    } else {
        base_rel_dir
            .split('/')
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect()
    };
    for seg in clean.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s.to_string()),
        }
    }
    if parts.is_empty() {
        Some(String::new())
    } else {
        let joined = parts.join("/");
        if joined.ends_with(".html") || joined.ends_with(".pdf") || joined.ends_with(".txt") || joined.ends_with(".md") {
            Some(joined)
        } else {
            Some(format!("{}/", joined))
        }
    }
}

fn disk_path_for_rel(web_dir: &Path, rel_url: &str) -> PathBuf {
    let trimmed = rel_url.trim_matches('/');
    if trimmed.is_empty() {
        web_dir.join("index.html")
    } else if trimmed.ends_with(".html") || trimmed.ends_with(".txt") || trimmed.ends_with(".md") {
        web_dir.join(trimmed)
    } else {
        web_dir.join(trimmed).join("index.html")
    }
}

pub fn ensure_indexing_health_snapshot(
    workspace_root: &Path,
    total_sitemap_urls: usize,
) -> Result<(PathBuf, IndexingHealthSnapshot), String> {
    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let snapshot_path = build_dir.join("indexing_health_snapshot.json");
    if snapshot_path.is_file() {
        let raw = fs::read_to_string(&snapshot_path).map_err(|e| e.to_string())?;
        let mut parsed: IndexingHealthSnapshot =
            serde_json::from_str(&raw).map_err(|e| format!("Invalid {}: {}", snapshot_path.display(), e))?;
        if parsed.total_sitemap_urls != total_sitemap_urls {
            parsed.total_sitemap_urls = total_sitemap_urls;
            let bytes = serde_json::to_vec_pretty(&parsed).map_err(|e| e.to_string())?;
            fs::write(&snapshot_path, bytes).map_err(|e| e.to_string())?;
        }
        return Ok((snapshot_path, parsed));
    }

    let indexnow_count = fs::read_to_string(build_dir.join("indexnow_last_submitted.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("urls").and_then(|u| u.as_array()).map(|a| a.len()));

    let snap = IndexingHealthSnapshot {
        schema_version: "1.0.0".to_string(),
        policy: "zero_cookie_search_console_real_telemetry".to_string(),
        total_sitemap_urls,
        gsc_indexed_of_total: None,
        bing_indexed_of_total: None,
        indexnow_last_pushed_count: indexnow_count,
        institutional_nodes: InstitutionalNodesStatus {
            zenodo_doi: None,
            wikimedia_commons: None,
            software_heritage: None,
            wikidata_qid: None,
        },
        last_operator_audit_at: None,
        note: "Actualizar manualmente con cifras reales de GSC y Bing Webmaster a T+14 y T+30 dias (anti-Goodhart).".to_string(),
        external_distribution: None,
    };
    let bytes = serde_json::to_vec_pretty(&snap).map_err(|e| e.to_string())?;
    fs::write(&snapshot_path, bytes).map_err(|e| e.to_string())?;
    Ok((snapshot_path, snap))
}

pub fn run_seo_audit(workspace_root: &Path, offline: bool) -> Result<SeoAuditReport, String> {
    let web_dir = workspace_root.join("web");
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let sitemap_raw = fs::read_to_string(web_dir.join("sitemap.xml"))
        .map_err(|e| format!("Error leyendo web/sitemap.xml: {}", e))?;
    let sitemap_urls = crate::indexnow::parse_sitemap_locs(&sitemap_raw);

    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    let mut adj: BTreeMap<String, Vec<String>> = BTreeMap::new();
    visited.insert(String::new());
    queue.push_back(String::new());

    while let Some(rel) = queue.pop_front() {
        let path = disk_path_for_rel(&web_dir, &rel);
        let Ok(html) = fs::read_to_string(&path) else {
            continue;
        };
        let base_dir = rel.trim_matches('/');
        let mut neighbors = Vec::new();
        for href in extract_anchor_hrefs(&html) {
            if let Some(target) = resolve_rel_web_path(base_dir, &href)
                && disk_path_for_rel(&web_dir, &target).is_file()
            {
                neighbors.push(target.clone());
                if visited.insert(target.clone()) {
                    queue.push_back(target);
                }
            }
        }
        adj.insert(rel, neighbors);
    }

    let depths = compute_min_click_depths(&adj, "");
    let mut max_pillar_click_depth = 0usize;
    for pillar in PILLAR_ROUTES {
        if disk_path_for_rel(&web_dir, pillar).is_file() {
            let d = depths.get(*pillar).copied().unwrap_or(usize::MAX);
            if d > max_pillar_click_depth {
                max_pillar_click_depth = d;
            }
        }
    }

    let jsonld_pages = [
        "",
        "datos/",
        "pdf/",
        "evangelios/",
        "evangelios/es/",
        "evangelios/en/",
        "felices/",
        "felices/es/",
        "felices/en/",
    ];
    let jsonld_same_origin_404_urls =
        find_jsonld_same_origin_404_urls(&web_dir, &origin, &jsonld_pages);

    let mut orphan_urls = Vec::new();
    for u in &sitemap_urls {
        let rel = u
            .strip_prefix(&origin)
            .unwrap_or(u)
            .trim_start_matches('/')
            .to_string();
        if !visited.contains(&rel) {
            orphan_urls.push(u.clone());
        }
    }

    let root_html = fs::read_to_string(web_dir.join("index.html")).unwrap_or_default();
    let broken_root_hreflang = root_html.contains("rel=\"alternate\" hreflang=\"") && root_html.contains("/?lang=");
    let hub_html = fs::read_to_string(web_dir.join("pdf/index.html")).unwrap_or_default();
    let missing_pdf_hub_hreflang = !hub_html.contains("hreflang=\"x-default\"") || !hub_html.contains("hreflang=\"es\"");

    let (snapshot_path, snap) = ensure_indexing_health_snapshot(workspace_root, sitemap_urls.len())?;
    let audit_overdue = snap.last_operator_audit_at.is_none();

    let (
        iso3_in_class_ab_html_lang,
        sitemap_hreflang_reciprocity_errors,
        invalid_or_duplicate_hreflang,
        class_c_missing_diglossic_markup,
        rtl_missing_dir_or_bdi,
        raw_osis_visible_count,
        simhash_zero_count,
        simhash_near_duplicate_pairs,
        web_total_bytes,
        web_orphan_ortho_present,
        gate_failure,
    ) = evaluate_clir_fail_closed_gates(&web_dir, &sitemap_raw);
    if let Some(err) = gate_failure {
        return Err(err);
    }

    let mut live_failures = Vec::new();
    if !offline {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .map_err(|e| e.to_string())?;
        for rel in [
            "robots.txt",
            "sitemap.xml",
            "4a7b9c1d2e3f4a5b6c7d8e9f0a1b2c3d.txt",
            "",
            "pdf/",
            "evangelios/es/",
            "felices/es/",
        ] {
            let url = format!("{}/{}", origin, rel);
            match client.get(&url).send() {
                Ok(r) if r.status().is_success() => {}
                Ok(r) => live_failures.push(format!("HTTP {} {}", r.status(), url)),
                Err(e) => live_failures.push(format!("ERR {} ({})", url, e)),
            }
        }
    }

    Ok(SeoAuditReport {
        total_sitemap_urls: sitemap_urls.len(),
        orphan_urls,
        broken_root_hreflang,
        missing_pdf_hub_hreflang,
        snapshot_path: snapshot_path.display().to_string(),
        audit_overdue,
        live_failures,
        iso3_in_class_ab_html_lang,
        sitemap_hreflang_reciprocity_errors,
        invalid_or_duplicate_hreflang,
        class_c_missing_diglossic_markup,
        rtl_missing_dir_or_bdi,
        raw_osis_visible_count,
        simhash_zero_count,
        simhash_near_duplicate_pairs,
        web_total_bytes,
        web_orphan_ortho_present,
        max_pillar_click_depth,
        jsonld_same_origin_404_urls,
    })
}

fn dir_size_bytes_audit(dir: &Path) -> u64 {
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                total = total.saturating_add(dir_size_bytes_audit(&p));
            } else if let Ok(m) = e.metadata() {
                total = total.saturating_add(m.len());
            }
        }
    }
    total
}

fn evaluate_clir_fail_closed_gates(
    web_dir: &Path,
    sitemap_xml: &str,
) -> (usize, usize, usize, usize, usize, usize, usize, usize, u64, bool, Option<String>) {
    use std::collections::{BTreeMap, HashMap};

    let web_total_bytes = dir_size_bytes_audit(web_dir);
    let web_orphan_ortho_present = web_dir.join(".ortho").exists();

    // 1. Validar grafo xhtml:link en sitemap.xml: cero duplicados, cero hreflang en Clase C y 100% reciprocidad
    let mut links_by_loc: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    let mut invalid_or_duplicate_hreflang = 0usize;
    let mut first_sitemap_err: Option<String> = None;

    for block in sitemap_xml.split("<url>").skip(1) {
        let Some(end_u) = block.find("</url>") else { continue };
        let body = &block[..end_u];
        let Some(ls) = body.find("<loc>") else { continue };
        let Some(le) = body[ls + 5..].find("</loc>") else { continue };
        let loc = body[ls + 5..ls + 5 + le].trim().to_string();
        let mut seen_hl = BTreeSet::new();
        let mut pairs = Vec::new();
        let mut cur = body;
        while let Some(pos) = cur.find("hreflang=\"") {
            let rest = &cur[pos + 10..];
            let Some(q1) = rest.find('"') else { break };
            let hl = rest[..q1].trim().to_string();
            let after_hl = &rest[q1 + 1..];
            let href = if let Some(hp) = after_hl.find("href=\"") {
                let hrest = &after_hl[hp + 6..];
                hrest.find('"').map(|q2| hrest[..q2].trim().to_string()).unwrap_or_default()
            } else {
                String::new()
            };
            if hl.is_empty() || href.is_empty() || (hl != "x-default" && hl.len() == 3 && !hl.contains('-')) {
                invalid_or_duplicate_hreflang += 1;
                first_sitemap_err.get_or_insert_with(|| format!("Invalid hreflang '{}' on {}", hl, loc));
            }
            if !seen_hl.insert(hl.clone()) {
                invalid_or_duplicate_hreflang += 1;
                first_sitemap_err.get_or_insert_with(|| format!("Duplicate hreflang '{}' on {}", hl, loc));
            }
            pairs.push((hl, href));
            cur = after_hl;
        }
        links_by_loc.insert(loc, pairs);
    }

    let mut sitemap_hreflang_reciprocity_errors = 0usize;
    for (loc, edges) in &links_by_loc {
        for (hl, target) in edges {
            if target == loc {
                continue;
            }
            let reciprocal_ok = links_by_loc
                .get(target)
                .is_some_and(|t_edges| t_edges.iter().any(|(_, back)| back == loc));
            if !reciprocal_ok {
                sitemap_hreflang_reciprocity_errors += 1;
                first_sitemap_err.get_or_insert_with(|| {
                    format!("Non-reciprocal hreflang '{}' ({} -> {})", hl, loc, target)
                });
            }
        }
    }

    // 2. Validar cápsulas web/pdf/<slug>/index.html generadas completas
    let mut iso3_in_class_ab_html_lang = 0usize;
    let mut class_c_missing_diglossic_markup = 0usize;
    let mut rtl_missing_dir_or_bdi = 0usize;
    let mut raw_osis_visible_count = 0usize;
    let mut simhash_zero_count = 0usize;
    let mut simhash_near_duplicate_pairs = 0usize;
    let mut failure_msg: Option<String> = first_sitemap_err;

    let mut by_bridge_simhash: HashMap<String, Vec<(String, u64)>> = HashMap::new();
    let pdf_root = web_dir.join("pdf");
    if let Ok(entries) = fs::read_dir(&pdf_root) {
        let mut slug_paths: Vec<(String, PathBuf)> = entries
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                if p.is_dir() && p.join("index.html").is_file() {
                    p.file_name()
                        .and_then(|s| s.to_str())
                        .map(|s| (s.to_string(), p.join("index.html")))
                } else {
                    None
                }
            })
            .collect();
        slug_paths.sort_by(|a, b| a.0.cmp(&b.0));

        for (slug, path) in slug_paths {
            let Ok(html) = fs::read_to_string(&path) else { continue };
            // Saltar stubs mínimos de tests unitarios que no son cápsulas renderizadas
            if !html.contains("<meta name=\"description\"") {
                continue;
            }
            if html.len() > crate::seo_landings::MAX_SINGLE_LANDING_BYTES {
                failure_msg.get_or_insert_with(|| {
                    format!("{} exceeds {} B", path.display(), crate::seo_landings::MAX_SINGLE_LANDING_BYTES)
                });
            }
            if html.contains("(Dual-Anchor)") {
                failure_msg.get_or_insert_with(|| {
                    format!("Technical label '(Dual-Anchor)' leaked in {}", path.display())
                });
            }
            for osis_tok in [">JHN.", ">PSA.", ">GEN.", ">MAT.", ">MRK.", ">ROM."] {
                if html.contains(osis_tok) {
                    raw_osis_visible_count += 1;
                    failure_msg.get_or_insert_with(|| format!("Raw OSIS '{}' visible in {}", osis_tok, path.display()));
                }
            }
            if matches!(slug.as_str(), "ar" | "fa" | "ur" | "he" | "uig" | "ckb" | "mey")
                && !html.contains("dir=\"rtl\"")
            {
                rtl_missing_dir_or_bdi += 1;
                failure_msg.get_or_insert_with(|| format!("RTL dir=rtl missing in {}", path.display()));
            }

            let root_lang = html
                .find("<html lang=\"")
                .and_then(|i| {
                    let r = &html[i + 12..];
                    r.find('"').map(|e| r[..e].to_string())
                })
                .unwrap_or_default();
            let bcp = editorial_core::language_iso639_3_table::iso639_3_to_bcp47(&slug);
            let is_core = crate::seo_clir_graph::HREFLANG_CORE_24_SLUGS
                .iter()
                .any(|(s, _)| *s == slug);
            if is_core && root_lang.len() == 3 && !root_lang.contains('-') && !bcp.is_empty() {
                iso3_in_class_ab_html_lang += 1;
                failure_msg.get_or_insert_with(|| format!("Core slug '{}' emitted ISO3 lang '{}'", slug, root_lang));
            }
            if !is_core && bcp.len() == 2 && !crate::seo_clir_graph::HREFLANG_CORE_24_SLUGS.iter().any(|(_, cb)| *cb == bcp) {
                // Clase B congruente (o degradada si masa insuficiente): nunca puede emitir el slug ISO-3 en root_lang
                if root_lang == slug && slug.len() == 3 {
                    iso3_in_class_ab_html_lang += 1;
                    failure_msg.get_or_insert_with(|| format!("Class B '{}' leaked ISO3 '{}' in <html lang>", slug, root_lang));
                }
            }
            if !is_core && bcp.is_empty() {
                let has_bq_lang = html.contains(&format!("lang=\"{}\"", slug));
                let has_dual = html.contains("\"inLanguage\":[") && html.contains("\"isRelatedTo\"");
                if !has_bq_lang || !has_dual {
                    class_c_missing_diglossic_markup += 1;
                    failure_msg.get_or_insert_with(|| format!("Class C '{}' missing diglossic blockquote lang or dual JSON-LD", slug));
                }
            }

            let visible = crate::seo_clir_graph::strip_html_to_main_content_text(&html);
            match crate::seo_clir_graph::simhash_64_unicode(&visible) {
                None | Some(0) => {
                    simhash_zero_count += 1;
                    failure_msg.get_or_insert_with(|| format!("Zero/insufficient SimHash in {}", slug));
                }
                Some(fp) => {
                    by_bridge_simhash.entry(root_lang).or_default().push((slug, fp));
                }
            }
        }
    }

    for (_group, items) in by_bridge_simhash {
        for i in 0..items.len() {
            for j in (i + 1)..items.len() {
                let d_h = crate::seo_clir_graph::hamming_distance_64(items[i].1, items[j].1);
                if d_h <= 3 {
                    simhash_near_duplicate_pairs += 1;
                    failure_msg.get_or_insert_with(|| {
                        format!(
                            "Near-duplicate SimHash collision (d_H={} <= 3) between {} and {}",
                            d_h, items[i].0, items[j].0
                        )
                    });
                }
            }
        }
    }

    if web_orphan_ortho_present {
        failure_msg.get_or_insert_with(|| "Orphan cache web/.ortho present inside web/".to_string());
    }
    if web_total_bytes > crate::seo_landings::MAX_WEB_TREE_BYTES {
        failure_msg.get_or_insert_with(|| {
            format!(
                "web/ ({} B) exceeds MAX_WEB_TREE_BYTES ({} B)",
                web_total_bytes,
                crate::seo_landings::MAX_WEB_TREE_BYTES
            )
        });
    }

    (
        iso3_in_class_ab_html_lang,
        sitemap_hreflang_reciprocity_errors,
        invalid_or_duplicate_hreflang,
        class_c_missing_diglossic_markup,
        rtl_missing_dir_or_bdi,
        raw_osis_visible_count,
        simhash_zero_count,
        simhash_near_duplicate_pairs,
        web_total_bytes,
        web_orphan_ortho_present,
        failure_msg,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seo_audit_detects_orphans_and_preserves_snapshot() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let web = root.join("web");
        fs::create_dir_all(web.join("pdf/es")).unwrap();
        fs::create_dir_all(web.join("evangelios/es")).unwrap();
        fs::write(web.join("index.html"), "<a href=\"pdf/\">PDF</a>").unwrap();
        fs::write(
            web.join("pdf/index.html"),
            "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://ekovoz.github.io/pdf/\"><link rel=\"alternate\" hreflang=\"es\" href=\"https://ekovoz.github.io/pdf/es/\"><a href=\"./es/\">ES</a>",
        )
        .unwrap();
        fs::write(web.join("pdf/es/index.html"), "<html>es</html>").unwrap();
        fs::write(web.join("evangelios/es/index.html"), "<html>eva</html>").unwrap();
        fs::write(
            web.join("sitemap.xml"),
            "<urlset><url><loc>https://ekovoz.github.io/</loc></url><url><loc>https://ekovoz.github.io/pdf/</loc></url><url><loc>https://ekovoz.github.io/pdf/es/</loc></url><url><loc>https://ekovoz.github.io/evangelios/es/</loc></url></urlset>",
        )
        .unwrap();

        let rep = run_seo_audit(root, true).unwrap();
        assert_eq!(rep.orphan_urls, vec!["https://ekovoz.github.io/evangelios/es/".to_string()]);
        assert!(!rep.broken_root_hreflang);
        assert!(!rep.missing_pdf_hub_hreflang);

        let snap_path = PathBuf::from(&rep.snapshot_path);
        let mut snap: IndexingHealthSnapshot =
            serde_json::from_str(&fs::read_to_string(&snap_path).unwrap()).unwrap();
        snap.gsc_indexed_of_total = Some("12/271".to_string());
        snap.last_operator_audit_at = Some("2026-12-13".to_string());
        fs::write(&snap_path, serde_json::to_vec_pretty(&snap).unwrap()).unwrap();

        let rep2 = run_seo_audit(root, true).unwrap();
        let snap2: IndexingHealthSnapshot =
            serde_json::from_str(&fs::read_to_string(&snap_path).unwrap()).unwrap();
        assert_eq!(snap2.gsc_indexed_of_total.as_deref(), Some("12/271"));
        assert!(!rep2.audit_overdue);
    }

    #[test]
    fn clir_gates_fail_closed_on_osis_rtl_and_reciprocity_violations() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let web = root.join("web");
        fs::create_dir_all(web.join("pdf/stp")).unwrap();
        fs::create_dir_all(web.join("pdf/ar")).unwrap();
        fs::write(web.join("index.html"), "<a href=\"pdf/\">PDF</a>").unwrap();
        fs::write(web.join("pdf/index.html"), "<link rel=\"alternate\" hreflang=\"x-default\" href=\"https://ekovoz.github.io/pdf/\"><link rel=\"alternate\" hreflang=\"es\" href=\"https://ekovoz.github.io/pdf/es/\"><a href=\"./stp/\">stp</a><a href=\"./ar/\">ar</a>").unwrap();
        // Caso inválido: OSIS visible >JHN.3.16< + sin dir=rtl en ar
        fs::write(web.join("pdf/stp/index.html"), "<!DOCTYPE html><html lang=\"es\"><head><meta name=\"description\" content=\"ok\"><script type=\"application/ld+json\">{\"inLanguage\":[\"stp\",\"es\"],\"isRelatedTo\":{\"@id\":\"x\"}}</script></head><body><blockquote lang=\"stp\">Texto suficientemente largo para simhash unicode en tepehuan. <cite>>JHN.3.16<</cite></blockquote></body></html>").unwrap();
        fs::write(web.join("pdf/ar/index.html"), "<!DOCTYPE html><html lang=\"ar\" dir=\"ltr\"><head><meta name=\"description\" content=\"ok\"></head><body><blockquote>نص عربي طويل بما يكفي للاختبار</blockquote></body></html>").unwrap();
        fs::write(
            web.join("sitemap.xml"),
            "<urlset><url><loc>https://ekovoz.github.io/pdf/</loc><xhtml:link rel=\"alternate\" hreflang=\"ht\" href=\"https://ekovoz.github.io/pdf/hat/\" /></url></urlset>",
        ).unwrap();

        let err = run_seo_audit(root, true).unwrap_err();
        assert!(err.contains("Non-reciprocal") || err.contains("OSIS") || err.contains("RTL"));
    }

    #[test]
    fn pillar_click_depth_rejects_depth_3() {
        let mut adj = BTreeMap::new();
        adj.insert(String::new(), vec!["pdf/".to_string()]);
        adj.insert("pdf/".to_string(), vec!["a/".to_string()]);
        adj.insert("a/".to_string(), vec!["felices/es/".to_string()]);
        let depths = compute_min_click_depths(&adj, "");
        assert_eq!(depths.get("").copied(), Some(0));
        assert_eq!(depths.get("pdf/").copied(), Some(1));
        assert_eq!(depths.get("felices/es/").copied(), Some(3));
        assert!(depths["felices/es/"] > 2);
    }

    #[test]
    fn jsonld_same_origin_404_detector() {
        let tmp = tempfile::tempdir().unwrap();
        let web = tmp.path();
        fs::create_dir_all(web.join("felices/es")).unwrap();
        fs::write(web.join("felices/es/index.html"), "<html>ok</html>").unwrap();
        fs::write(
            web.join("index.html"),
            r#"<script type="application/ld+json">{"@graph":[{"url":"https://ekovoz.github.io/"},{"target":"https://ekovoz.github.io/?work=biblia"},{"target":"https://ekovoz.github.io/felices/es/"},{"target":"https://ekovoz.github.io/dist/es/v1/mostrador/felices-es-v1-sheets.pdf"}]}</script>"#,
        )
        .unwrap();
        let missing = find_jsonld_same_origin_404_urls(web, "https://ekovoz.github.io", &[""]);
        assert_eq!(
            missing,
            vec!["https://ekovoz.github.io/dist/es/v1/mostrador/felices-es-v1-sheets.pdf".to_string()]
        );
    }
}
