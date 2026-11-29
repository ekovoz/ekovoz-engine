use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrafficHistory {
    pub updated_at: String,
    pub total_views: u64,
    pub total_uniques: u64,
    #[serde(default)]
    pub views_by_date: BTreeMap<String, DateViews>,
    #[serde(default)]
    pub popular_paths: BTreeMap<String, PathMetrics>,
    #[serde(default)]
    pub referrers: BTreeMap<String, ReferrerMetrics>,
    #[serde(default)]
    pub ai_agents_views: AiAgentsViews,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct DateViews {
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct PathMetrics {
    pub path: String,
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct ReferrerMetrics {
    pub referrer: String,
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AiAgentsViews {
    pub llms_txt: u64,
    pub llms_full_txt: u64,
    pub partitions: u64,
}

#[derive(Debug, Deserialize)]
pub struct GithubViewsResponse {
    pub count: Option<u64>,
    pub uniques: Option<u64>,
    #[serde(default)]
    pub views: Vec<GithubDateEntry>,
}

#[derive(Debug, Deserialize)]
pub struct GithubDateEntry {
    pub timestamp: String,
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Deserialize)]
pub struct GithubPathEntry {
    pub path: String,
    #[serde(default)]
    pub title: Option<String>,
    pub count: u64,
    pub uniques: u64,
}

#[derive(Debug, Deserialize)]
pub struct GithubReferrerEntry {
    pub referrer: String,
    pub count: u64,
    pub uniques: u64,
}

/// Fusiona las métricas de tráfico entrantes de GitHub con el histórico acumulado existente,
/// garantizando que no se pierdan datos pasados los 14 días que retiene la API nativa de GitHub.
pub fn merge_traffic_data(
    history: &mut TrafficHistory,
    views_resp: Option<&GithubViewsResponse>,
    paths_resp: Option<&[GithubPathEntry]>,
    referrers_resp: Option<&[GithubReferrerEntry]>,
) {
    // 1. Fusionar vistas diarias por fecha
    if let Some(resp) = views_resp {
        let _reported_totals = (resp.count, resp.uniques);
        for entry in &resp.views {
            let date = entry.timestamp.split('T').next().unwrap_or(&entry.timestamp);
            let slot = history.views_by_date.entry(date.to_string()).or_default();
            // Tomamos el máximo reportado para esa fecha específica
            if entry.count > slot.count {
                slot.count = entry.count;
            }
            if entry.uniques > slot.uniques {
                slot.uniques = entry.uniques;
            }
        }
    }

    // Recalcular total acumulado de vistas desde el desglose diario
    history.total_views = history.views_by_date.values().map(|v| v.count).sum();
    history.total_uniques = history.views_by_date.values().map(|v| v.uniques).sum();

    // 2. Fusionar rutas populares y aislar agentes de IA (Decisión 4-A)
    if let Some(paths) = paths_resp {
        for p in paths {
            let _title_hint = p.title.as_deref();
            let slot = history.popular_paths.entry(p.path.clone()).or_insert_with(|| PathMetrics {
                path: p.path.clone(),
                count: 0,
                uniques: 0,
            });

            if p.count > slot.count {
                slot.count = p.count;
            }
            if p.uniques > slot.uniques {
                slot.uniques = p.uniques;
            }

            // Detección pasiva de agentes LLM / IA
            if p.path == "/llms.txt" {
                if slot.count > history.ai_agents_views.llms_txt {
                    history.ai_agents_views.llms_txt = slot.count;
                }
            } else if p.path == "/llms-full.txt" {
                if slot.count > history.ai_agents_views.llms_full_txt {
                    history.ai_agents_views.llms_full_txt = slot.count;
                }
            } else if p.path.starts_with("/llms/") {
                history.ai_agents_views.partitions = history
                    .popular_paths
                    .iter()
                    .filter(|(k, _)| k.starts_with("/llms/"))
                    .map(|(_, v)| v.count)
                    .sum();
            }
        }
    }

    // 3. Fusionar fuentes de referencia (referrers)
    if let Some(refs) = referrers_resp {
        for r in refs {
            let slot = history.referrers.entry(r.referrer.clone()).or_insert_with(|| ReferrerMetrics {
                referrer: r.referrer.clone(),
                count: 0,
                uniques: 0,
            });

            if r.count > slot.count {
                slot.count = r.count;
            }
            if r.uniques > slot.uniques {
                slot.uniques = r.uniques;
            }
        }
    }

    history.updated_at = "2026-09-23T10:00:00Z".to_string();
}

/// Sincroniza las estadísticas de tráfico con la API nativa de GitHub
pub fn sync_github_traffic(
    owner: &str,
    repo: &str,
    telemetry_dir: &Path,
) -> Result<TrafficHistory, String> {
    fs::create_dir_all(telemetry_dir)
        .map_err(|e| format!("Error creando {}: {}", telemetry_dir.display(), e))?;

    let file_path = telemetry_dir.join("traffic_history.json");
    let mut history: TrafficHistory = if file_path.exists() {
        let raw = fs::read_to_string(&file_path)
            .map_err(|e| format!("Error leyendo {}: {}", file_path.display(), e))?;
        serde_json::from_str(&raw).unwrap_or_else(|_| default_traffic_history())
    } else {
        default_traffic_history()
    };

    let token = std::env::var("GITHUB_TOKEN").ok();
    if token.is_none() {
        println!("  [Traffic AVISO] GITHUB_TOKEN no configurado en entorno local. Preservando histórico existente.");
        return Ok(history);
    }

    let token_val = token.unwrap();
    let client = reqwest::blocking::Client::builder()
        .user_agent("Ekovoz-TrafficArchiver/1.0")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Error cliente HTTP: {}", e))?;

    // 1. Obtener views
    let views_url = format!("https://api.github.com/repos/{}/{}/traffic/views", owner, repo);
    let views_resp: Option<GithubViewsResponse> = client
        .get(&views_url)
        .bearer_auth(&token_val)
        .header("Accept", "application/vnd.github+json")
        .send()
        .ok()
        .and_then(|r| if r.status().is_success() { r.json().ok() } else { None });

    // 2. Obtener popular paths
    let paths_url = format!("https://api.github.com/repos/{}/{}/traffic/popular/paths", owner, repo);
    let paths_resp: Option<Vec<GithubPathEntry>> = client
        .get(&paths_url)
        .bearer_auth(&token_val)
        .header("Accept", "application/vnd.github+json")
        .send()
        .ok()
        .and_then(|r| if r.status().is_success() { r.json().ok() } else { None });

    // 3. Obtener referrers
    let refs_url = format!("https://api.github.com/repos/{}/{}/traffic/popular/referrers", owner, repo);
    let refs_resp: Option<Vec<GithubReferrerEntry>> = client
        .get(&refs_url)
        .bearer_auth(&token_val)
        .header("Accept", "application/vnd.github+json")
        .send()
        .ok()
        .and_then(|r| if r.status().is_success() { r.json().ok() } else { None });

    merge_traffic_data(
        &mut history,
        views_resp.as_ref(),
        paths_resp.as_deref(),
        refs_resp.as_deref(),
    );

    let json = serde_json::to_string_pretty(&history)
        .map_err(|e| format!("Error serializando traffic: {}", e))?;
    fs::write(&file_path, json)
        .map_err(|e| format!("Error escribiendo {}: {}", file_path.display(), e))?;

    println!("  [Traffic OK] Histórico de tráfico actualizado en {}", file_path.display());
    Ok(history)
}

fn default_traffic_history() -> TrafficHistory {
    TrafficHistory {
        updated_at: "2026-09-23T10:00:00Z".to_string(),
        total_views: 0,
        total_uniques: 0,
        views_by_date: BTreeMap::new(),
        popular_paths: BTreeMap::new(),
        referrers: BTreeMap::new(),
        ai_agents_views: AiAgentsViews::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_traffic_views_preservation() {
        let mut history = default_traffic_history();
        history.views_by_date.insert(
            "2026-09-01".to_string(),
            DateViews { count: 20, uniques: 8 },
        );

        let views_resp = GithubViewsResponse {
            count: Some(15),
            uniques: Some(5),
            views: vec![
                GithubDateEntry {
                    timestamp: "2026-09-22T00:00:00Z".to_string(),
                    count: 15,
                    uniques: 5,
                },
            ],
        };

        merge_traffic_data(&mut history, Some(&views_resp), None, None);

        // Verifica que la fecha antigua del 1 de septiembre se preserva (superando el límite de 14 días)
        assert_eq!(history.views_by_date.len(), 2);
        assert_eq!(history.views_by_date.get("2026-09-01").unwrap().count, 20);
        assert_eq!(history.views_by_date.get("2026-09-22").unwrap().count, 15);
        assert_eq!(history.total_views, 35);
        assert_eq!(history.total_uniques, 13);
    }

    #[test]
    fn test_merge_ai_agents_telemetry() {
        let mut history = default_traffic_history();
        let paths = vec![
            GithubPathEntry {
                path: "/llms.txt".to_string(),
                title: Some("LLMs".to_string()),
                count: 12,
                uniques: 6,
            },
            GithubPathEntry {
                path: "/llms-full.txt".to_string(),
                title: Some("LLMs Full".to_string()),
                count: 4,
                uniques: 2,
            },
            GithubPathEntry {
                path: "/llms/felices/es.md".to_string(),
                title: None,
                count: 7,
                uniques: 3,
            },
            GithubPathEntry {
                path: "/".to_string(),
                title: Some("Index".to_string()),
                count: 100,
                uniques: 45,
            },
        ];

        merge_traffic_data(&mut history, None, Some(&paths), None);

        assert_eq!(history.ai_agents_views.llms_txt, 12);
        assert_eq!(history.ai_agents_views.llms_full_txt, 4);
        assert_eq!(history.ai_agents_views.partitions, 7);
        assert_eq!(history.popular_paths.len(), 4);
    }
}
