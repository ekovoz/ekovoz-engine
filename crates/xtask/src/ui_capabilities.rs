//! Verificador formal de capacidades de UI (`web/ui_capabilities.toml`, Ronda 20 `D7`, `D8`, `S26`).
//! Garantiza que cada capacidad declarada como `public-ui` tenga selector real en `web/index.html`,
//! módulo y función exportada real en `web/`, y caso de prueba real en `web/**/*.test.mjs`,
//! que `0` atributos cosméticos `data-inv`, `data-fn` o `UNMOUNTED_CLIENT_FN` sobrevivan en HTML (`DEB-R20-07`),
//! y que las herramientas `editor-cli` no se filtren como controles huérfanos en la UI pública.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct PublicCapabilitySpec {
    pub id: String,
    pub exposure_tier: String,
    pub release_stage: Option<String>,
    pub intent: Option<String>,
    pub canonical_owner: Option<String>,
    pub template_module: Option<String>,
    pub selector: String,
    pub module: String,
    pub handler: String,
    pub test_file: String,
    pub test_name: String,
}

#[derive(Debug, Clone)]
pub struct EditorCliCapabilitySpec {
    pub id: String,
    pub exposure_tier: String,
    pub cli_subcommand: String,
    pub reason: String,
}

#[derive(Debug, Clone)]
pub struct UiCapabilitiesManifest {
    pub public_ui: Vec<PublicCapabilitySpec>,
    pub editor_cli: Vec<EditorCliCapabilitySpec>,
}

/// Parsea `web/ui_capabilities.toml` de forma determinista.
pub fn parse_ui_capabilities_toml(raw: &str) -> Result<UiCapabilitiesManifest, String> {
    let mut public_ui = Vec::new();
    let mut editor_cli = Vec::new();

    let mut current_section = String::new();
    let mut fields: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();

    let flush_section = |sec: &str,
                         map: &std::collections::BTreeMap<String, String>,
                         pub_out: &mut Vec<PublicCapabilitySpec>,
                         cli_out: &mut Vec<EditorCliCapabilitySpec>|
     -> Result<(), String> {
        if let Some(id) = sec.strip_prefix("capability.") {
            let surface = map
                .get("surface")
                .map(|s| s.as_str())
                .ok_or_else(|| format!("Capability '{}' missing 'surface'", id))?;
            let exposure_tier = map
                .get("exposure_tier")
                .cloned()
                .ok_or_else(|| format!("Capability '{}' missing 'exposure_tier'", id))?;
            if !matches!(
                exposure_tier.as_str(),
                "primary-stage" | "drawer-secondary" | "draft-maintainer-gated" | "editor-cli"
            ) {
                return Err(format!(
                    "Capability '{}' has invalid exposure_tier '{}'",
                    id, exposure_tier
                ));
            }
            match surface {
                "public-ui" | "l1" | "l2" => {
                    let selector = map
                        .get("selector")
                        .cloned()
                        .ok_or_else(|| format!("Capability '{}' missing 'selector'", id))?;
                    let module = map
                        .get("module")
                        .cloned()
                        .ok_or_else(|| format!("Capability '{}' missing 'module'", id))?;
                    let handler = map
                        .get("handler")
                        .cloned()
                        .ok_or_else(|| format!("Capability '{}' missing 'handler'", id))?;
                    let test_file = map
                        .get("test_file")
                        .cloned()
                        .ok_or_else(|| format!("Capability '{}' missing 'test_file'", id))?;
                    let test_name = map
                        .get("test_name")
                        .cloned()
                        .ok_or_else(|| format!("Capability '{}' missing 'test_name'", id))?;
                    let release_stage = map.get("release_stage").cloned();
                    if let Some(ref st) = release_stage
                        && !matches!(st.as_str(), "public" | "draft")
                    {
                        return Err(format!(
                            "Capability '{}' has invalid release_stage '{}' (expected 'public' or 'draft')",
                            id, st
                        ));
                    }
                    if exposure_tier == "editor-cli" {
                        return Err(format!(
                            "Public capability '{}' cannot use exposure_tier 'editor-cli'",
                            id
                        ));
                    }
                    if release_stage.as_deref() == Some("draft")
                        && exposure_tier != "draft-maintainer-gated"
                    {
                        return Err(format!(
                            "Draft capability '{}' must keep exposure_tier = 'draft-maintainer-gated'",
                            id
                        ));
                    }
                    if exposure_tier == "draft-maintainer-gated"
                        && release_stage.as_deref() != Some("draft")
                    {
                        return Err(format!(
                            "Capability '{}' with exposure_tier = 'draft-maintainer-gated' must also declare release_stage = 'draft'",
                            id
                        ));
                    }
                    let intent = map.get("intent").cloned();
                    let canonical_owner = map.get("canonical_owner").cloned();
                    let template_module = map.get("template_module").cloned();
                    pub_out.push(PublicCapabilitySpec {
                        id: id.to_string(),
                        exposure_tier,
                        release_stage,
                        intent,
                        canonical_owner,
                        template_module,
                        selector,
                        module,
                        handler,
                        test_file,
                        test_name,
                    });
                }
                "editor-cli" | "cli" => {
                    if exposure_tier != "editor-cli" {
                        return Err(format!(
                            "Editor-CLI capability '{}' must declare exposure_tier = 'editor-cli'",
                            id
                        ));
                    }
                    let cli_subcommand = map
                        .get("cli_subcommand")
                        .cloned()
                        .ok_or_else(|| format!("Capability '{}' missing 'cli_subcommand'", id))?;
                    let reason = map
                        .get("reason")
                        .cloned()
                        .ok_or_else(|| format!("Capability '{}' missing 'reason'", id))?;
                    cli_out.push(EditorCliCapabilitySpec {
                        id: id.to_string(),
                        exposure_tier,
                        cli_subcommand,
                        reason,
                    });
                }
                other => {
                    return Err(format!(
                        "Capability '{}' has unsupported surface '{}'",
                        id, other
                    ));
                }
            }
        }
        Ok(())
    };

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            flush_section(&current_section, &fields, &mut public_ui, &mut editor_cli)?;
            current_section = trimmed[1..trimmed.len() - 1].trim().to_string();
            fields.clear();
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            let key = k.trim().to_string();
            if fields.contains_key(&key) {
                return Err(format!(
                    "Duplicate key '{}' inside section '[{}]'",
                    key, current_section
                ));
            }
            let val = v.trim().trim_matches(|c| c == '"' || c == '\'').to_string();
            fields.insert(key, val);
        }
    }
    flush_section(&current_section, &fields, &mut public_ui, &mut editor_cli)?;

    if public_ui.is_empty() {
        return Err("ui_capabilities.toml contains 0 public-ui capabilities".to_string());
    }
    Ok(UiCapabilitiesManifest {
        public_ui,
        editor_cli,
    })
}

/// Verifica un manifiesto `UiCapabilitiesManifest` contra el árbol `web/` en `workspace_root`.
fn verify_ui_capabilities_manifest(
    workspace_root: &Path,
    manifest: &UiCapabilitiesManifest,
) -> Result<(), String> {
    let mut errors: Vec<String> = Vec::new();
    let web_dir = workspace_root.join("web");
    let index_html = match fs::read_to_string(web_dir.join("index.html")) {
        Ok(s) => s,
        Err(e) => return Err(format!("Failed reading web/index.html: {}", e)),
    };

    // D1-R+ (ARB-EKOVOZ-60): Garantizar que web/ekovoz.html y los 16 clones estáticos web/<lang>/ estén eliminados
    if web_dir.join("ekovoz.html").exists() {
        errors.push("D1-R+ violation: web/ekovoz.html clone still exists on disk".to_string());
    }
    for loc_slug in [
        "ar", "bn", "en", "es", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "tr", "ur",
        "zh",
    ] {
        if web_dir.join(loc_slug).exists() {
            errors.push(format!(
                "D1-R+ violation: static locale clone directory 'web/{}' still exists on disk",
                loc_slug
            ));
        }
    }

    // D10B+ (DEB-V2C-12): Garantizar que web/ contenga 0 suites *.test.mjs (reubicadas en tests/web/)
    fn collect_test_mjs_in_web(dir: &Path, out: &mut Vec<String>) {
        if let Ok(rd) = fs::read_dir(dir) {
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    collect_test_mjs_in_web(&p, out);
                } else if p
                    .file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.ends_with(".test.mjs"))
                {
                    out.push(format!(
                        "DEB-V2C-12 violation: test suite '{}' still inside deployable web/ tree",
                        p.display()
                    ));
                }
            }
        }
    }
    collect_test_mjs_in_web(&web_dir, &mut errors);

    // 1. Cero atributos cosméticos data-inv, data-fn o UNMOUNTED_CLIENT_FN (DEB-R20-07)
    for forbidden in ["data-inv=", "data-fn=", "UNMOUNTED_CLIENT_FN"] {
        if index_html.contains(forbidden) {
            errors.push(format!(
                "DEB-R20-07 violation: web/index.html still contains cosmetic attribute '{}'",
                forbidden
            ));
        }
    }

    // 2. Verificar cada capacidad public-ui en modo Fail-Collect: colisiones 1:1, selector en HTML/template, handler y test
    let mut seen_selectors: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    for cap in &manifest.public_ui {
        if let Some(prev_id) = seen_selectors.get(&cap.selector) {
            errors.push(format!(
                "Selector collision '{}' between '{}' and '{}'",
                cap.selector, prev_id, cap.id
            ));
        } else {
            seen_selectors.insert(cap.selector.clone(), cap.id.clone());
        }

        let mut needle = if let Some(id_attr) = cap.selector.strip_prefix('#') {
            format!("id=\"{}\"", id_attr)
        } else if let Some(rest) = cap.selector.strip_prefix("[data-capability=")
            && let Some(cap_name) = rest.strip_suffix(']').map(|s| s.trim_matches(|c| c == '"' || c == '\''))
        {
            format!("data-capability=\"{}\"", cap_name)
        } else {
            errors.push(format!(
                "Selector '{}' must start with '#' or '[data-capability=...'",
                cap.selector
            ));
            continue;
        };
        let tmpl_src = cap
            .template_module
            .as_ref()
            .and_then(|rel| fs::read_to_string(web_dir.join(rel)).ok());
        let matches_target = |haystack: &str, ndl: &str| -> bool {
            if haystack.contains(ndl) {
                return true;
            }
            if let Some(id_prefix) = ndl.strip_suffix('"') {
                return haystack.contains(&format!("{}${{", id_prefix));
            }
            false
        };
        let mut found_html = index_html.contains(&needle);
        let mut found_tmpl = tmpl_src
            .as_deref()
            .is_some_and(|s| matches_target(s, &needle));
        if !found_html
            && !found_tmpl
            && let Some(owner_id) = cap.canonical_owner.as_deref().and_then(|s| s.strip_prefix('#'))
        {
            let owner_needle = format!("id=\"{}\"", owner_id);
            let owner_in_html = index_html.contains(&owner_needle);
            let owner_in_tmpl = tmpl_src
                .as_deref()
                .is_some_and(|s| matches_target(s, &owner_needle));
            if owner_in_html || owner_in_tmpl {
                needle = owner_needle;
                found_html = owner_in_html;
                found_tmpl = owner_in_tmpl;
            }
        }
        if !found_html && !found_tmpl {
            errors.push(format!(
                "Public capability '{}' selector '{}' not found in web/index.html{}",
                cap.id,
                cap.selector,
                cap.template_module
                    .as_ref()
                    .map(|m| format!(" or template_module '{}'", m))
                    .unwrap_or_default()
            ));
        } else {
            let effective_sel = needle
                .strip_prefix("id=\"")
                .and_then(|s| s.strip_suffix('"'))
                .map(|s| format!("#{}", s))
                .unwrap_or_else(|| cap.selector.clone());
            if cap.release_stage.as_deref() != Some("draft")
                && found_html
                && !matches!(
                    effective_sel.as_str(),
                    "#bibleEasyDrawerPanel"
                        | "#biblePrintEditionsSheet"
                        | "#bibleFieldWorkshopSheet"
                        | "#bibleShareAndAuditSheet"
                        | "#bibleOfflineLibrarySheet"
                        | "#tandaWorkerProgressWrap"
                        | "#btnCancelTandaPdfJob"
                        | "#stickyDrawerContextHeader"
                        | "#appearancePopover"
                        | "#mobileSheetBackdrop"
                        | "#stealthClassCReceiptHost"
                        | "#tanda-offline-font-notice"
                        | "#bibleChapterPericopesRibbon"
                        | "#nsm65StratumCard"
                        | "#studyUbsAccordion"
                        | "#studyOnomasticonAccordion"
                        | "#studyRealiaAccordion"
                        | "#studyTskFormulaicAccordion"
                        | "#bibleAnalyticalThermometerPanel"
                        | "#studyOrthographyAccordion"
                        | "#bibleOrthographyPills"
                        | "#proBovedaStudyAccordionSlot"
                        | "#philologyRosettaStaticHost"
                        | "#diachronicSubstitutionsDetails"
                        | "#workshopDraftValidatorHost"
                )
                && let Some(id_pos) = index_html.find(&needle)
            {
                let tag_start = index_html[..id_pos].rfind('<').unwrap_or(id_pos);
                if let Some(rel_end) = index_html[id_pos..].find('>') {
                    let open_tag = &index_html[tag_start..=id_pos + rel_end];
                    let has_static_hidden = open_tag
                        .split_whitespace()
                        .any(|tok| tok == "hidden" || tok.starts_with("hidden=") || tok.ends_with("hidden>"));
                    if has_static_hidden {
                        errors.push(format!(
                            "HIG14 non-vacuous visibility violation: public-ui capability '{}' selector '{}' carries permanent static `hidden` attribute in web/index.html",
                            cap.id, cap.selector
                        ));
                    }
                }
            }
        }

        let mod_path = web_dir.join(&cap.module);
        match fs::read_to_string(&mod_path) {
            Err(e) => {
                errors.push(format!(
                    "Public capability '{}' module '{}' unreadable: {}",
                    cap.id,
                    mod_path.display(),
                    e
                ));
            }
            Ok(mut mod_src) => {
                if let (Some(parent), Some(stem)) = (
                    mod_path.parent(),
                    mod_path.file_stem().and_then(|s| s.to_str()),
                ) {
                    let prefix = format!("{}_", stem);
                    if let Ok(rd) = fs::read_dir(parent) {
                        for entry in rd.flatten() {
                            let p = entry.path();
                            if let Some(fname) = p.file_name().and_then(|s| s.to_str())
                                && fname.starts_with(&prefix)
                                && fname.ends_with(".js")
                                && let Ok(leaf) = fs::read_to_string(&p)
                            {
                                mod_src.push('\n');
                                mod_src.push_str(&leaf);
                            }
                        }
                    }
                }
                let export_fn = format!("export function {}", cap.handler);
                let export_async_fn = format!("export async function {}", cap.handler);
                let export_class = format!("export class {}", cap.handler);
                let export_const = format!("export const {}", cap.handler);
                let export_list = cap.handler.clone();
                if !mod_src.contains(&export_fn)
                    && !mod_src.contains(&export_async_fn)
                    && !mod_src.contains(&export_class)
                    && !mod_src.contains(&export_const)
                    && !(mod_src.contains("export {") && mod_src.contains(&export_list))
                {
                    errors.push(format!(
                        "Public capability '{}' handler '{}' is not exported by 'web/{}'",
                        cap.id, cap.handler, cap.module
                    ));
                }
            }
        }

        let test_basename = Path::new(&cap.test_file)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&cap.test_file);
        let relocated_test_path = workspace_root.join("tests/web").join(test_basename);
        let test_path = if relocated_test_path.is_file() {
            relocated_test_path
        } else {
            let nested_relocated = workspace_root.join("tests/web").join(&cap.test_file);
            if nested_relocated.is_file() {
                nested_relocated
            } else {
                web_dir.join(&cap.test_file)
            }
        };
        match fs::read_to_string(&test_path) {
            Err(e) => {
                errors.push(format!(
                    "Public capability '{}' test file '{}' unreadable: {}",
                    cap.id,
                    test_path.display(),
                    e
                ));
            }
            Ok(test_src) => {
                if !test_src.contains(&cap.test_name) {
                    errors.push(format!(
                        "Public capability '{}' test '{}' not found in 'web/{}'",
                        cap.id, cap.test_name, cap.test_file
                    ));
                }
            }
        }
    }

    // 3. Verificar que las capacidades editor-cli tengan justificación y no aparezcan como controles huérfanos en web/index.html
    for cli_cap in &manifest.editor_cli {
        if cli_cap.reason.trim().is_empty() {
            errors.push(format!(
                "Editor-CLI capability '{}' lacks non-empty reason",
                cli_cap.id
            ));
        }
        let leak_cli = format!("ekovoz {}", cli_cap.cli_subcommand);
        let leak_bin = format!("ekovoz-cli {}", cli_cap.cli_subcommand);
        if index_html.contains(&leak_cli) || index_html.contains(&leak_bin) {
            errors.push(format!(
                "Editor-CLI capability '{}' ('{}') leaked into web/index.html",
                cli_cap.id, cli_cap.cli_subcommand
            ));
        }
    }

    // 3b. Aislamiento estricto L1/L2: tokens Rust/NLP internos vetados en web/index.html
    for forbidden_l2 in [
        "raw_preview",
        "core_surface_score",
        "fountain_lt_probe_packets",
        "MACULA:",
        "concepticon",
        "chrF++",
        "Zstd -54%",
        "Juan Simplex",
        "screen-to-camera",
        "optical_qr_rx",
    ] {
        if index_html.contains(forbidden_l2) {
            errors.push(format!(
                "L1/L2 isolation violation: technical token '{}' leaked into web/index.html",
                forbidden_l2
            ));
        }
    }

    // 4. Verificar clausura del grafo de módulos ESM desde web/mostrador.js (D13-C+ · DEB-R22-13)
    if let Err(e) = verify_mostrador_esm_reachability_graph(workspace_root) {
        errors.push(e);
    }

    // 5. Verificar subtipado estructural de esquemas DTO Rust -> JS sin [DTO-DROP] (D8-A+ · R33)
    if let Err(e) = verify_structural_dto_subtyping(workspace_root) {
        errors.push(e);
    }

    if !errors.is_empty() {
        return Err(format!(
            "UI capabilities Fail-Collect ({} violation(s)):\n  - {}",
            errors.len(),
            errors.join("\n  - ")
        ));
    }

    Ok(())
}

/// Verifica que todos los módulos `.js` de producción bajo `web/mostrador/` sean alcanzables
/// transitivamente desde los puntos de entrada vivos (`web/mostrador.js` o `web/datos/datos.js`) y que cada `import ... from './...'`
/// apunte a un archivo real existente (`D13-C+`, `DEB-R22-13`, `SLICE-RC-B03`).
pub fn verify_mostrador_esm_reachability_graph(workspace_root: &Path) -> Result<usize, String> {
    let web_dir = workspace_root.join("web");
    let entry_js = web_dir.join("mostrador.js");
    if !entry_js.is_file() {
        return Err(format!("Missing ESM entrypoint {}", entry_js.display()));
    }

    let mostrador_dir = web_dir.join("mostrador");
    let mut prod_modules = std::collections::BTreeSet::new();
    if mostrador_dir.is_dir() {
        for entry in fs::read_dir(&mostrador_dir)
            .map_err(|e| e.to_string())?
            .flatten()
        {
            let p = entry.path();
            if p.is_file()
                && let Some(name) = p.file_name().and_then(|s| s.to_str())
                && name.ends_with(".js")
                && !name.ends_with(".test.js")
                && !name.ends_with(".test.mjs")
                && !name.ends_with(".spec.js")
                && let Ok(canon) = p.canonicalize()
            {
                prod_modules.insert(canon);
            }
        }
    }

    let mut visited = std::collections::BTreeSet::new();
    let mut queue = std::collections::VecDeque::new();
    let canon_entry = entry_js.canonicalize().map_err(|e| e.to_string())?;
    visited.insert(canon_entry.clone());
    queue.push_back(canon_entry);
    let datos_entry_js = web_dir.join("datos").join("datos.js");
    if datos_entry_js.is_file()
        && let Ok(canon_datos) = datos_entry_js.canonicalize()
        && visited.insert(canon_datos.clone())
    {
        queue.push_back(canon_datos);
    }

    while let Some(curr) = queue.pop_front() {
        if curr.file_name().and_then(|s| s.to_str()) == Some("evangelios_v2_boot.js") {
            for bundled in [
                "uax24_script_core.js",
                "evangelios_v2_core.js",
                "evangelios_v2_render.js",
                "evangelios_v2_stage.js",
            ] {
                let bpath = mostrador_dir.join(bundled);
                if bpath.is_file()
                    && let Ok(canon_b) = bpath.canonicalize()
                    && visited.insert(canon_b.clone())
                {
                    queue.push_back(canon_b);
                }
            }
        }
        let src = fs::read_to_string(&curr).map_err(|e| e.to_string())?;
        let parent = curr.parent().unwrap_or(&web_dir);
        for marker in ["from ", "import("] {
            let mut cursor = src.as_str();
            while let Some(pos) = cursor.find(marker) {
                let after = &cursor[pos + marker.len()..];
                let trimmed = after.trim_start();
                let quote = trimmed.chars().next().unwrap_or(' ');
                if (quote == '"' || quote == '\'') && trimmed.len() > 1 {
                    let rest = &trimmed[1..];
                    if let Some(end_q) = rest.find(quote) {
                        let spec = &rest[..end_q];
                        if spec.starts_with("./") || spec.starts_with("../") {
                            let resolved = parent.join(spec);
                            if !resolved.is_file() {
                                return Err(format!(
                                    "Unresolved ESM relative import '{}' in {}",
                                    spec,
                                    curr.display()
                                ));
                            }
                            if let Ok(canon_dep) = resolved.canonicalize()
                                && visited.insert(canon_dep.clone())
                            {
                                queue.push_back(canon_dep);
                            }
                        }
                        cursor = &rest[end_q + 1..];
                        continue;
                    }
                }
                cursor = after;
            }
        }
    }

    for prod_mod in &prod_modules {
        if !visited.contains(prod_mod) {
            return Err(format!(
                "Orphan ESM module in web/mostrador/ not reachable from web/mostrador.js or web/datos/datos.js: {}",
                prod_mod.display()
            ));
        }
    }

    Ok(prod_modules.len())
}

/// Punto de entrada conveniente para validar `web/ui_capabilities.toml` en el workspace.
pub fn verify_workspace_ui_capabilities(
    workspace_root: &Path,
) -> Result<UiCapabilitiesManifest, String> {
    let toml_path = workspace_root.join("web/ui_capabilities.toml");
    let raw = fs::read_to_string(&toml_path)
        .map_err(|e| format!("Failed reading {}: {}", toml_path.display(), e))?;
    let manifest = parse_ui_capabilities_toml(&raw)?;
    verify_ui_capabilities_manifest(workspace_root, &manifest)?;
    verify_bijective_artifact_and_zero_toy_tables_contract(workspace_root)?;
    verify_ergos_360_and_canonical_seo_contract(workspace_root)?;
    verify_r34_foveal_fold_and_dosis_harel_button_partition(workspace_root)?;
    Ok(manifest)
}

mod legacy_rounds;
pub use legacy_rounds::{
    verify_bijective_artifact_and_zero_toy_tables_contract,
    verify_ergos_360_and_canonical_seo_contract,
    verify_r34_foveal_fold_and_dosis_harel_button_partition,
    verify_reactive_router_and_dom_bindings_contract,
    verify_structural_dto_subtyping,
};

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace_root() -> std::path::PathBuf {
        editorial_core::language::resolve_workspace_root()
    }

    #[test]
    fn all_public_ui_capabilities_have_selector_handler_and_test() {
        let root = workspace_root();
        let manifest = verify_workspace_ui_capabilities(&root)
            .expect("web/ui_capabilities.toml must pass full verification");
        assert!(
            manifest.public_ui.len() >= 12,
            "Expected >= 12 verified public-ui capabilities, got {}",
            manifest.public_ui.len()
        );
    }

    #[test]
    fn zero_data_inv_or_unmounted_client_fn_in_html() {
        let root = workspace_root();
        let index_html = fs::read_to_string(root.join("web/index.html")).unwrap();
        assert!(
            !root.join("web/ekovoz.html").exists(),
            "D1-R+: web/ekovoz.html must not exist"
        );
        assert!(!index_html.contains("data-inv="));
        assert!(!index_html.contains("data-fn="));
        assert!(!index_html.contains("UNMOUNTED_CLIENT_FN"));
    }

    #[test]
    fn editor_cli_capabilities_absent_from_public_html() {
        let root = workspace_root();
        let manifest = verify_workspace_ui_capabilities(&root).unwrap();
        assert_eq!(manifest.editor_cli.len(), 21);
        let index_html = fs::read_to_string(root.join("web/index.html")).unwrap();
        for c in &manifest.editor_cli {
            assert!(!index_html.contains(&format!("ekovoz {}", c.cli_subcommand)));
            assert!(!index_html.contains(&format!("ekovoz-cli {}", c.cli_subcommand)));
        }
    }

    #[test]
    fn detects_broken_handler_reference() {
        let root = workspace_root();
        let raw = fs::read_to_string(root.join("web/ui_capabilities.toml")).unwrap();
        let mut manifest = parse_ui_capabilities_toml(&raw).unwrap();
        manifest.public_ui[0].handler = "nonExistentGhostHandler999".to_string();
        let res = verify_ui_capabilities_manifest(&root, &manifest);
        assert!(
            res.is_err(),
            "Verifier must fail when a capability points to a non-existent handler"
        );
    }

    #[test]
    fn test_mostrador_esm_reachability_graph_has_zero_orphan_modules() {
        let root = workspace_root();
        let count = verify_mostrador_esm_reachability_graph(&root)
            .expect("All web/mostrador/*.js modules must be reachable from web/mostrador.js");
        assert!(
            count >= 12,
            "Expected >= 12 production ESM modules in web/mostrador/, got {}",
            count
        );
    }

    #[test]
    fn test_d8_r_plus_bijective_artifact_and_zero_toy_tables_contract() {
        let root = workspace_root();
        verify_bijective_artifact_and_zero_toy_tables_contract(&root)
            .expect("D8-R+: All compiled JSON/WASM artifacts must be SHA-256 pinned, loaded by data_layer.js, and zero Object.freeze toy tables may exist");
    }

    #[test]
    fn test_d1_to_d8_e_plus_ergos_360_and_canonical_seo_contract() {
        let root = workspace_root();
        verify_ergos_360_and_canonical_seo_contract(&root)
            .expect("D1-E+..D8-E+: Ergos 360px Pelli-Bouma, WCAG AAA contrast, Harel orthogonal product state, SW graph closure, and canonical ?lang= SEO must pass");
    }

    #[test]
    fn test_d52_to_d59_arb_ekovoz_64_apple_hig_and_u7_rosetta_contract() {
        let root = workspace_root();
        let manifest = verify_workspace_ui_capabilities(&root)
            .expect("ARB-EKOVOZ-64: Workspace UI capabilities and Apple HIG / U7 Rosetta contracts must pass");
        assert!(
            manifest
                .public_ui
                .iter()
                .any(|c| c.id == "philology_rosetta_explorer_u7"),
            "Must include philology_rosetta_explorer_u7 in web/ui_capabilities.toml"
        );
    }

    #[test]
    fn reactive_router_url_lens_and_dom_bindings_contract_holds() {
        let root = workspace_root();
        verify_reactive_router_and_dom_bindings_contract(&root)
            .expect("D62..D70 (ARB-EKOVOZ-65): Reactive router, quotient lens, focus preservation, and zero-404 contract must hold");
        let manifest = verify_workspace_ui_capabilities(&root)
            .expect("All capabilities including felices_preview_carousel_modal must verify");
        assert!(
            manifest
                .public_ui
                .iter()
                .any(|c| c.id == "felices_preview_carousel_modal"),
            "Must include felices_preview_carousel_modal in web/ui_capabilities.toml"
        );
    }

    #[test]
    fn test_d71_to_d80_arb_ekovoz_61_triple_provenance_closure_and_zero_debris_contract() {
        let root = workspace_root();
        let manifest = verify_workspace_ui_capabilities(&root)
            .expect("D71..D80 (ARB-EKOVOZ-61 / GOLD-631): Triple provenance closure and zero debris contract must pass");
        for cap_id in [
            "paper_format_toggle_carta_a4",
            "evangelios_polyglot_7_lang_selector",
            "bible_chapter_pericopes_ribbon",
            "felices_socratic_wonder_card",
        ] {
            assert!(
                manifest.public_ui.iter().any(|c| c.id == cap_id),
                "Expected capability '{}' in web/ui_capabilities.toml",
                cap_id
            );
        }
        for draft_cap in [
            "evangelios_polyglot_7_lang_selector",
            "evangelios_unified_header_and_print",
        ] {
            let spec = manifest
                .public_ui
                .iter()
                .find(|c| c.id == draft_cap)
                .expect("Evangelios draft capability must stay registered");
            assert_eq!(
                spec.release_stage.as_deref(),
                Some("public"),
                "Evangelios V2 graduation: '{}' must carry release_stage = \"public\"",
                draft_cap
            );
        }
    }

    #[test]
    fn test_d1_to_d9_b_plus_plus_vpl_dom_bijection_and_8_artifact_schema_closure() {
        let root = workspace_root();
        verify_reactive_router_and_dom_bindings_contract(&root)
            .expect("D1-B++..D9-B++ (GOLD-647): VPL DOM bijection, 8-artifact schema closure, and drawer seam must pass");
        for drawer_seam in [
            "web/mostrador/drawer_study.js",
            "web/mostrador/drawer_print.js",
            "web/mostrador/drawer_share.js",
        ] {
            assert!(
                root.join(drawer_seam).is_file(),
                "D9-B++: {drawer_seam} must exist"
            );
        }
    }

    #[test]
    fn test_d1_to_d10_r32_zero_orphan_esm_and_full_backend_surface_parity() {
        let root = workspace_root();
        let count = verify_mostrador_esm_reachability_graph(&root)
            .expect("D1-R32 / D8-R32: Zero orphan ESM modules in web/mostrador/ reachable from web/mostrador.js");
        assert!(
            count >= 13,
            "Expected >= 13 reachable ESM modules including offline_mesh.js and drawer_hydrators.js"
        );
        verify_reactive_router_and_dom_bindings_contract(&root)
            .expect("D1-R32..D10-R32 (ARB-EKOVOZ-69 / GOLD-648): Full backend surface parity and zero duplicate DOM injection must pass");
    }

    #[test]
    fn test_d1_to_d12_r33_structural_dto_subtyping_and_zero_orphan_capabilities() {
        let root = workspace_root();
        verify_structural_dto_subtyping(&root)
            .expect("D6-B+ (ARB-EKOVOZ-70): Structural DTO subtyping between Rust web_data.rs JSON artifacts and JS consumers must hold with zero DTO-DROP");
    }

    #[test]
    fn lock_r34_foveal_fold_and_dosis_harel_button_partition_and_live_photocopy_badge() {
        let root = workspace_root();
        verify_r34_foveal_fold_and_dosis_harel_button_partition(&root)
            .expect("R34 (ARB-EKOVOZ-71 / GOLD-652): Foveal fold, Dosis Harel button partition, live photocopy badge, Fitts 48px, and 3NF NSM/Realia lexicon must hold");
    }

    #[test]
    fn test_r13_exposure_tier_contract_and_draft_protection() {
        let root = workspace_root();
        let raw = fs::read_to_string(root.join("web/ui_capabilities.toml")).unwrap();
        let manifest = parse_ui_capabilities_toml(&raw)
            .expect("web/ui_capabilities.toml must declare valid exposure_tier on all entries");
        assert!(
            manifest
                .public_ui
                .iter()
                .any(|c| c.id == "print_first_stage_ribbon" && c.exposure_tier == "primary-stage")
        );
        let draft_protected = manifest
            .public_ui
            .iter()
            .filter(|c| c.release_stage.as_deref() == Some("draft"))
            .collect::<Vec<_>>();
        assert!(draft_protected.len() <= 2);
        assert!(
            draft_protected
                .iter()
                .all(|c| c.exposure_tier == "draft-maintainer-gated")
        );
        let bad_toml = if raw.contains("exposure_tier = \"draft-maintainer-gated\"") {
            raw.replace(
                "exposure_tier = \"draft-maintainer-gated\"",
                "exposure_tier = \"primary-stage\"",
            )
        } else {
            raw.replacen(
                "[capability.reading_language_selector]",
                "[capability.reading_language_selector]\nrelease_stage = \"draft\"",
                1,
            )
        };
        assert!(
            parse_ui_capabilities_toml(&bad_toml).is_err(),
            "Draft capability promoted to primary-stage must fail closed"
        );
    }

    #[test]
    fn hig14_non_vacuous_lock_rejects_static_hidden_public_selector() {
        let root = workspace_root();
        let manifest = verify_workspace_ui_capabilities(&root)
            .expect("Current web/index.html and web/ui_capabilities.toml must satisfy non-vacuous visibility");
        assert!(!manifest.public_ui.is_empty());
        let html = fs::read_to_string(root.join("web/index.html")).unwrap();
        assert!(
            !html.contains("id=\"btnOpenFieldWorkshopSheet\" class=\"uls-chip\" data-open=\"false\"\n                aria-expanded=\"false\" aria-controls=\"bibleFieldWorkshopSheet\" hidden"),
            "Field workshop button must not carry static hidden attribute"
        );
    }

    #[test]
    fn test_hrv_eko_06_fail_collect_aggregates_multiple_violations() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let root = tmp.path();
        fs::create_dir_all(root.join("web")).unwrap();
        fs::write(root.join("web/index.html"), "<html><body data-inv=\"stale\"></body></html>").unwrap();
        let manifest = UiCapabilitiesManifest {
            public_ui: vec![
                PublicCapabilitySpec {
                    id: "cap_a".to_string(),
                    exposure_tier: "primary-stage".to_string(),
                    release_stage: None,
                    intent: Some("read".to_string()),
                    canonical_owner: None,
                    template_module: None,
                    selector: "#missingA".to_string(),
                    module: "missing_mod_a.js".to_string(),
                    handler: "fnA".to_string(),
                    test_file: "missing_a.test.mjs".to_string(),
                    test_name: "tA".to_string(),
                },
                PublicCapabilitySpec {
                    id: "cap_b".to_string(),
                    exposure_tier: "primary-stage".to_string(),
                    release_stage: None,
                    intent: Some("read".to_string()),
                    canonical_owner: None,
                    template_module: None,
                    selector: "#missingA".to_string(),
                    module: "missing_mod_b.js".to_string(),
                    handler: "fnB".to_string(),
                    test_file: "missing_b.test.mjs".to_string(),
                    test_name: "tB".to_string(),
                },
            ],
            editor_cli: Vec::new(),
        };
        let err = verify_ui_capabilities_manifest(root, &manifest)
            .expect_err("Fail-Collect must aggregate multiple errors");
        assert!(err.contains("data-inv="));
        assert!(err.contains("Selector collision '#missingA'"));
        assert!(err.contains("cap_a"));
        assert!(err.contains("cap_b"));
    }

    #[test]
    fn parse_ui_capabilities_toml_rejects_duplicate_keys() {
        let bad = r#"
[capability.dup_cap]
exposure_tier = "primary-stage"
surface = "public-ui"
exposure_tier = "drawer-secondary"
"#;
        let err = parse_ui_capabilities_toml(bad)
            .expect_err("Duplicate exposure_tier key inside section must fail");
        assert!(err.contains("Duplicate key 'exposure_tier'"));
    }
}
