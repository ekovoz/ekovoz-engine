//! Auditoría SEO determinista anti-Goodhart (`xtask seo-audit [--offline]`, `D01-SEO2`, `D15-SEO2`).
//! Verifica grafo interno sin páginas huérfanas, reciprocidad `hreflang`, ausencia de `/?lang=`,
//! preservación idempotente de `indexing_health_snapshot.json` y sondas HTTP opcionales en vivo.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};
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
    visited.insert(String::new());
    queue.push_back(String::new());

    while let Some(rel) = queue.pop_front() {
        let path = disk_path_for_rel(&web_dir, &rel);
        let Ok(html) = fs::read_to_string(&path) else {
            continue;
        };
        let base_dir = rel.trim_matches('/');
        for href in extract_anchor_hrefs(&html) {
            if let Some(target) = resolve_rel_web_path(base_dir, &href)
                && disk_path_for_rel(&web_dir, &target).is_file()
                && visited.insert(target.clone())
            {
                queue.push_back(target);
            }
        }
    }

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

    let mut live_failures = Vec::new();
    if !offline {
        let client = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(12))
            .build()
            .map_err(|e| e.to_string())?;
        for rel in [
            "robots.txt",
            "sitemap_index.xml",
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
    })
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
}
