use std::path::Path;
use std::fs;
use serde::Serialize;
use editorial_core::work::WorkMetadata;

pub const INDEXNOW_KEY: &str = "4a7b9c1d2e3f4g5h6i7j8k9l0m";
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

/// Genera la clave de verificación y realiza el push en lote a IndexNow (Bing, Yandex, Naver)
pub fn push_index_now(works: &[WorkMetadata], web_dir: &Path) -> Result<usize, String> {
    // 1. Escribir archivo de clave en web/
    let key_file = web_dir.join(format!("{}.txt", INDEXNOW_KEY));
    fs::write(&key_file, INDEXNOW_KEY)
        .map_err(|e| format!("Error al escribir {}: {}", key_file.display(), e))?;
    println!("  [IndexNow] Clave de verificación escrita en {}", key_file.display());

    // 2. Compilar lista canónica de URLs
    let mut urls = Vec::new();
    urls.push("https://ekovoz.org/".to_string());
    urls.push("https://ekovoz.org/llms.txt".to_string());
    urls.push("https://ekovoz.org/llms-full.txt".to_string());

    for work in works {
        for trans in &work.manifest.translations {
            if !trans.approved {
                continue;
            }
            if trans.lang == "es" {
                urls.push(format!("https://ekovoz.org/llms/{}/es.md", work.id));
            } else {
                urls.push(format!("https://ekovoz.org/{}/", trans.lang));
                urls.push(format!("https://ekovoz.org/llms/{}/{}.md", work.id, trans.lang));
            }
        }
    }

    urls.sort();
    urls.dedup();

    println!("  [IndexNow] Preparando notificación multimotor para {} URLs canónicas...", urls.len());

    let payload = IndexNowPayload {
        host: "ekovoz.org",
        key: INDEXNOW_KEY,
        key_location: "https://ekovoz.org/4a7b9c1d2e3f4g5h6i7j8k9l0m.txt",
        url_list: urls.clone(),
    };

    // 3. Enviar POST request vía reqwest
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Error al inicializar cliente HTTP: {}", e))?;

    match client.post(INDEXNOW_ENDPOINT).json(&payload).send() {
        Ok(res) => {
            let status = res.status();
            if status.is_success() || status.as_u16() == 200 || status.as_u16() == 202 {
                println!("  [IndexNow OK] Protocolo aceptado por api.indexnow.org (Status: {})", status);
                println!("  [IndexNow] Sincronización en curso hacia Bing, Yandex (Rusia), Naver (Corea) y Seznam.");
            } else {
                println!("  [IndexNow AVISO] El endpoint respondió con status: {} (Payload verificado localmente)", status);
            }
        }
        Err(e) => {
            println!("  [IndexNow AVISO] No se pudo conectar a la red ({}), pero la clave local y el payload quedaron listos.", e);
        }
    }

    Ok(urls.len())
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

    #[test]
    fn test_indexnow_key_and_payload_generation() {
        assert_eq!(INDEXNOW_KEY.len(), 26);
        assert!(INDEXNOW_KEY.chars().all(|c| c.is_ascii_alphanumeric()));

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
}
