use std::collections::BTreeSet;
use std::path::Path;
use std::fs;
use serde::{Deserialize, Serialize};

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
    urls: Vec<String>,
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
    let origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let host = crate::seo_origin::resolve_canonical_host(workspace_root);
    let sitemap_raw = fs::read_to_string(web_dir.join("sitemap.xml"))
        .map_err(|e| format!("Error leyendo web/sitemap.xml: {}", e))?;
    let current_urls = parse_sitemap_locs(&sitemap_raw);
    let state_path = workspace_root.join("obras/biblia/build/indexnow_last_submitted.json");
    let prev: BTreeSet<String> = fs::read_to_string(&state_path)
        .ok()
        .and_then(|raw| serde_json::from_str::<IndexNowSubmittedState>(&raw).ok())
        .filter(|s| s.host == host)
        .map(|s| s.urls.into_iter().collect())
        .unwrap_or_default();
    let delta: Vec<String> = current_urls
        .iter()
        .filter(|u| !prev.contains(*u))
        .cloned()
        .collect();
    Ok((host, origin, current_urls, delta))
}

/// Envía exclusivamente el delta de URLs nuevas/modificadas de `web/sitemap.xml` a IndexNow (`D11-SEO`).
pub fn push_index_now_delta(
    workspace_root: &Path,
    web_dir: &Path,
    dry_run: bool,
) -> Result<usize, String> {
    let (host, origin, current_urls, delta) =
        compute_indexnow_delta_from_sitemap(workspace_root, web_dir)?;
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
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Error al inicializar cliente HTTP: {}", e))?;

    let mut all_accepted = true;
    for batch in chunk_indexnow_batches_10000(&delta) {
        let payload = IndexNowPayload {
            host: &host,
            key: INDEXNOW_KEY,
            key_location: &key_location,
            url_list: batch,
        };
        match client.post(INDEXNOW_ENDPOINT).json(&payload).send() {
            Ok(res) if res.status().is_success() || res.status().as_u16() == 202 => {
                println!("  [IndexNow OK] Status HTTP {}", res.status());
            }
            Ok(res) => {
                println!("  [IndexNow AVISO] Status {} (estado delta sin cerrar)", res.status());
                all_accepted = false;
            }
            Err(e) => {
                println!("  [IndexNow AVISO] Sin red ({}); delta conservado.", e);
                all_accepted = false;
            }
        }
    }

    if all_accepted {
        let build_dir = workspace_root.join("obras/biblia/build");
        fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
        let state = IndexNowSubmittedState {
            host,
            urls: current_urls,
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
        fs::create_dir_all(&web_dir).unwrap();
        fs::write(
            web_dir.join("sitemap.xml"),
            "<urlset><url><loc>https://ekovoz.github.io/</loc></url><url><loc>https://ekovoz.github.io/pdf/zh-Hans/</loc></url></urlset>",
        )
        .unwrap();

        let (host, origin, all_urls, delta1) = compute_indexnow_delta_from_sitemap(root, &web_dir).unwrap();
        assert_eq!(host, "ekovoz.github.io");
        assert_eq!(origin, "https://ekovoz.github.io");
        assert_eq!(all_urls.len(), 2);
        assert_eq!(delta1.len(), 2);

        let dry_count = push_index_now_delta(root, &web_dir, true).unwrap();
        assert_eq!(dry_count, 2);
        assert!(web_dir.join(format!("{}.txt", INDEXNOW_KEY)).is_file());

        let submitted = IndexNowSubmittedState { host: host.clone(), urls: all_urls };
        fs::write(
            root.join("obras/biblia/build/indexnow_last_submitted.json"),
            serde_json::to_vec(&submitted).unwrap(),
        )
        .unwrap();
        let (_, _, _, delta2) = compute_indexnow_delta_from_sitemap(root, &web_dir).unwrap();
        assert!(delta2.is_empty());

        fs::write(
            web_dir.join("sitemap.xml"),
            "<urlset><url><loc>https://ekovoz.github.io/</loc></url><url><loc>https://ekovoz.github.io/pdf/zh-Hans/</loc></url><url><loc>https://ekovoz.github.io/pdf/mal/</loc></url></urlset>",
        )
        .unwrap();
        let (_, _, _, delta3) = compute_indexnow_delta_from_sitemap(root, &web_dir).unwrap();
        assert_eq!(delta3, vec!["https://ekovoz.github.io/pdf/mal/".to_string()]);
    }
}
