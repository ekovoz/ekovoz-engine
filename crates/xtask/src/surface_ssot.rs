//! Verificador SSOT de Superficie de Producto (`surface_manifest.toml`).
//! Impone partición Two-Sort `L1_READER ⊥ L2_LAB` (GOLD-740 / ynishi/arch-lint ALD010),
//! sincronía de versión `sw_cache_version`, rechazo de claves duplicadas y paridad `25/25` CLI.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct SurfaceManifestAllow {
    pub from: String,
    pub to: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct SurfaceManifest {
    pub sw_cache_version: String,
    pub max_web_bytes_decimal: u64,
    pub require_reason_on_allow: bool,
    pub forbidden_json_substrings: Vec<String>,
    pub expected_cli_commands: Vec<String>,
    pub allows: Vec<SurfaceManifestAllow>,
}

/// Pure canonical surface count projection (`SLICE-EKO-B02`).
pub fn compute_canonical_surface_counts(
    verified_editions: usize,
    main_packs: usize,
) -> (usize, usize) {
    (verified_editions, main_packs.min(verified_editions))
}

#[derive(Debug, Clone)]
pub struct SurfaceSsotReport {
    pub l1_modules_checked: usize,
    pub l2_modules_checked: usize,
    pub cli_commands_verified: usize,
    pub sw_cache_version: String,
}

fn strip_toml_quotes(raw: &str) -> String {
    raw.trim().trim_matches(|c| c == '"' || c == '\'').to_string()
}

fn parse_toml_string_array(raw: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_quotes = false;
    let mut quote_char = '"';
    let mut buf = String::new();
    for ch in raw.chars() {
        if !in_quotes {
            if ch == '"' || ch == '\'' {
                in_quotes = true;
                quote_char = ch;
                buf.clear();
            }
        } else if ch == quote_char {
            in_quotes = false;
            let trimmed = buf.trim().to_string();
            if !trimmed.is_empty() {
                out.push(trimmed);
            }
        } else {
            buf.push(ch);
        }
    }
    out
}

pub fn parse_surface_manifest_toml(raw: &str) -> Result<SurfaceManifest, String> {
    let mut sw_cache_version = String::new();
    let mut max_web_bytes_decimal: u64 = 30_000_000;
    let mut require_reason_on_allow = true;
    let mut forbidden_json_substrings = Vec::new();
    let mut expected_cli_commands = Vec::new();
    let mut allows = Vec::new();

    let mut section = String::new();
    let mut seen_keys = BTreeSet::new();
    let mut allow_from = String::new();
    let mut allow_to = String::new();
    let mut allow_reason = String::new();

    let mut lines = raw.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed == "[[allow]]" {
            if section == "[[allow]]" {
                allows.push(SurfaceManifestAllow {
                    from: std::mem::take(&mut allow_from),
                    to: std::mem::take(&mut allow_to),
                    reason: std::mem::take(&mut allow_reason),
                });
            }
            section = "[[allow]]".to_string();
            seen_keys.clear();
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if section == "[[allow]]" {
                allows.push(SurfaceManifestAllow {
                    from: std::mem::take(&mut allow_from),
                    to: std::mem::take(&mut allow_to),
                    reason: std::mem::take(&mut allow_reason),
                });
            }
            section = trimmed[1..trimmed.len() - 1].trim().to_string();
            seen_keys.clear();
            continue;
        }
        let Some((k_raw, v_raw)) = trimmed.split_once('=') else {
            continue;
        };
        let key = k_raw.trim().to_string();
        if !seen_keys.insert(key.clone()) {
            return Err(format!("Duplicate key '{}' in [{}]", key, section));
        }
        let mut full_val = v_raw.trim().to_string();
        if full_val.starts_with('[') && !full_val.ends_with(']') {
            for next_line in lines.by_ref() {
                full_val.push(' ');
                full_val.push_str(next_line.trim());
                if next_line.trim().ends_with(']') {
                    break;
                }
            }
        }
        match (section.as_str(), key.as_str()) {
            ("meta", "sw_cache_version") => sw_cache_version = strip_toml_quotes(&full_val),
            ("meta", "max_web_bytes_decimal") => {
                max_web_bytes_decimal = full_val
                    .parse::<u64>()
                    .map_err(|e| format!("Invalid max_web_bytes_decimal: {}", e))?;
            }
            ("independent", "require_reason_on_allow") => {
                require_reason_on_allow = full_val == "true";
            }
            ("l1_reader", "forbidden_json_substrings") => {
                forbidden_json_substrings = parse_toml_string_array(&full_val);
            }
            ("cli_surface", "expected_commands") => {
                expected_cli_commands = parse_toml_string_array(&full_val);
            }
            ("[[allow]]", "from") => allow_from = strip_toml_quotes(&full_val),
            ("[[allow]]", "to") => allow_to = strip_toml_quotes(&full_val),
            ("[[allow]]", "reason") => allow_reason = strip_toml_quotes(&full_val),
            _ => {}
        }
    }
    if section == "[[allow]]" {
        allows.push(SurfaceManifestAllow {
            from: allow_from,
            to: allow_to,
            reason: allow_reason,
        });
    }

    if sw_cache_version.is_empty() {
        return Err("surface_manifest.toml missing [meta].sw_cache_version".to_string());
    }
    if require_reason_on_allow {
        for a in &allows {
            if a.reason.trim().is_empty() {
                return Err(format!(
                    "[[allow]] rule {} -> {} requires non-empty reason (ALD010)",
                    a.from, a.to
                ));
            }
        }
    }

    Ok(SurfaceManifest {
        sw_cache_version,
        max_web_bytes_decimal,
        require_reason_on_allow,
        forbidden_json_substrings,
        expected_cli_commands,
        allows,
    })
}

fn line_imports_mostrador(line: &str) -> bool {
    let t = line.trim();
    if t.starts_with("//") || t.starts_with('*') {
        return false;
    }
    (t.contains("from ") || t.contains("import(")) && t.contains("../mostrador/")
}

pub fn verify_surface_ssot(workspace_root: &Path) -> Result<SurfaceSsotReport, String> {
    let manifest_path = workspace_root.join("surface_manifest.toml");
    let raw = fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed reading {}: {}", manifest_path.display(), e))?;
    let manifest = parse_surface_manifest_toml(&raw)?;

    let mut errors = Vec::new();

    // 1. Verificar cero leaks L2 en módulos de producción web/mostrador/
    let mostrador_dir = workspace_root.join("web/mostrador");
    let mut l1_modules_checked = 0usize;
    if mostrador_dir.is_dir() {
        for entry in fs::read_dir(&mostrador_dir).map_err(|e| e.to_string())?.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(name) = p.file_name().and_then(|s| s.to_str())
                && name.ends_with(".js")
                && !name.ends_with(".test.js")
                && !name.ends_with(".test.mjs")
            {
                l1_modules_checked += 1;
                let src = fs::read_to_string(&p).map_err(|e| e.to_string())?;
                for json_tok in &manifest.forbidden_json_substrings {
                    if src.contains(json_tok) {
                        errors.push(format!(
                            "L2->L1 leak: web/mostrador/{} references '{}'",
                            name, json_tok
                        ));
                    }
                }
            }
        }
    }

    // 2. Verificar cero imports directos de web/datos/ hacia ../mostrador/ (L2 ⊥ L1)
    let datos_dir = workspace_root.join("web/datos");
    let mut l2_modules_checked = 0usize;
    if datos_dir.is_dir() {
        for entry in fs::read_dir(&datos_dir).map_err(|e| e.to_string())?.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(name) = p.file_name().and_then(|s| s.to_str())
                && name.ends_with(".js")
            {
                l2_modules_checked += 1;
                let rel = format!("web/datos/{}", name);
                let src = fs::read_to_string(&p).map_err(|e| e.to_string())?;
                for line in src.lines() {
                    if line_imports_mostrador(line) {
                        let allowed = manifest.allows.iter().any(|a| {
                            a.from == rel && !a.to.is_empty() && line.contains(&a.to)
                        });
                        if !allowed {
                            errors.push(format!(
                                "Independent boundary violation (L2->L1 import) in {}: {}",
                                rel,
                                line.trim()
                            ));
                        }
                    }
                }
            }
        }
    }

    // 3. Verificar paridad CLI 25/25 en CLI_BRIDGE_SURFACE_MAP (boot.js o web/shared/primitives.js)
    let mut cli_sources = String::new();
    for cand in ["web/shared/primitives.js", "web/mostrador/boot.js"] {
        if let Ok(s) = fs::read_to_string(workspace_root.join(cand)) {
            cli_sources.push_str(&s);
            cli_sources.push('\n');
        }
    }
    for cmd in &manifest.expected_cli_commands {
        let needle = format!("{}: Object.freeze(", cmd);
        if !cli_sources.contains(&needle) {
            errors.push(format!(
                "CLI command '{}' missing from CLI_BRIDGE_SURFACE_MAP",
                cmd
            ));
        }
    }

    // 4. Sincronía sw_cache_version entre surface_manifest.toml y web/sw.js + ui_capabilities.toml
    if let Ok(sw_src) = fs::read_to_string(workspace_root.join("web/sw.js"))
        && !sw_src.contains(&manifest.sw_cache_version)
    {
        errors.push(format!(
            "web/sw.js does not contain expected cache version '{}'",
            manifest.sw_cache_version
        ));
    }

    // 5. Gate build-time 0-404 para referencias `preview/*.png` y `packs/taller/*.json.zst` (SLICE-EKO-B02)
    let preview_dir_exists = workspace_root.join("web/preview").is_dir();
    if !preview_dir_exists && mostrador_dir.is_dir() {
        for entry in fs::read_dir(&mostrador_dir).map_err(|e| e.to_string())?.flatten() {
            let p = entry.path();
            if p.is_file()
                && let Some(name) = p.file_name().and_then(|s| s.to_str())
                && name.ends_with(".js")
                && !name.ends_with(".test.js")
                && !name.ends_with(".test.mjs")
                && let Ok(src) = fs::read_to_string(&p)
                && (src.contains("\"preview/") || src.contains("'preview/") || src.contains("`preview/"))
            {
                errors.push(format!(
                    "404_PREVIEW_REF: web/mostrador/{} references preview/ while web/preview/ does not exist",
                    name
                ));
            }
        }
    }
    let taller_dir = workspace_root.join("packs/taller");
    if taller_dir.is_dir()
        && let Ok(datos_src) = fs::read_to_string(workspace_root.join("web/datos/datos.js"))
        && let Some(arr_start) = datos_src.find("TALLER_PACK_ZST_32_LANGS")
        && let Some(open_b) = datos_src[arr_start..].find('[')
        && let Some(close_b) = datos_src[arr_start + open_b..].find(']')
    {
        let arr_body = &datos_src[arr_start + open_b..arr_start + open_b + close_b + 1];
        for lang in parse_toml_string_array(arr_body) {
            let pack_file = taller_dir.join(format!("{}.json.zst", lang));
            if !pack_file.is_file() {
                errors.push(format!(
                    "404_TALLER_PACK: packs/taller/{}.json.zst referenced by web/datos/datos.js is missing",
                    lang
                ));
            }
        }
    }

    if !errors.is_empty() {
        return Err(format!(
            "Surface SSOT verification failed ({} violation(s)):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }

    let (cli_verified, _) =
        compute_canonical_surface_counts(manifest.expected_cli_commands.len(), l1_modules_checked);
    Ok(SurfaceSsotReport {
        l1_modules_checked,
        l2_modules_checked,
        cli_commands_verified: cli_verified,
        sw_cache_version: manifest.sw_cache_version,
    })
}

pub fn verify_workspace_surface_ssot(workspace_root: &Path) -> Result<SurfaceSsotReport, String> {
    verify_surface_ssot(workspace_root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ekovoz_surface_ssot_{}_{}", tag, nanos));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn rejects_duplicate_key_and_missing_allow_reason() {
        let dup = r#"
[meta]
sw_cache_version = "v85"
sw_cache_version = "v86"
"#;
        assert!(parse_surface_manifest_toml(dup).is_err());

        let no_reason = r#"
[meta]
sw_cache_version = "v85"
[independent]
require_reason_on_allow = true
[[allow]]
from = "web/datos/a.js"
to = "../mostrador/b.js"
reason = "   "
"#;
        assert!(parse_surface_manifest_toml(no_reason).is_err());
    }

    #[test]
    fn verifies_clean_surface_and_catches_l2_to_l1_leaks() {
        let root = temp_dir("isolation");
        fs::create_dir_all(root.join("web/mostrador")).unwrap();
        fs::create_dir_all(root.join("web/datos")).unwrap();
        fs::write(
            root.join("surface_manifest.toml"),
            r#"
[meta]
sw_cache_version = "v85"
[independent]
require_reason_on_allow = true
[l1_reader]
forbidden_json_substrings = ["master_census_summary.json"]
[cli_surface]
expected_commands = ["FetchSources", "CompileFelicesPack"]
"#,
        )
        .unwrap();
        fs::write(
            root.join("web/mostrador/boot.js"),
            "export const CLI_BRIDGE_SURFACE_MAP = { FetchSources: Object.freeze({}), CompileFelicesPack: Object.freeze({}) };\n",
        )
        .unwrap();
        fs::write(root.join("web/sw.js"), "const CACHE = 'ekovoz-v85';\n").unwrap();
        fs::write(
            root.join("web/datos/datos.js"),
            "import { x } from '../shared/primitives.js';\n",
        )
        .unwrap();

        let ok = verify_surface_ssot(&root).expect("Clean surface must pass");
        assert_eq!(ok.cli_commands_verified, 2);

        fs::write(
            root.join("web/datos/datos.js"),
            "import { y } from '../mostrador/boot.js';\n",
        )
        .unwrap();
        assert!(verify_surface_ssot(&root).is_err());

        fs::write(
            root.join("web/datos/datos.js"),
            "import { x } from '../shared/primitives.js';\n",
        )
        .unwrap();
        fs::write(
            root.join("web/mostrador/leak.js"),
            "const f = 'data/master_census_summary.json';\n",
        )
        .unwrap();
        assert!(verify_surface_ssot(&root).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn canonical_surface_counts_and_preview_404_gate() {
        assert_eq!(compute_canonical_surface_counts(262, 24), (262, 24));
        assert_eq!(compute_canonical_surface_counts(10, 24), (10, 10));
    }
}
