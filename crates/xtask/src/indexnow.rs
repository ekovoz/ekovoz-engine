use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::fs;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const INDEXNOW_KEY: &str = "4a7b9c1d2e3f4a5b6c7d8e9f0a1b2c3d";
pub const INDEXNOW_ENDPOINT: &str = "https://api.indexnow.org/indexnow";

#[derive(Serialize)]
struct IndexNowPayload<'a> {
    host: &'a str,
    key: &'a str,
    #[serde(rename = "keyLocation")]
    key_location: &'a str,
    #[serde(rename = "urlList")]
    url_list: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct IndexNowSubmittedState {
    host: String,
    #[serde(default)]
    urls: Vec<String>,
    #[serde(default)]
    entries: BTreeMap<String, String>,
    #[serde(default)]
    last_http_status: Option<u16>,
}

fn extract_tag_inner_ci(html: &str, open_tag: &str, close_tag: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let Some(s) = lower.find(open_tag) else {
        return String::new();
    };
    let rest = &html[s + open_tag.len()..];
    let Some(gt) = rest.find('>') else {
        return String::new();
    };
    let body_start = s + open_tag.len() + gt + 1;
    let Some(e) = lower[body_start..].find(close_tag) else {
        return String::new();
    };
    html[body_start..body_start + e].trim().to_string()
}

fn strip_tags_and_blocks(html: &str) -> String {
    let mut cleaned = html.to_string();
    for tag in ["script", "style"] {
        loop {
            let lower = cleaned.to_ascii_lowercase();
            let open = format!("<{}", tag);
            let close = format!("</{}>", tag);
            let Some(s) = lower.find(&open) else { break };
            let Some(rel_e) = lower[s..].find(&close) else { break };
            cleaned.replace_range(s..s + rel_e + close.len(), " ");
        }
    }
    let mut text = String::with_capacity(cleaned.len());
    let mut in_tag = false;
    for ch in cleaned.chars() {
        match ch {
            '<' => {
                in_tag = true;
                text.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_meta_attr(html: &str, meta_name: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find("<meta") {
        let start = cursor + rel;
        let Some(end_rel) = lower[start..].find('>') else { break };
        let tag_raw = &html[start..start + end_rel + 1];
        let tag_lc = &lower[start..start + end_rel + 1];
        let needle_dq = format!("name=\"{}\"", meta_name);
        let needle_sq = format!("name='{}'", meta_name);
        if (tag_lc.contains(&needle_dq) || tag_lc.contains(&needle_sq))
            && let Some(c_pos) = tag_lc.find("content=")
        {
            let val_slice = tag_raw[c_pos + 8..].trim_start();
            if let Some(q) = val_slice.chars().next().filter(|c| *c == '"' || *c == '\'')
                && let Some(end_q) = val_slice[1..].find(q)
            {
                return val_slice[1..1 + end_q].trim().to_string();
            }
        }
        cursor = start + end_rel + 1;
    }
    String::new()
}

fn extract_canonical_href(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut cursor = 0usize;
    while let Some(rel) = lower[cursor..].find("<link") {
        let start = cursor + rel;
        let Some(end_rel) = lower[start..].find('>') else { break };
        let tag_raw = &html[start..start + end_rel + 1];
        let tag_lc = &lower[start..start + end_rel + 1];
        if (tag_lc.contains("rel=\"canonical\"") || tag_lc.contains("rel='canonical'"))
            && let Some(h_pos) = tag_lc.find("href=")
        {
            let val_slice = tag_raw[h_pos + 5..].trim_start();
            if let Some(q) = val_slice.chars().next().filter(|c| *c == '"' || *c == '\'')
                && let Some(end_q) = val_slice[1..].find(q)
            {
                return Some(val_slice[1..1 + end_q].trim().to_string());
            }
        }
        cursor = start + end_rel + 1;
    }
    None
}

pub fn compute_html_semantic_fingerprint(html: &str, expected_url: &str) -> Option<String> {
    let robots = extract_meta_attr(html, "robots").to_ascii_lowercase();
    if robots.contains("noindex") || robots.contains("none") {
        return None;
    }
    if let Some(can) = extract_canonical_href(html)
        && can != expected_url
    {
        return None;
    }
    let title = extract_tag_inner_ci(html, "<title", "</title>");
    let desc = extract_meta_attr(html, "description");
    let main_slice = extract_tag_inner_ci(html, "<main", "</main>");
    let main_text = if main_slice.is_empty() {
        strip_tags_and_blocks(html)
    } else {
        strip_tags_and_blocks(&main_slice)
    };
    let mut hasher = Sha256::new();
    hasher.update(title.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(desc.as_bytes());
    hasher.update(b"\x1f");
    hasher.update(main_text.as_bytes());
    Some(format!("{:x}", hasher.finalize()))
}

fn resolve_web_file_for_url(web_dir: &Path, origin: &str, url: &str) -> Option<PathBuf> {
    let rel = url.strip_prefix(origin)?.trim_start_matches('/');
    if rel.is_empty() {
        Some(web_dir.join("index.html"))
    } else if rel.ends_with('/') {
        Some(web_dir.join(rel.trim_end_matches('/')).join("index.html"))
    } else {
        Some(web_dir.join(rel))
    }
}

pub fn parse_sitemap_locs(sitemap_xml: &str) -> Vec<String> {
    let mut urls = Vec::new();
    let mut cursor = sitemap_xml;
    while let Some(s) = cursor.find("<loc>") {
        let rest = &cursor[s + 5..];
        let Some(e) = rest.find("</loc>") else { break };
        let u = rest[..e].trim();
        if !u.is_empty() {
            urls.push(u.to_string());
        }
        cursor = &rest[e + 6..];
    }
    urls.sort();
    urls.dedup();
    urls
}

pub fn compute_indexnow_delta_from_sitemap(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<(String, String, Vec<String>, Vec<String>), String> {
    let (host, origin, current_urls, delta, _) =
        compute_indexnow_delta_with_fingerprints(workspace_root, web_dir)?;
    Ok((host, origin, current_urls, delta))
}

fn compute_indexnow_delta_with_fingerprints(
    workspace_root: &Path,
    web_dir: &Path,
) -> Result<(String, String, Vec<String>, Vec<String>, BTreeMap<String, String>), String> {
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let host = crate::seo_origin::resolve_canonical_host(workspace_root);
    let sitemap_raw = fs::read_to_string(web_dir.join("sitemap.xml"))
        .map_err(|e| format!("Error leyendo web/sitemap.xml: {}", e))?;
    let current_urls = parse_sitemap_locs(&sitemap_raw);
    let state_path = workspace_root.join("obras/biblia/build/indexnow_last_submitted.json");
    let prev_state = fs::read_to_string(&state_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<IndexNowSubmittedState>(&raw).ok())
        .filter(|s| s.host == host)
        .unwrap_or_default();
    let prev_urls: BTreeSet<String> = prev_state.urls.iter().cloned().collect();

    let mut next_entries = BTreeMap::new();
    let mut delta = Vec::new();
    for url in &current_urls {
        let fp = resolve_web_file_for_url(web_dir, &origin, url)
            .and_then(|p| fs::read_to_string(p).ok())
            .map(|html| compute_html_semantic_fingerprint(&html, url));
        match fp {
            Some(None) => continue,
            Some(Some(hash)) => {
                next_entries.insert(url.clone(), hash.clone());
                let changed = match prev_state.entries.get(url) {
                    Some(prev_hash) => prev_hash != &hash,
                    None => !prev_urls.contains(url),
                };
                if changed {
                    delta.push(url.clone());
                }
            }
            None => {
                next_entries.insert(url.clone(), String::new());
                if !prev_urls.contains(url) && !prev_state.entries.contains_key(url) {
                    delta.push(url.clone());
                }
            }
        }
    }
    Ok((host, origin, current_urls, delta, next_entries))
}

/// Envía exclusivamente el delta de URLs nuevas/modificadas de `web/sitemap.xml` a IndexNow (`D11-SEO`).
pub fn push_index_now_delta(
    workspace_root: &Path,
    web_dir: &Path,
    dry_run: bool,
) -> Result<usize, String> {
    let (host, origin, current_urls, delta, next_entries) =
        compute_indexnow_delta_with_fingerprints(workspace_root, web_dir)?;
    let key_file = web_dir.join(format!("{}.txt", INDEXNOW_KEY));
    fs::write(&key_file, INDEXNOW_KEY)
        .map_err(|e| format!("Error al escribir {}: {}", key_file.display(), e))?;
    let key_location = format!("{}/{}.txt", origin, INDEXNOW_KEY);

    println!(
        "  [IndexNow] Origin={} | Total sitemap={} | Delta pendiente={} | dry_run={}",
        origin,
        current_urls.len(),
        delta.len(),
        dry_run
    );
    if delta.is_empty() || dry_run {
        return Ok(delta.len());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|e| format!("Error al inicializar cliente HTTP: {}", e))?;

    let mut all_accepted = true;
    let mut last_status: Option<u16> = None;
    for batch in chunk_indexnow_batches_10000(&delta) {
        let payload = IndexNowPayload {
            host: &host,
            key: INDEXNOW_KEY,
            key_location: &key_location,
            url_list: batch,
        };
        let mut batch_ok = false;
        for attempt in 1..=3u64 {
            match client.post(INDEXNOW_ENDPOINT).json(&payload).send() {
                Ok(res) if res.status().is_success() || res.status().as_u16() == 202 => {
                    last_status = Some(res.status().as_u16());
                    println!("  [IndexNow OK] Status HTTP {}", res.status());
                    batch_ok = true;
                    break;
                }
                Ok(res) => {
                    last_status = Some(res.status().as_u16());
                    println!("  [IndexNow AVISO intento {}/3] Status {}", attempt, res.status());
                }
                Err(e) => {
                    println!("  [IndexNow AVISO intento {}/3] Sin red ({})", attempt, e);
                }
            }
            if attempt < 3 {
                std::thread::sleep(std::time::Duration::from_secs(attempt));
            }
        }
        if !batch_ok {
            all_accepted = false;
        }
    }

    if all_accepted {
        let build_dir = workspace_root.join("obras/biblia/build");
        fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
        let state = IndexNowSubmittedState {
            host,
            urls: current_urls,
            entries: next_entries,
            last_http_status: last_status,
        };
        let bytes = serde_json::to_vec_pretty(&state).map_err(|e| e.to_string())?;
        fs::write(build_dir.join("indexnow_last_submitted.json"), bytes)
            .map_err(|e| e.to_string())?;
    }

    Ok(delta.len())
}

/// Agrupa listas grandes de URLs en lotes de máximo 10,000 URLs por POST (`Decisión 47C`).
pub fn chunk_indexnow_batches_10000(urls: &[String]) -> Vec<Vec<String>> {
    urls.chunks(editorial_core::bible_constants::MAX_INDEXNOW_BATCH_URLS)
        .map(|c| c.to_vec())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use editorial_core::manifest::{WorkManifest, TranslationGate};
    use editorial_core::work::WorkMetadata;

    #[test]
    fn test_indexnow_key_and_payload_generation() {
        assert_eq!(INDEXNOW_KEY.len(), 32);
        assert!(
            INDEXNOW_KEY
                .chars()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
            "IndexNow key must be 32 lowercase hex digits"
        );

        let temp_dir = std::env::temp_dir().join("ekovoz_test_indexnow");
        fs::create_dir_all(&temp_dir).unwrap();

        let _works = [WorkMetadata {
            id: "felices".to_string(),
            title: "Los Felices".to_string(),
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
                license: None,
                translations: vec![
                    TranslationGate { lang: "es".to_string(), approved: true },
                    TranslationGate { lang: "en".to_string(), approved: true },
                ],
            },
            root_path: std::path::PathBuf::from("obras/felices"),
        }];

        let key_file = temp_dir.join(format!("{}.txt", INDEXNOW_KEY));
        fs::write(&key_file, INDEXNOW_KEY).unwrap();
        assert!(key_file.exists());
        let read_key = fs::read_to_string(&key_file).unwrap();
        assert_eq!(read_key, INDEXNOW_KEY);

        let _ = fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn test_indexnow_delta_initial_and_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let web_dir = root.join("web");
        fs::create_dir_all(root.join("obras/biblia/build")).unwrap();
        fs::create_dir_all(web_dir.join("pdf/zh-Hans")).unwrap();
        fs::write(
            web_dir.join("index.html"),
            "<html><head><title>Ekovoz</title><meta name=\"description\" content=\"D1\"><link rel=\"canonical\" href=\"https://ekovoz.github.io/\"></head><body><main>Juan 1</main></body></html>",
        )
        .unwrap();
        fs::write(
            web_dir.join("pdf/zh-Hans/index.html"),
            "<html><head><title>ZH</title><meta name=\"description\" content=\"D2\"><link rel=\"canonical\" href=\"https://ekovoz.github.io/pdf/zh-Hans/\"></head><body><main>Texto</main></body></html>",
        )
        .unwrap();
        fs::write(
            web_dir.join("sitemap.xml"),
            "<urlset><url><loc>https://ekovoz.github.io/</loc></url><url><loc>https://ekovoz.github.io/pdf/zh-Hans/</loc></url></urlset>",
        )
        .unwrap();

        let (host, origin, all_urls, delta1, entries1) =
            compute_indexnow_delta_with_fingerprints(root, &web_dir).unwrap();
        assert_eq!(host, "ekovoz.github.io");
        assert_eq!(origin, "https://ekovoz.github.io");
        assert_eq!(all_urls.len(), 2);
        assert_eq!(delta1.len(), 2);
        assert_eq!(entries1.len(), 2);

        let dry_count = push_index_now_delta(root, &web_dir, true).unwrap();
        assert_eq!(dry_count, 2);
        assert!(web_dir.join(format!("{}.txt", INDEXNOW_KEY)).is_file());

        let submitted = IndexNowSubmittedState {
            host: host.clone(),
            urls: all_urls,
            entries: entries1,
            last_http_status: Some(200),
        };
        fs::write(
            root.join("obras/biblia/build/indexnow_last_submitted.json"),
            serde_json::to_vec(&submitted).unwrap(),
        )
        .unwrap();
        let (_, _, _, delta2) = compute_indexnow_delta_from_sitemap(root, &web_dir).unwrap();
        assert!(delta2.is_empty());

        fs::write(
            web_dir.join("index.html"),
            "<html><head><title>Ekovoz</title><meta name=\"description\" content=\"D1\"><link rel=\"canonical\" href=\"https://ekovoz.github.io/\"></head><body><main>Juan 1:1-14</main></body></html>",
        )
        .unwrap();
        let (_, _, _, delta_changed) = compute_indexnow_delta_from_sitemap(root, &web_dir).unwrap();
        assert_eq!(delta_changed, vec!["https://ekovoz.github.io/".to_string()]);
    }

    #[test]
    fn test_semantic_fingerprint_skips_noindex() {
        let html = "<html><head><title>T</title><meta name=\"robots\" content=\"noindex, follow\"></head><body><main>X</main></body></html>";
        assert!(compute_html_semantic_fingerprint(html, "https://ekovoz.github.io/").is_none());
    }
}
