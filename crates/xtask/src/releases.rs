//! @req[BIB-V2-13] Decisión D1-V2G (1B+, ARB-EKOVOZ-94): Montaje Único Real Same-Origin `https://ekovoz.github.io/packs/`
//! respaldado por `github.com/ekovoz/packs` (`0` preflight CORS, `0` RTT HTTP/2 coalescing, `0` shards fantasma `packs-01..07`,
//! `0` `b01..b12` / `36` releases) con Lectura Parcial `HTTP 206 Range` y Motor Web Principal `< 30 MB` (`$0.00/mes`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};

pub const SAME_ORIGIN_PACKS_MOUNT_REPO: &str = "packs";
pub const SAME_ORIGIN_PACKS_BASE_URL: &str = "https://ekovoz.github.io/packs";
pub const PACKS_SHARD_WARNING_BYTES: u64 = 450 * 1024 * 1024;
pub const MAX_PACKS_MOUNT_BYTES: u64 = 1_500 * 1024 * 1024;
pub const MAX_CORE_WEB_ENGINE_BYTES: u64 = 30 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EkpackFederationRoute {
    pub lang_code: String,
    pub glottocode_rank: usize,
    pub mount_id: String,
    pub remote_url: String,
    pub same_origin_rel_url: String,
    pub local_fallback_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PackMountEntry {
    pub id: String,
    pub base_url: String,
    pub origin_url: String,
    pub priority: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnifiedSameOriginPacksPlan {
    pub schema: String,
    pub mount_repo: String,
    pub base_url: String,
    pub total_languages: usize,
    pub total_estimated_bytes: u64,
    pub pack_mounts: Vec<PackMountEntry>,
}

/// Resuelve la ruta declarativa `Same-Origin` (`https://ekovoz.github.io/packs/<lang>.ekpack`) y el fallback local semilla.
pub fn resolve_ekpack_federation_route(lang_code: &str, glottocode_rank: usize) -> EkpackFederationRoute {
    let clean = lang_code.trim();
    let is_embedded_seed = clean == "matrix_tier0";
    let same_origin_rel_url = if is_embedded_seed {
        format!("data/packs/{}.ekpack", clean)
    } else {
        format!("packs/{}.ekpack", clean)
    };
    EkpackFederationRoute {
        lang_code: clean.to_string(),
        glottocode_rank,
        mount_id: SAME_ORIGIN_PACKS_MOUNT_REPO.to_string(),
        remote_url: format!("{}/{}.ekpack", SAME_ORIGIN_PACKS_BASE_URL, clean),
        same_origin_rel_url,
        local_fallback_path: format!("packs/{}.ekpack", clean),
    }
}

/// Construye el plan declarativo del montaje único `Same-Origin` `/packs/` (`pack_mounts`).
pub fn plan_unified_same_origin_packs_mount(
    total_languages: usize,
    avg_pack_bytes: u64,
) -> UnifiedSameOriginPacksPlan {
    UnifiedSameOriginPacksPlan {
        schema: "ekovoz.same_origin_packs_mount.v1".to_string(),
        mount_repo: SAME_ORIGIN_PACKS_MOUNT_REPO.to_string(),
        base_url: SAME_ORIGIN_PACKS_BASE_URL.to_string(),
        total_languages,
        total_estimated_bytes: (total_languages as u64) * avg_pack_bytes,
        pack_mounts: vec![
            PackMountEntry {
                id: "same_origin_packs".to_string(),
                base_url: "packs".to_string(),
                origin_url: SAME_ORIGIN_PACKS_BASE_URL.to_string(),
                priority: 1,
            },
            PackMountEntry {
                id: "embedded_seeds".to_string(),
                base_url: "data/packs".to_string(),
                origin_url: "https://ekovoz.github.io/data/packs".to_string(),
                priority: 2,
            },
        ],
    }
}

/// Persiste `obras/biblia/build/unified_packs_mount_plan.json` y purga por completo `DEBRIS-V2G-01` y `DEBRIS-V2G-02a`.
pub fn persist_unified_same_origin_packs_plan(workspace_root: &Path) -> Result<PathBuf, String> {
    purge_obsolete_federation_and_dist_debris(workspace_root);
    let plan = plan_unified_same_origin_packs_mount(7164, 190 * 1024);
    let mut partition_summary: BTreeMap<String, usize> = BTreeMap::new();
    if let Ok(reg) =
        crate::web_data::corpora_registry::load_and_validate_corpora_registry(workspace_root)
    {
        let partition_inputs: Vec<(String, u8, u64)> = reg
            .corpus
            .iter()
            .filter(|e| e.status == "active")
            .map(|e| (e.lang_code.clone(), e.macro_region_id, 1_100_000u64))
            .collect();
        for (mount, langs) in plan_partitioned_same_origin_packs_mount(&partition_inputs) {
            partition_summary.insert(mount, langs.len());
        }
    }
    let build_dir = workspace_root.join("obras/biblia/build");
    fs::create_dir_all(&build_dir).map_err(|e| e.to_string())?;
    let out_path = build_dir.join("unified_packs_mount_plan.json");
    let mut plan_val = serde_json::to_value(&plan).map_err(|e| e.to_string())?;
    plan_val["partition_counts"] = serde_json::json!(partition_summary);
    plan_val["shard_threshold_bytes"] = serde_json::json!(PACKS_SHARD_WARNING_BYTES);
    let raw = serde_json::to_string_pretty(&plan_val).map_err(|e| e.to_string())?;
    fs::write(&out_path, raw).map_err(|e| e.to_string())?;
    Ok(out_path)
}

/// Purga artefactos obsoletos (`legacy_36_releases_plan.json`, `federation_36_releases_plan.json`,
/// `federation_7_shards_plan.json`, `dist_federation`, `dist/es.eco.zst`, `web/dist`, `web/data/text`, etc.).
pub fn purge_obsolete_federation_and_dist_debris(workspace_root: &Path) {
    for rel in [
        ".cache/ekovoz/legacy_36_releases_plan.json",
        "obras/biblia/build/federation_36_releases_plan.json",
        "obras/biblia/build/federation_7_shards_plan.json",
        "obras/biblia/packs/federation_36_releases_plan.json",
        "dist/es.eco.zst",
        "web/data/packs/es-1909.ekpack",
        "obras/biblia/packs/es-1909.ekpack",
    ] {
        let p = workspace_root.join(rel);
        if p.exists() {
            let _ = fs::remove_file(&p);
        }
    }
    for dir_rel in [
        "dist_federation/packs-01",
        "dist_federation/packs-02",
        "dist_federation/packs-03",
        "dist_federation/packs-04",
        "dist_federation/packs-05",
        "dist_federation/packs-06",
        "dist_federation/packs-07",
        "dist_federation/editions-01/fonts",
        "web/dist",
        "web/data/text",
        "web/data/matrix",
        "web/data/pages",
    ] {
        let d = workspace_root.join(dir_rel);
        if d.exists() {
            let _ = fs::remove_dir_all(&d);
        }
    }
    for pack_dir_rel in ["web/data/packs", "packs", "obras/biblia/packs"] {
        let d = workspace_root.join(pack_dir_rel);
        if let Ok(entries) = fs::read_dir(&d) {
            for entry in entries.flatten() {
                let p = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".eco.zst") || name.ends_with(".delta.zst") {
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }
}

/// Servidor puro en memoria `HTTP 206 Partial Content` (`Range: bytes=start-end`) sobre un contenedor `.ekpack`.
pub fn slice_http_206_range(resource_bytes: &[u8], range_header: &str) -> Result<(u16, String, Vec<u8>), String> {
    if resource_bytes.is_empty() {
        return Err("Empty .ekpack resource".to_string());
    }
    let total = resource_bytes.len();
    let trimmed = range_header.trim();
    let spec = trimmed
        .strip_prefix("bytes=")
        .ok_or_else(|| format!("Invalid Range header '{}': missing 'bytes='", range_header))?;
    let (start_s, end_s) = spec
        .split_once('-')
        .ok_or_else(|| format!("Invalid Range header '{}': missing '-'", range_header))?;

    let (start, end) = if start_s.is_empty() {
        let suffix_len: usize = end_s.parse().map_err(|_| "Invalid suffix length")?;
        if suffix_len == 0 {
            return Err("Zero suffix range".to_string());
        }
        let st = total.saturating_sub(suffix_len);
        (st, total - 1)
    } else {
        let st: usize = start_s.parse().map_err(|_| "Invalid range start")?;
        let en: usize = if end_s.is_empty() {
            total - 1
        } else {
            end_s.parse::<usize>().map_err(|_| "Invalid range end")?.min(total - 1)
        };
        (st, en)
    };

    if start >= total || start > end {
        return Err(format!("Range Not Satisfiable: {}-{}/{}", start, end, total));
    }
    let content_range = format!("bytes {}-{}/{}", start, end, total);
    Ok((206, content_range, resource_bytes[start..=end].to_vec()))
}

/// Mide el peso físico real e íntegro del directorio desplegable `web/` con `0` exclusiones
/// de subdirectorios ni extensiones (`Decisión 2-A+`, eliminación de `DISCARD-018`).
pub fn measure_deployable_core_web_engine_bytes(workspace_root: &Path) -> Result<u64, String> {
    let web_dir = workspace_root.join("web");
    if !web_dir.is_dir() {
        return Err("Missing web/ directory".to_string());
    }
    fn sum_dir_unfiltered(dir: &Path) -> Result<u64, String> {
        let mut sum = 0u64;
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            let ft = entry.file_type().map_err(|e| e.to_string())?;
            if ft.is_dir() {
                sum += sum_dir_unfiltered(&path)?;
            } else if ft.is_file() {
                sum += entry.metadata().map_err(|e| e.to_string())?.len();
            }
        }
        Ok(sum)
    }
    sum_dir_unfiltered(&web_dir)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_count: u64,
    #[serde(default)]
    pub browser_download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GithubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadsSummary {
    pub total_downloads: u64,
    pub total_assets: usize,
    pub by_language: BTreeMap<String, u64>,
    pub by_format: BTreeMap<String, u64>,
    pub assets_detail: Vec<AssetMetric>,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetMetric {
    pub filename: String,
    pub language: String,
    pub format: String,
    pub downloads: u64,
    pub size_mb: f64,
}

pub fn aggregate_release_downloads(releases: &[GithubRelease]) -> DownloadsSummary {
    let mut total_downloads = 0u64;
    let mut by_language: BTreeMap<String, u64> = BTreeMap::new();
    let mut by_format: BTreeMap<String, u64> = BTreeMap::new();
    let mut assets_detail = Vec::new();

    for rel in releases {
        for asset in &rel.assets {
            if !asset.name.ends_with(".pdf") && !asset.name.ends_with(".ekpack") {
                continue;
            }
            total_downloads += asset.download_count;
            let parts: Vec<&str> = asset.name.split('-').collect();
            let lang = if parts.len() >= 2 { parts[1] } else { "desconocido" };
            let fmt = if asset.name.ends_with(".ekpack") {
                "ekpack"
            } else if asset.name.contains("sheets") {
                "sheets"
            } else if asset.name.contains("booklet") {
                "booklet"
            } else {
                "otro"
            };
            *by_language.entry(lang.to_string()).or_insert(0) += asset.download_count;
            *by_format.entry(fmt.to_string()).or_insert(0) += asset.download_count;
            let size_mb = (asset.size as f64) / (1024.0 * 1024.0);
            assets_detail.push(AssetMetric {
                filename: asset.name.clone(),
                language: lang.to_string(),
                format: fmt.to_string(),
                downloads: asset.download_count,
                size_mb: (size_mb * 100.0).round() / 100.0,
            });
        }
    }

    DownloadsSummary {
        total_downloads,
        total_assets: assets_detail.len(),
        by_language,
        by_format,
        assets_detail,
        updated_at: "2026-11-18T00:00:00Z".to_string(),
    }
}

pub fn sync_github_releases_downloads(
    owner: &str,
    repo: &str,
    telemetry_dir: &Path,
) -> Result<DownloadsSummary, String> {
    fs::create_dir_all(telemetry_dir)
        .map_err(|e| format!("Error creando {}: {}", telemetry_dir.display(), e))?;
    let client = reqwest::blocking::Client::builder()
        .user_agent("Ekovoz-ReleaseSync/2.1 (Zero-Surveillance Downloader Counter)")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Error inicializando HTTP: {}", e))?;
    let url = format!("https://api.github.com/repos/{}/{}/releases", owner, repo);
    let history_file = telemetry_dir.join("downloads_history.json");

    let releases: Vec<GithubRelease> = match client.get(&url).send() {
        Ok(resp) if resp.status().is_success() => {
            resp.json().map_err(|e| format!("Error parseando releases JSON: {}", e))?
        }
        _ => {
            if history_file.exists() {
                let raw = fs::read_to_string(&history_file)
                    .map_err(|e| format!("Error leyendo {}: {}", history_file.display(), e))?;
                return serde_json::from_str(&raw)
                    .map_err(|e| format!("JSON corrupto en {}: {}", history_file.display(), e));
            }
            Vec::new()
        }
    };
    let summary = aggregate_release_downloads(&releases);
    let json_output = serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?;
    fs::write(&history_file, json_output).map_err(|e| e.to_string())?;
    Ok(summary)
}

pub const PACKS_PRIMARY_PARTITION_LIMIT_BYTES: u64 = 500 * 1024 * 1024;

/// Asigna determinísticamente `/packs` mientras el acumulado primario sea `<= 500 MB` (`524_288_000 B`),
/// y rebalsa sin colisiones hacia `packs-r01..packs-r12` por `macro_region_id` (`D9-R13`, `D9-RC`).
pub fn resolve_same_origin_pack_partition(
    macro_region_id: u8,
    current_primary_bytes: u64,
) -> String {
    if current_primary_bytes <= PACKS_PRIMARY_PARTITION_LIMIT_BYTES {
        "packs".to_string()
    } else {
        let clamped_region = macro_region_id.clamp(1, 12);
        format!("packs-r{:02}", clamped_region)
    }
}

/// Construye un mapa de particiones Same-Origin garantizando que el repositorio principal se mantenga `< 1 GB`.
pub fn plan_partitioned_same_origin_packs_mount(
    entries: &[(String, u8, u64)],
) -> BTreeMap<String, Vec<String>> {
    let mut partitions: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut primary_bytes: u64 = 0;
    for (lang_code, macro_region_id, bytes) in entries {
        let next_primary = primary_bytes.saturating_add(*bytes);
        let mount = resolve_same_origin_pack_partition(*macro_region_id, next_primary);
        if mount == "packs" {
            primary_bytes = next_primary;
        }
        partitions.entry(mount).or_default().push(lang_code.clone());
    }
    partitions
}

/// Resuelve `lang_code -> mount_base` (`"packs"` o `"packs-r01..r12"`) para poblar `packs_manifest.json` (`SLICE-EKO-TIER-B07`).
pub fn resolve_mount_base_map(entries: &[(String, u8, u64)]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (mount, langs) in plan_partitioned_same_origin_packs_mount(entries) {
        for lang in langs {
            out.insert(lang, mount.clone());
        }
    }
    out
}

/// Planifica las rutas y conteos por satélite regional `packs-r01..r12` desde un manifiesto JSON (`D7-ESC`).
pub fn plan_regional_shard_exports(packs_manifest: &serde_json::Value) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Some(arr) = packs_manifest.get("packs").and_then(|v| v.as_array()) {
        for item in arr {
            let lang = item.get("lang").and_then(|v| v.as_str()).unwrap_or("").trim();
            let mount = item
                .get("mount_base")
                .and_then(|v| v.as_str())
                .unwrap_or("packs")
                .trim();
            if !lang.is_empty() {
                out.entry(mount.to_string()).or_default().push(lang.to_string());
            }
        }
    }
    out
}

#[cfg(test)]
mod r13_partition_tests {
    use super::*;

    #[test]
    fn test_r13_partition_threshold_and_core_web_budget() {
        assert_eq!(resolve_same_origin_pack_partition(1, 500 * 1024 * 1024), "packs");
        assert_eq!(
            resolve_same_origin_pack_partition(1, PACKS_PRIMARY_PARTITION_LIMIT_BYTES),
            "packs"
        );
        assert_eq!(
            resolve_same_origin_pack_partition(7, PACKS_PRIMARY_PARTITION_LIMIT_BYTES + 1),
            "packs-r07"
        );
        let sample = vec![
            ("es".to_string(), 1u8, 250 * 1024 * 1024),
            ("en".to_string(), 2u8, 250 * 1024 * 1024),
            ("sw".to_string(), 8u8, 250 * 1024 * 1024),
            ("hi".to_string(), 9u8, 250 * 1024 * 1024),
        ];
        let plan = plan_partitioned_same_origin_packs_mount(&sample);
        assert_eq!(plan.get("packs").map(|v| v.len()), Some(2));
        assert_eq!(plan.get("packs-r08"), Some(&vec!["sw".to_string()]));
        assert_eq!(plan.get("packs-r09"), Some(&vec!["hi".to_string()]));
        let mount_map = resolve_mount_base_map(&sample);
        assert_eq!(mount_map.get("es").map(String::as_str), Some("packs"));
        assert_eq!(mount_map.get("sw").map(String::as_str), Some("packs-r08"));
        assert_eq!(mount_map.get("hi").map(String::as_str), Some("packs-r09"));
        let manifest_sample = serde_json::json!({
            "packs": [
                { "lang": "es", "mount_base": "packs" },
                { "lang": "sw", "mount_base": "packs-r08" },
                { "lang": "hi", "mount_base": "packs-r09" }
            ]
        });
        let shard_exports = plan_regional_shard_exports(&manifest_sample);
        assert_eq!(shard_exports.get("packs-r08"), Some(&vec!["sw".to_string()]));
        assert_eq!(shard_exports.get("packs-r09"), Some(&vec!["hi".to_string()]));

        let root = editorial_core::language::resolve_workspace_root();
        let web_bytes = measure_deployable_core_web_engine_bytes(&root)
            .expect("web/ size calculation must succeed");
        assert!(
            web_bytes < MAX_CORE_WEB_ENGINE_BYTES,
            "web/ ({} B) must stay < {} B",
            web_bytes,
            MAX_CORE_WEB_ENGINE_BYTES
        );
    }

    #[test]
    fn test_b2_rc_shard_500mb_hard_ceiling() {
        assert_eq!(PACKS_PRIMARY_PARTITION_LIMIT_BYTES, 500 * 1024 * 1024);
        assert_eq!(
            resolve_same_origin_pack_partition(3, 500 * 1024 * 1024),
            "packs"
        );
        assert_eq!(
            resolve_same_origin_pack_partition(3, 500 * 1024 * 1024 + 1),
            "packs-r03"
        );
        let overflow_plan = plan_partitioned_same_origin_packs_mount(&[
            ("es".to_string(), 1u8, 300 * 1024 * 1024),
            ("fr".to_string(), 3u8, 200 * 1024 * 1024 + 1),
        ]);
        assert_eq!(overflow_plan.get("packs"), Some(&vec!["es".to_string()]));
        assert_eq!(
            overflow_plan.get("packs-r03"),
            Some(&vec!["fr".to_string()])
        );
    }

    #[test]
    fn test_hermetic_purge_obsolete_debris_in_tempdir() {
        let tmp = tempfile::tempdir().expect("create hermetic tempdir");
        let root = tmp.path();
        fs::create_dir_all(root.join("web/data/packs")).unwrap();
        fs::create_dir_all(root.join("web/dist")).unwrap();
        fs::create_dir_all(root.join("dist")).unwrap();
        fs::write(root.join("web/data/packs/es-1909.ekpack"), b"legacy").unwrap();
        fs::write(root.join("web/data/packs/es.eco.zst"), b"legacy").unwrap();
        fs::write(root.join("web/data/packs/es.ekpack"), b"keep").unwrap();
        fs::write(root.join("dist/es.eco.zst"), b"legacy").unwrap();

        purge_obsolete_federation_and_dist_debris(root);

        assert!(!root.join("web/data/packs/es-1909.ekpack").exists());
        assert!(!root.join("web/data/packs/es.eco.zst").exists());
        assert!(root.join("web/data/packs/es.ekpack").exists());
        assert!(!root.join("web/dist").exists());
        assert!(!root.join("dist/es.eco.zst").exists());
    }
}
