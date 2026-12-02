use std::fs;
use std::path::Path;

pub const DEFAULT_CANONICAL_ORIGIN: &str = "https://ekovoz.github.io";
pub const DEFAULT_CANONICAL_HOST: &str = "ekovoz.github.io";

fn parse_cname_host(workspace_root: &Path) -> Option<String> {
    let cname_path = workspace_root.join("web/CNAME");
    let raw = fs::read_to_string(cname_path).ok()?;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let no_scheme = trimmed
            .strip_prefix("https://")
            .or_else(|| trimmed.strip_prefix("http://"))
            .unwrap_or(trimmed);
        let clean = no_scheme.trim_end_matches('/').trim();
        if !clean.is_empty() {
            return Some(clean.to_string());
        }
    }
    None
}

/// Returns `true` when `web/CNAME` declares a custom canonical host.
pub fn has_custom_cname(workspace_root: &Path) -> bool {
    parse_cname_host(workspace_root).is_some()
}

/// Resolves the canonical HTTPS origin (`web/CNAME` else `https://ekovoz.github.io`) without trailing slash.
pub fn resolve_canonical_origin(workspace_root: &Path) -> String {
    match parse_cname_host(workspace_root) {
        Some(host) => format!("https://{}", host),
        None => DEFAULT_CANONICAL_ORIGIN.to_string(),
    }
}

/// Resolves the canonical host without scheme (`ekovoz.github.io` or custom `CNAME` host).
pub fn resolve_canonical_host(workspace_root: &Path) -> String {
    parse_cname_host(workspace_root).unwrap_or_else(|| DEFAULT_CANONICAL_HOST.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_default_github_io_without_cname() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(!has_custom_cname(tmp.path()));
        assert_eq!(resolve_canonical_origin(tmp.path()), DEFAULT_CANONICAL_ORIGIN);
        assert_eq!(resolve_canonical_host(tmp.path()), DEFAULT_CANONICAL_HOST);
    }

    #[test]
    fn resolves_custom_cname_when_present() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("web")).unwrap();
        fs::write(tmp.path().join("web/CNAME"), "  ekovoz.org \n").unwrap();
        assert!(has_custom_cname(tmp.path()));
        assert_eq!(resolve_canonical_origin(tmp.path()), "https://ekovoz.org");
        assert_eq!(resolve_canonical_host(tmp.path()), "ekovoz.org");
    }

    #[test]
    fn normalizes_scheme_and_ignores_blank_or_comment_cname() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("web")).unwrap();
        fs::write(tmp.path().join("web/CNAME"), "# disabled\n   \n").unwrap();
        assert!(!has_custom_cname(tmp.path()));
        assert_eq!(resolve_canonical_origin(tmp.path()), DEFAULT_CANONICAL_ORIGIN);

        fs::write(tmp.path().join("web/CNAME"), "https://custom.ekovoz.org/\n").unwrap();
        assert!(has_custom_cname(tmp.path()));
        assert_eq!(resolve_canonical_origin(tmp.path()), "https://custom.ekovoz.org");
        assert_eq!(resolve_canonical_host(tmp.path()), "custom.ekovoz.org");
    }
}
