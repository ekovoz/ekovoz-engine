//! Verificación de cláusula SPDX (`copr.htm`) y compuerta generacional de legibilidad (`SLICE-EKO-MOD-04`).
//! Nucleo 100% puro sin red + adaptador de caché en disco.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq, Eq)]
pub struct CoprIndexEntry {
    pub spdx: String,
    pub proof_url: String,
    pub has_nd: bool,
    pub has_nc: bool,
    pub is_open_no_nd: bool,
    pub inferred_year: Option<u16>,
    pub reading_register: String,
}

pub fn load_copr_index(workspace_root: &Path) -> BTreeMap<String, CoprIndexEntry> {
    let p = workspace_root.join(".cache/ekovoz/copr_index.json");
    fs::read_to_string(&p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_copr_index(
    workspace_root: &Path,
    index: &BTreeMap<String, CoprIndexEntry>,
) -> Result<(), String> {
    let cache_dir = workspace_root.join(".cache/ekovoz");
    fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;
    let p = cache_dir.join("copr_index.json");
    let raw = serde_json::to_string_pretty(index).map_err(|e| e.to_string())?;
    fs::write(&p, raw).map_err(|e| e.to_string())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpdxAuditVerdict {
    OpenVerified { spdx: String, proof_url: String },
    BlockedNd { clause: String },
    BlockedNc { clause: String },
    BlockedAllRightsReserved { clause: String },
    UnknownOrEmpty { raw_len: usize },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadabilityBand {
    GreenModern,
    AmberMidCentury,
    RedArchaicHold,
    UnclassifiedHold,
}

impl ReadabilityBand {
    pub fn reading_register(self) -> &'static str {
        match self {
            Self::GreenModern => "contemporary",
            Self::AmberMidCentury => "mid_century",
            Self::RedArchaicHold => "archaic_hold",
            Self::UnclassifiedHold => "unclassified",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoprAuditResult {
    pub translation_id: String,
    pub spdx: String,
    pub proof_url: String,
    pub has_nd: bool,
    pub has_nc: bool,
    pub inferred_year: Option<u16>,
    pub readability_band: ReadabilityBand,
    pub reading_register: String,
    pub verdict: SpdxAuditVerdict,
}

impl CoprAuditResult {
    pub fn is_open_no_nd(&self) -> bool {
        matches!(self.verdict, SpdxAuditVerdict::OpenVerified { .. }) && !self.has_nd && !self.has_nc
    }
}

pub fn is_high_diglossia_lang(lang: &str) -> bool {
    matches!(
        lang.trim().to_ascii_lowercase().as_str(),
        "ar" | "zh-hans" | "zh-hant" | "fa" | "hi" | "ta" | "bn" | "mya" | "ur"
    )
}

fn strip_html_to_plain(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => {
                in_tag = true;
                out.push(' ');
            }
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&copy;", "©")
        .replace("&#169;", "©")
        .replace("&amp;", "&")
}

fn contains_nd_restriction(lower_raw: &str, lower_plain: &str) -> Option<&'static str> {
    if lower_raw.contains("by-nd")
        || lower_raw.contains("by-nc-nd")
        || lower_plain.contains("no derivatives")
        || lower_plain.contains("noderivs")
        || lower_plain.contains("sin derivadas")
        || lower_plain.contains("no derivative works")
    {
        return Some("no-derivatives (-ND)");
    }
    None
}

fn extract_year_from_token(tok: &str) -> Option<u16> {
    let digits: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() == 4 {
        let yr: u16 = digits.parse().ok()?;
        if (1550..=2030).contains(&yr) {
            return Some(yr);
        }
    }
    None
}

pub fn infer_publication_year_from_copr(
    lower_plain: &str,
    translation_id: &str,
) -> Option<u16> {
    let tid = translation_id.trim().to_ascii_lowercase();
    for (needle, known_yr) in [
        ("ces1613", 1613u16),
        ("ukr1871", 1871),
        ("russyn", 1876),
        ("deu1912", 1912),
        ("ron1924", 1924),
        ("deu1951", 1951),
        ("eng-kjv", 1769),
        ("engkjv", 1769),
        ("arb-vd", 1865),
        ("arbvd", 1865),
        ("pesopv", 1895),
        ("fralsg", 1910),
        ("engbsb", 2023),
        ("arbnav", 2012),
        ("cmncbs", 2010),
        ("cmncbt", 2010),
        ("tam2017", 2017),
        ("pesopcb", 2022),
    ] {
        if tid == needle {
            return Some(known_yr);
        }
    }

    let mut best_priority_year: Option<u16> = None;
    let mut fallback_years: Vec<u16> = Vec::new();
    for line in lower_plain.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || trimmed.contains("page generated")
            || trimmed.contains("haiola")
            || trimmed.contains("ebible.org")
        {
            continue;
        }
        let is_lineage_only = (trimmed.contains("based on")
            || trimmed.contains("derived from")
            || trimmed.contains("originally published")
            || trimmed.contains("first published")
            || trimmed.contains("first edition"))
            && !(trimmed.contains("revised")
                || trimmed.contains("updated")
                || trimmed.contains("copyright")
                || trimmed.contains('©'));
        if is_lineage_only {
            continue;
        }
        let is_meta_line = trimmed.contains("copyright")
            || trimmed.contains('©')
            || trimmed.contains("public domain")
            || trimmed.contains("published")
            || trimmed.contains("revised")
            || trimmed.contains("updated")
            || trimmed.contains("translation")
            || trimmed.contains("edition")
            || trimmed.contains("bible");
        for tok in trimmed.split(|c: char| !c.is_ascii_alphanumeric()) {
            if let Some(yr) = extract_year_from_token(tok) {
                if is_meta_line {
                    best_priority_year = Some(best_priority_year.map_or(yr, |prev| prev.max(yr)));
                } else {
                    fallback_years.push(yr);
                }
            }
        }
    }
    best_priority_year.or_else(|| fallback_years.into_iter().max())
}

pub fn classify_readability_band(lang: &str, translation_id: &str, year: Option<u16>) -> ReadabilityBand {
    let tid = translation_id.trim().to_ascii_lowercase();
    if matches!(
        tid.as_str(),
        "ces1613"
            | "ron1924"
            | "ukr1871"
            | "russyn"
            | "deu1912"
            | "dan1931"
            | "eng-kjv"
            | "engkjv"
            | "arb-vd"
            | "pesopv"
            | "fralsg"
    ) {
        return ReadabilityBand::RedArchaicHold;
    }
    let Some(yr) = year else {
        return ReadabilityBand::UnclassifiedHold;
    };
    let modern_floor = if is_high_diglossia_lang(lang) { 1970 } else { 1990 };
    if yr >= modern_floor {
        ReadabilityBand::GreenModern
    } else if yr >= 1950 && !is_high_diglossia_lang(lang) {
        ReadabilityBand::AmberMidCentury
    } else {
        ReadabilityBand::RedArchaicHold
    }
}

/// Audita el texto HTML de `https://ebible.org/<id>/copr.htm` en memoria (Zero-Network).
pub fn inspect_copr_html_spdx_clause(
    html: &str,
    translation_id: &str,
    lang_code: &str,
) -> CoprAuditResult {
    let tid = translation_id.trim();
    let default_proof = format!("https://ebible.org/{}/copr.htm", tid);
    if html.trim().is_empty() {
        return CoprAuditResult {
            translation_id: tid.to_string(),
            spdx: String::new(),
            proof_url: default_proof,
            has_nd: false,
            has_nc: false,
            inferred_year: None,
            readability_band: ReadabilityBand::UnclassifiedHold,
            reading_register: "unclassified".to_string(),
            verdict: SpdxAuditVerdict::UnknownOrEmpty { raw_len: html.len() },
        };
    }
    let lower_raw = html.to_ascii_lowercase();
    let lower_plain = strip_html_to_plain(&lower_raw);
    let has_nc = lower_raw.contains("by-nc") || lower_plain.contains("noncommercial");
    let nd_reason = contains_nd_restriction(&lower_raw, &lower_plain);
    let inferred_year = infer_publication_year_from_copr(&lower_plain, tid);
    let band = classify_readability_band(lang_code, tid, inferred_year);
    let reading_register = band.reading_register().to_string();

    if let Some(clause) = nd_reason {
        let spdx = if has_nc {
            "CC-BY-NC-ND-4.0"
        } else {
            "CC-BY-ND-4.0"
        };
        return CoprAuditResult {
            translation_id: tid.to_string(),
            spdx: spdx.to_string(),
            proof_url: default_proof,
            has_nd: true,
            has_nc,
            inferred_year,
            readability_band: band,
            reading_register,
            verdict: SpdxAuditVerdict::BlockedNd {
                clause: clause.to_string(),
            },
        };
    }

    if has_nc {
        let spdx = if lower_raw.contains("by-nc-sa") {
            "CC-BY-NC-SA-4.0"
        } else {
            "CC-BY-NC-4.0"
        };
        return CoprAuditResult {
            translation_id: tid.to_string(),
            spdx: spdx.to_string(),
            proof_url: default_proof,
            has_nd: false,
            has_nc: true,
            inferred_year,
            readability_band: band,
            reading_register,
            verdict: SpdxAuditVerdict::BlockedNc {
                clause: "non-commercial (-NC)".to_string(),
            },
        };
    }

    let (spdx, proof_url, verdict) = if lower_raw.contains("creativecommons.org/licenses/by-sa/4.0")
        || lower_plain.contains("attribution-sharealike 4.0")
    {
        let s = "CC-BY-SA-4.0".to_string();
        let u = "https://creativecommons.org/licenses/by-sa/4.0/".to_string();
        (s.clone(), u.clone(), SpdxAuditVerdict::OpenVerified { spdx: s, proof_url: u })
    } else if lower_raw.contains("creativecommons.org/licenses/by-sa/3.0") {
        let s = "CC-BY-SA-3.0".to_string();
        let u = "https://creativecommons.org/licenses/by-sa/3.0/".to_string();
        (s.clone(), u.clone(), SpdxAuditVerdict::OpenVerified { spdx: s, proof_url: u })
    } else if lower_raw.contains("creativecommons.org/licenses/by/3.0") {
        let s = "CC-BY-3.0".to_string();
        let u = "https://creativecommons.org/licenses/by/3.0/".to_string();
        (s.clone(), u.clone(), SpdxAuditVerdict::OpenVerified { spdx: s, proof_url: u })
    } else if lower_raw.contains("creativecommons.org/licenses/by/4.0")
        || lower_plain.contains("attribution 4.0 international")
    {
        let s = "CC-BY-4.0".to_string();
        let u = "https://creativecommons.org/licenses/by/4.0/".to_string();
        (s.clone(), u.clone(), SpdxAuditVerdict::OpenVerified { spdx: s, proof_url: u })
    } else if lower_raw.contains("creativecommons.org/licenses/by-nc-sa/4.0") {
        let s = "CC-BY-NC-SA-4.0".to_string();
        let u = "https://creativecommons.org/licenses/by-nc-sa/4.0/".to_string();
        (s.clone(), u.clone(), SpdxAuditVerdict::OpenVerified { spdx: s, proof_url: u })
    } else if lower_raw.contains("creativecommons.org/licenses/by-nc/4.0") {
        let s = "CC-BY-NC-4.0".to_string();
        let u = "https://creativecommons.org/licenses/by-nc/4.0/".to_string();
        (s.clone(), u.clone(), SpdxAuditVerdict::OpenVerified { spdx: s, proof_url: u })
    } else if lower_raw.contains("creativecommons.org/publicdomain/zero/1.0")
        || lower_plain.contains("creative commons zero")
        || lower_plain.contains("cc0")
    {
        let s = "CC0-1.0".to_string();
        let u = "https://creativecommons.org/publicdomain/zero/1.0/".to_string();
        (s.clone(), u.clone(), SpdxAuditVerdict::OpenVerified { spdx: s, proof_url: u })
    } else if lower_plain.contains("public domain")
        || lower_plain.contains("dedicated to the public domain")
    {
        let s = "Public-Domain".to_string();
        (
            s.clone(),
            default_proof.clone(),
            SpdxAuditVerdict::OpenVerified {
                spdx: s,
                proof_url: default_proof,
            },
        )
    } else if lower_plain.contains("all rights reserved") {
        (
            String::new(),
            default_proof,
            SpdxAuditVerdict::BlockedAllRightsReserved {
                clause: "all rights reserved".to_string(),
            },
        )
    } else {
        (
            String::new(),
            default_proof,
            SpdxAuditVerdict::UnknownOrEmpty {
                raw_len: html.len(),
            },
        )
    };

    CoprAuditResult {
        translation_id: tid.to_string(),
        spdx,
        proof_url,
        has_nd: false,
        has_nc,
        inferred_year,
        readability_band: band,
        reading_register,
        verdict,
    }
}

/// Lee `.cache/ekovoz/copr/<id>.htm` y opcionalmente descarga `https://ebible.org/<id>/copr.htm` si `allow_network = true`.
pub fn audit_cached_or_fetch_copr_html(
    workspace_root: &Path,
    translation_id: &str,
    lang_code: &str,
    allow_network: bool,
) -> Result<CoprAuditResult, String> {
    let safe_id = translation_id.trim().replace(['/', '\\', ':'], "_");
    let cache_dir = workspace_root.join(".cache/ekovoz/copr");
    let cache_path = cache_dir.join(format!("{}.htm", safe_id));
    let html = if cache_path.is_file() {
        fs::read_to_string(&cache_path).map_err(|e| e.to_string())?
    } else if allow_network {
        fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;
        let url = format!("https://ebible.org/{}/copr.htm", translation_id.trim());
        let out = Command::new("curl.exe")
            .args(["-sSL", "--max-time", "20", "--fail", &url])
            .output()
            .map_err(|e| format!("curl.exe failed for {}: {}", url, e))?;
        if !out.status.success() {
            return Err(format!("HTTP error fetching {}", url));
        }
        let body = String::from_utf8_lossy(&out.stdout).to_string();
        if body.trim().is_empty() {
            return Err(format!("Empty copr.htm response from {}", url));
        }
        fs::write(&cache_path, body.as_bytes()).map_err(|e| e.to_string())?;
        body
    } else {
        return Err(format!(
            "copr.htm not cached for {} and allow_network=false",
            translation_id
        ));
    };
    Ok(inspect_copr_html_spdx_clause(&html, translation_id, lang_code))
}

/// Consulta `copr_index.json` antes de leer `.cache/ekovoz/copr/<id>.htm` o la red (`D1-ESC`).
pub fn audit_copr_with_index(
    workspace_root: &Path,
    index: &mut BTreeMap<String, CoprIndexEntry>,
    translation_id: &str,
    lang_code: &str,
    allow_network: bool,
) -> Result<(CoprAuditResult, bool), String> {
    let tid = translation_id.trim();
    if let Some(hit) = index.get(tid) {
        let band = classify_readability_band(lang_code, tid, hit.inferred_year);
        let verdict = if hit.has_nd {
            SpdxAuditVerdict::BlockedNd {
                clause: "cached_index_nd".to_string(),
            }
        } else if hit.has_nc {
            SpdxAuditVerdict::BlockedNc {
                clause: "cached_index_nc".to_string(),
            }
        } else if hit.is_open_no_nd && !hit.spdx.is_empty() {
            SpdxAuditVerdict::OpenVerified {
                spdx: hit.spdx.clone(),
                proof_url: hit.proof_url.clone(),
            }
        } else {
            SpdxAuditVerdict::UnknownOrEmpty { raw_len: 0 }
        };
        return Ok((
            CoprAuditResult {
                translation_id: tid.to_string(),
                spdx: hit.spdx.clone(),
                proof_url: hit.proof_url.clone(),
                has_nd: hit.has_nd,
                has_nc: hit.has_nc,
                inferred_year: hit.inferred_year,
                readability_band: band,
                reading_register: if hit.reading_register.is_empty() {
                    band.reading_register().to_string()
                } else {
                    hit.reading_register.clone()
                },
                verdict,
            },
            false,
        ));
    }
    let res = audit_cached_or_fetch_copr_html(workspace_root, tid, lang_code, allow_network)?;
    index.insert(
        tid.to_string(),
        CoprIndexEntry {
            spdx: res.spdx.clone(),
            proof_url: res.proof_url.clone(),
            has_nd: res.has_nd,
            has_nc: res.has_nc,
            is_open_no_nd: res.is_open_no_nd(),
            inferred_year: res.inferred_year,
            reading_register: res.reading_register.clone(),
        },
    );
    Ok((res, true))
}

#[cfg(test)]
mod tests {
    use super::{
        ReadabilityBand, SpdxAuditVerdict, audit_copr_with_index, inspect_copr_html_spdx_clause,
        load_copr_index, save_copr_index,
    };

    #[test]
    fn test_mod04_verifies_open_pd_and_cc_by_sa_and_blocks_nd_fail_closed() {
        let engbsb = r#"<html><body><p>Berean Standard Bible (2023). Dedicated to the Public Domain.</p></body></html>"#;
        let r_bsb = inspect_copr_html_spdx_clause(engbsb, "engbsb", "en");
        assert!(r_bsb.is_open_no_nd());
        assert_eq!(r_bsb.spdx, "Public-Domain");
        assert_eq!(r_bsb.readability_band, ReadabilityBand::GreenModern);

        let arbnav = r#"<html><body><p>Biblica® Open Ketab El Hayat™ 2012. <a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA 4.0</a></p></body></html>"#;
        let r_arb = inspect_copr_html_spdx_clause(arbnav, "arbnav", "ar");
        assert!(r_arb.is_open_no_nd());
        assert_eq!(r_arb.spdx, "CC-BY-SA-4.0");
        assert_eq!(r_arb.readability_band, ReadabilityBand::GreenModern);

        let polubg = r#"<html><body><a href="https://creativecommons.org/licenses/by-nd/4.0/">CC BY-ND 4.0</a> Public Domain note</body></html>"#;
        let r_pol = inspect_copr_html_spdx_clause(polubg, "polubg", "pl");
        assert!(!r_pol.is_open_no_nd());
        assert!(matches!(r_pol.verdict, SpdxAuditVerdict::BlockedNd { .. }));

        let ayt = r#"<html><body><a href="https://creativecommons.org/licenses/by-nc-sa/4.0/">CC BY-NC-SA 4.0</a> noncommercial</body></html>"#;
        let r_ayt = inspect_copr_html_spdx_clause(ayt, "indayt", "id");
        assert!(!r_ayt.is_open_no_nd());
        assert!(matches!(r_ayt.verdict, SpdxAuditVerdict::BlockedNc { .. }));
    }

    #[test]
    fn test_mod04_enforces_red_archaic_hold_for_1613_and_diglossic_classical() {
        let ces1613 = r#"<html><body><p>Bible Kralická 1613. Public Domain.</p></body></html>"#;
        let r_ces = inspect_copr_html_spdx_clause(ces1613, "ces1613", "ces");
        assert!(r_ces.is_open_no_nd());
        assert_eq!(r_ces.readability_band, ReadabilityBand::RedArchaicHold);
        assert_eq!(r_ces.reading_register, "archaic_hold");

        let arb_vd = r#"<html><body><p>Arabic Van Dyck Bible 1865. Public Domain.</p></body></html>"#;
        let r_vd = inspect_copr_html_spdx_clause(arb_vd, "arb-vd", "ar");
        assert_eq!(r_vd.readability_band, ReadabilityBand::RedArchaicHold);
    }

    #[test]
    fn test_esc02_copr_index_persists_cached_clauses_without_network() {
        let tmp = tempfile::tempdir().unwrap();
        let copr_dir = tmp.path().join(".cache/ekovoz/copr");
        std::fs::create_dir_all(&copr_dir).unwrap();
        std::fs::write(
            copr_dir.join("biblicatest.htm"),
            r#"<html><body><p>Biblica 2020 <a href="https://creativecommons.org/licenses/by-sa/4.0/">CC BY-SA 4.0</a></p></body></html>"#,
        )
        .unwrap();
        let mut idx = load_copr_index(tmp.path());
        let (res, dirty) =
            audit_copr_with_index(tmp.path(), &mut idx, "biblicatest", "sw", false).unwrap();
        assert!(dirty);
        assert!(res.is_open_no_nd());
        assert_eq!(res.spdx, "CC-BY-SA-4.0");
        save_copr_index(tmp.path(), &idx).unwrap();
        let reloaded = load_copr_index(tmp.path());
        assert_eq!(reloaded.get("biblicatest").map(|e| e.spdx.as_str()), Some("CC-BY-SA-4.0"));
    }

    #[test]
    fn test_d6_rc_max_revision_year_recovers_biblica_and_preserves_archaic_blacklist() {
        let biblica = "<html><body>Copyright © 1866, 1982, 2020 Biblica, Inc. CC-BY-SA-4.0</body></html>";
        let res = inspect_copr_html_spdx_clause(biblica, "hil", "hil");
        assert_eq!(res.inferred_year, Some(2020));
        assert_eq!(res.readability_band, ReadabilityBand::GreenModern);

        let lineage = "<html><body>Based on the 1611 KJV.<br>Copyright © 1907 Danish Bible Society</body></html>";
        let res_dan = inspect_copr_html_spdx_clause(lineage, "dan1931", "dan");
        assert_eq!(res_dan.inferred_year, Some(1907));
        assert_eq!(res_dan.readability_band, ReadabilityBand::RedArchaicHold);
    }
}
