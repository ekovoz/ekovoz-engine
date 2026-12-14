//! Contratos históricos de rondas previas extraídos de `ui_capabilities.rs` (`SLICE-EKO-HIG8-01` / `D14`).
//! Corte acíclico Parnas L0: cero `pub use *`, cero dependencias hacia el padre salvo `crate::web_builder`.

use std::fs;
use std::path::Path;

/// Candado determinista de Invariantes Ergos 360×740px, Contraste AAA, Estado Ortogonal Harel,
/// Clausura de Grafo Offline y SEO Canónico Único (`D1-E+`..`D8-E+` · `ARB-EKOVOZ-61`).
pub fn verify_ergos_360_and_canonical_seo_contract(workspace_root: &Path) -> Result<(), String> {
    let web_dir = workspace_root.join("web");
    let index_html = fs::read_to_string(web_dir.join("index.html"))
        .map_err(|e| format!("Failed reading web/index.html: {}", e))?;
    let mostrador_css = fs::read_to_string(web_dir.join("mostrador.css")).unwrap_or_default();
    let index_and_css = format!("{}\n{}", index_html, mostrador_css);
    let index_and_css_compact: String = index_and_css
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let sitemap_xml = fs::read_to_string(web_dir.join("sitemap.xml"))
        .map_err(|e| format!("Failed reading web/sitemap.xml: {}", e))?;
    let sw_js = fs::read_to_string(web_dir.join("sw.js"))
        .map_err(|e| format!("Failed reading web/sw.js: {}", e))?;
    let mostrador_js = fs::read_to_string(web_dir.join("mostrador.js"))
        .map_err(|e| format!("Failed reading web/mostrador.js: {}", e))?;
    let diachronic_js = fs::read_to_string(web_dir.join("mostrador/diachronic_register.js"))
        .map_err(|e| format!("Failed reading web/mostrador/diachronic_register.js: {}", e))?;
    let mut mejorar_js = fs::read_to_string(web_dir.join("mostrador/mejorar.js"))
        .map_err(|e| format!("Failed reading web/mostrador/mejorar.js: {}", e))?;
    for leaf_rel in [
        "mostrador/mejorar_lexicon_ui.js",
        "mostrador/mejorar_locks_pda.js",
        "mostrador/mejorar_renderers.js",
    ] {
        if let Ok(leaf) = fs::read_to_string(web_dir.join(leaf_rel)) {
            mejorar_js.push('\n');
            mejorar_js.push_str(&leaf);
        }
    }

    // D1-E+: Pelli-Bouma 360px budget (min-width:112px on #btnOpenCompass)
    if !index_and_css_compact.contains("min-width:112px") {
        return Err(
            "D1-E+ violation: #btnOpenCompass must enforce min-width:112px in web/index.html"
                .to_string(),
        );
    }

    // D2-E+ & D2-A+ (D72): Single global #langSelect in #sovereignTopChrome, zero duplicate #paperFormatDrawer
    for single_id in ["id=\"langSelect\""] {
        let occurrences = index_html.matches(single_id).count();
        if occurrences != 1 {
            return Err(format!(
                "D2-A+ violation: expected exactly 1 {}, found {} in web/index.html",
                single_id, occurrences
            ));
        }
    }
    let dup_id = "id=\"paperFormatDrawer\"";
    if index_html.contains(dup_id) {
        return Err(format!(
            "D2-E+ violation: duplicate selector {} found in web/index.html",
            dup_id
        ));
    }

    // D3-E+: Harel orthogonal product state functions exported in diachronic_register.js
    for sym in [
        "syncDiachronicRegisterOrthogonality",
        "resolveEffectiveCorpusTarget",
    ] {
        if !diachronic_js.contains(sym) {
            return Err(format!(
                "D3-E+ violation: {} missing in web/mostrador/diachronic_register.js",
                sym
            ));
        }
    }

    // D4-E+ & D7-E+: Cross-work coordinate projection and 1-tap applySuggestedImprovement
    if !mostrador_js.contains("projectCrossWorkCoordinate") {
        return Err(
            "D4-E+ violation: projectCrossWorkCoordinate missing in web/mostrador.js".to_string(),
        );
    }
    if !mejorar_js.contains("enqueueWorkshopSuggestion")
        || !mejorar_js.contains("submitWorkshopBatch")
    {
        return Err("D7-E+ / WSH1 violation: enqueueWorkshopSuggestion / submitWorkshopBatch missing in web/mostrador/mejorar.js".to_string());
    }

    // D5-E+: Single-tree canonical URLs (?lang=<code> or /pdf/<code>/) aligned to seo_origin SSOT
    let canonical_origin = crate::seo_origin::resolve_canonical_origin(workspace_root);
    let forbid_ekovoz_org = !crate::seo_origin::has_custom_cname(workspace_root);
    if index_html.contains("ekovoz.html") || (forbid_ekovoz_org && sitemap_xml.contains("ekovoz.org/")) {
        return Err("D5-E+ violation: dead ekovoz.html or ekovoz.org/<lang>/ URL found in web/index.html or web/sitemap.xml".to_string());
    }
    let es_param_url = format!("{}/?lang=es", canonical_origin);
    let es_landing_url = format!("{}/pdf/es/", canonical_origin);
    if (!index_html.contains("href=\"pdf/\"")
        && !index_html.contains("https://ekovoz.github.io/?lang=es"))
        || (!sitemap_xml.contains(&es_param_url) && !sitemap_xml.contains(&es_landing_url))
    {
        return Err("D5-E+ violation: canonical es entry missing in web/index.html or web/sitemap.xml".to_string());
    }

    // D6-E+: WCAG AAA >= 8.35:1 warm paper contrast tokens in web/index.html + web/mostrador.css
    if !index_and_css_compact.contains("--text-secondary:#4a4036")
        || !index_and_css_compact.contains("--accent:#69300c")
    {
        return Err("D6-E+ violation: WCAG AAA tokens (--text-secondary:#4a4036, --accent:#69300c) missing in web/index.html".to_string());
    }

    // D8-E+: Complete static ES module graph closure in web/sw.js SHELL_CORE_ASSETS
    for req_asset in [
        "/bible_constants.js",
        "/mostrador/estudio.js",
        "/mostrador/mejorar.js",
        "/mostrador/diachronic_register.js",
        "/mostrador/evangelios.js",
        "/mostrador/orthography_wfst.js",
        "/mostrador/stage_dom_bindings.js",
        "/i18n_ui.js",
        "/data/formulaic_index.json",
    ] {
        if !sw_js.contains(req_asset) {
            return Err(format!(
                "D8-E+ violation: web/sw.js SHELL_CORE_ASSETS is missing required module '{}'",
                req_asset
            ));
        }
    }
    let sw_core_js =
        fs::read_to_string(web_dir.join("mostrador/sw_routing_core.js")).unwrap_or_default();
    if sw_js.contains("export ") || !sw_core_js.contains("SHELL_CORE_ASSETS") {
        return Err("D8-E+ / D2-V2LD violation: web/sw.js must be classic (0 export) paired with sw_routing_core.js".to_string());
    }
    if let Some((_, c)) = sw_core_js.split_once("CACHE_NAME = \"")
        && let Some((cid, _)) = c.split_once('"')
        && !sw_js.contains(&format!("CACHE_NAME = \"{cid}\""))
    {
        return Err(format!(
            "D8-E+ violation: web/sw.js CACHE_NAME drifted from '{cid}'"
        ));
    }
    if let Some((_, b)) = sw_core_js.split_once("SHELL_CORE_ASSETS = [")
        && let Some((body, _)) = b.split_once("];")
        && let Some(miss) = body
            .split('"')
            .skip(1)
            .step_by(2)
            .filter(|s| s.starts_with('/'))
            .find(|s| !sw_js.contains(&format!("\"{s}\"")))
    {
        return Err(format!(
            "D8-E+ violation: web/sw.js SHELL_CORE_ASSETS missing '{miss}' from sw_routing_core.js"
        ));
    }

    // D52..D59 (ARB-EKOVOZ-64): Stage 3 Apple HIG + Stage 2 U7 Philology Rosetta Explorer
    if index_html.contains("onclick=") {
        return Err(
            "D55 / DEB-29-04 violation: inline onclick= attribute found in web/index.html"
                .to_string(),
        );
    }
    if !index_and_css_compact.contains("a[href],")
        || !index_and_css_compact.contains("min-height:48px;min-width:48px")
    {
        return Err(
            "D59 violation: Fitts Law >= 48x48px rule for a[href] missing in web/index.html"
                .to_string(),
        );
    }
    let bridge_js =
        fs::read_to_string(web_dir.join("mostrador/bridge_and_chapter.js")).unwrap_or_default();
    for req_sym in [
        "btnTrailFamilia",
        "parseInitialRouteAndLocale",
        "serializeMostradorRouteQuery",
        "syncLifeTrailsActiveState",
    ] {
        if !mostrador_js.contains(req_sym) && !bridge_js.contains(req_sym) {
            return Err(format!(
                "ARB-EKOVOZ-64 violation: required symbol '{}' missing in web/mostrador.js / bridge_and_chapter.js",
                req_sym
            ));
        }
    }
    let estudio_js = fs::read_to_string(web_dir.join("mostrador/estudio.js"))
        .map_err(|e| format!("Failed reading web/mostrador/estudio.js: {}", e))?;
    if !estudio_js.contains("renderPhilologyRosettaExplorerHtml")
        || !estudio_js.contains("searchPhilologyRosettaIndex")
    {
        return Err("D57 / U7 violation: renderPhilologyRosettaExplorerHtml / searchPhilologyRosettaIndex missing in web/mostrador/estudio.js".to_string());
    }
    let evangelios_js = fs::read_to_string(web_dir.join("mostrador/evangelios.js"))
        .map_err(|e| format!("Failed reading web/mostrador/evangelios.js: {}", e))?;
    if !evangelios_js.contains("parseCanonicalOtEchoRef") {
        return Err(
            "D56 violation: parseCanonicalOtEchoRef missing in web/mostrador/evangelios.js"
                .to_string(),
        );
    }

    Ok(())
}

/// Candado de Paridad Biyectiva Artefacto↔UI y Cero Tablas Juguete (`D8-R+`):
/// 1. Verifica que cada uno de los 5 artefactos JSON compilados por Rust y los 3 artefactos WASM
///    exista en disco, esté registrado con SHA-256 en `web/downloads_manifest.json` y tenga cargador
///    activo en `web/mostrador/data_layer.js`.
/// 2. Verifica que `0` ocurrencias de `Object.freeze(` permanezcan en `estudio.js`, `evangelios.js`,
///    `diachronic_register.js`, `dosis.js` y `mejorar.js`.
pub fn verify_bijective_artifact_and_zero_toy_tables_contract(
    workspace_root: &Path,
) -> Result<(), String> {
    let web_dir = workspace_root.join("web");
    let mut data_layer_src = fs::read_to_string(web_dir.join("mostrador/data_layer.js"))
        .map_err(|e| format!("Failed reading web/mostrador/data_layer.js: {}", e))?;
    if let Ok(wasm_leaf) = fs::read_to_string(web_dir.join("mostrador/data_layer_wasm_codecs.js")) {
        data_layer_src.push('\n');
        data_layer_src.push_str(&wasm_leaf);
    }
    let downloads_manifest = fs::read_to_string(web_dir.join("downloads_manifest.json"))
        .map_err(|e| format!("Failed reading web/downloads_manifest.json: {}", e))?;

    let required_artifacts_and_loaders = [
        (
            "shards/philology_rosetta_index.json",
            "loadPhilologyRosettaIndex",
        ),
        ("data/pericopes_and_glosses.json", "loadPericopesAndGlosses"),
        (
            "data/diachronic_register_es.json",
            "loadDiachronicRegisterAudit",
        ),
        ("data/editorial_profiles.json", "loadEditorialProfiles"),
        ("data/field_workshop_stp.json", "loadFieldWorkshopData"),
        ("wasm/ekovoz_player_wasm.wasm", "loadWasmModule"),
        ("wasm/wasm_manifest.json", "loadWasmModule"),
    ];

    for (rel_path, loader_fn) in &required_artifacts_and_loaders {
        let disk_path = web_dir.join(rel_path);
        if !disk_path.exists() {
            return Err(format!(
                "D8-R+ Bijective Artifact Violation: required compiled artifact web/{} is missing on disk",
                rel_path
            ));
        }
        if !downloads_manifest.contains(rel_path) {
            return Err(format!(
                "D8-R+ Bijective Artifact Violation: web/{} is not SHA-256 pinned in web/downloads_manifest.json",
                rel_path
            ));
        }
        if !data_layer_src.contains(loader_fn) {
            return Err(format!(
                "D8-R+ Bijective Artifact Violation: loader {} missing in web/mostrador/data_layer.js for web/{}",
                loader_fn, rel_path
            ));
        }
    }

    for js_rel in &[
        "mostrador.js",
        "mostrador/estudio.js",
        "mostrador/evangelios.js",
        "mostrador/diachronic_register.js",
        "mostrador/dosis.js",
        "mostrador/mejorar.js",
    ] {
        let src = fs::read_to_string(web_dir.join(js_rel))
            .map_err(|e| format!("Failed reading web/{}: {}", js_rel, e))?;
        if src.contains("Object.freeze(") {
            return Err(format!(
                "D8-R+ Zero Toy Tables Violation: web/{} still contains hardcoded Object.freeze( table",
                js_rel
            ));
        }
    }

    // ARB-EKOVOZ-62 (D1-C+..D8-C+): Verify real linear-memory WASM binaries (>= 150 bytes + i32.load8_u opcode 0x2d)
    for wasm_rel in ["wasm/ekovoz_player_wasm.wasm"] {
        let wasm_bytes = fs::read(web_dir.join(wasm_rel))
            .map_err(|e| format!("Failed reading web/{}: {}", wasm_rel, e))?;
        if wasm_bytes.len() < 150 || !wasm_bytes.contains(&0x2du8) {
            return Err(format!(
                "D1-C+ Violation (ARB-EKOVOZ-62): web/{} ({} bytes) is a constant-returning facade without linear-memory i32.load8_u",
                wasm_rel,
                wasm_bytes.len()
            ));
        }
    }

    let editorial_json = fs::read_to_string(web_dir.join("data/editorial_profiles.json"))
        .map_err(|e| format!("Failed reading web/data/editorial_profiles.json: {}", e))?;
    if editorial_json.contains("AT Bloque ") || editorial_json.contains("NT Bloque ") {
        return Err("D5-C+ Violation (ARB-EKOVOZ-62): web/data/editorial_profiles.json still contains synthetic 'AT Bloque ' / 'NT Bloque ' placeholders".to_string());
    }

    let web_builder_src =
        fs::read_to_string(workspace_root.join("crates/xtask/src/web_builder.rs"))
            .map_err(|e| format!("Failed reading crates/xtask/src/web_builder.rs: {}", e))?;
    if web_builder_src.contains("build_all_language_pages") {
        return Err("D8-C+ Violation (ARB-EKOVOZ-62): dead build_all_language_pages still present in crates/xtask/src/web_builder.rs".to_string());
    }

    verify_reactive_router_and_dom_bindings_contract(workspace_root)?;

    Ok(())
}

/// D62..D70 (`ARB-EKOVOZ-65`): Static & Bijective Contract Guard for the Reactive Router,
/// Quotient Lens (`resolvePlateForBibleCoordinate`), Focus Preservation (`#rosettaExplorerResultsRows`,
/// `#stpLexiconResultsRows`), Preview Carousel Trigger (`#btnOpenPreviewCarousel`), and Zero Root-Relative 404s.
pub fn verify_reactive_router_and_dom_bindings_contract(
    workspace_root: &Path,
) -> Result<(), String> {
    let web_dir = workspace_root.join("web");
    let index_html = fs::read_to_string(web_dir.join("index.html"))
        .map_err(|e| format!("Failed reading web/index.html: {}", e))?;
    let mostrador_src = fs::read_to_string(web_dir.join("mostrador.js"))
        .map_err(|e| format!("Failed reading web/mostrador.js: {}", e))?;
    let i18n_ui_src = fs::read_to_string(web_dir.join("i18n_ui.js"))
        .map_err(|e| format!("Failed reading web/i18n_ui.js: {}", e))?;
    let mut estudio_src = fs::read_to_string(web_dir.join("mostrador/estudio.js"))
        .map_err(|e| format!("Failed reading web/mostrador/estudio.js: {}", e))?;
    for leaf_rel in [
        "mostrador/estudio_rosetta.js",
        "mostrador/estudio_rosetta_and_realia.js",
    ] {
        if let Ok(rosetta_leaf) = fs::read_to_string(web_dir.join(leaf_rel)) {
            estudio_src.push('\n');
            estudio_src.push_str(&rosetta_leaf);
        }
    }
    let mut mejorar_src = fs::read_to_string(web_dir.join("mostrador/mejorar.js"))
        .map_err(|e| format!("Failed reading web/mostrador/mejorar.js: {}", e))?;
    for leaf_rel in [
        "mostrador/mejorar_lexicon_ui.js",
        "mostrador/mejorar_locks_pda.js",
        "mostrador/mejorar_renderers.js",
    ] {
        if let Ok(leaf) = fs::read_to_string(web_dir.join(leaf_rel)) {
            mejorar_src.push('\n');
            mejorar_src.push_str(&leaf);
        }
    }

    // 1. D62 (1C+) & D63 (2B+) + R6A (D2-R6A/D8-R6A): Reactive router & L0 declarative dom_patch
    for required_sym in [
        "MOSTRADOR_DOM_BINDINGS",
        "syncUrlFromState",
        "renderStateToDom",
        "commitState",
        "patchStoreState",
        "syncI18nUiFromState",
    ] {
        if !mostrador_src.contains(required_sym) {
            return Err(format!(
                "D62/D63 Violation (ARB-EKOVOZ-65): web/mostrador.js is missing reactive router symbol `{}`",
                required_sym
            ));
        }
    }
    let dom_patch_src =
        fs::read_to_string(web_dir.join("mostrador/dom_patch.js")).map_err(|e| {
            format!(
                "R6A Violation: failed reading web/mostrador/dom_patch.js: {}",
                e
            )
        })?;
    for sym in [
        "export function reconcileKeyedList",
        "export function bindSurfaceActions",
    ] {
        if !dom_patch_src.contains(sym) {
            return Err(format!(
                "R6A Violation: web/mostrador/dom_patch.js missing `{}`",
                sym
            ));
        }
    }
    if let Ok(rd) = fs::read_dir(web_dir.join("mostrador")) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) == Some("js")
                && let Ok(src) = fs::read_to_string(&p)
                && src.contains("applyHarelSubtabSelection")
            {
                return Err(format!(
                    "R6A Violation: legacy applyHarelSubtabSelection remains in {}",
                    p.display()
                ));
            }
        }
    }
    if !i18n_ui_src.contains("export function syncI18nUiFromState") {
        return Err(
            "D63 Violation (ARB-EKOVOZ-65): web/i18n_ui.js must export syncI18nUiFromState"
                .to_string(),
        );
    }

    // 2. D67 (6B+): Surgical result rows containers preserve input focus and caret
    if !estudio_src.contains("rosettaExplorerResultsRows")
        || !estudio_src.contains("renderPhilologyRosettaResultsRowsHtml")
    {
        return Err("D67 Violation (ARB-EKOVOZ-65): web/mostrador/estudio.js must export renderPhilologyRosettaResultsRowsHtml and #rosettaExplorerResultsRows".to_string());
    }
    if !mejorar_src.contains("renderImproveDrawerHtml")
        || !mejorar_src.contains("renderWorkshopSubmitTrayHtml")
    {
        return Err("D67 Violation (ARB-EKOVOZ-65): web/mostrador/mejorar.js must export renderImproveDrawerHtml and renderWorkshopSubmitTrayHtml".to_string());
    }

    // 3. D68 (7B+) & D69 (8B+): #btnOpenPreviewCarousel mounted in index.html & zero root-relative 404s
    if !index_html.contains("id=\"btnOpenPreviewCarousel\"") {
        return Err(
            "D68 Violation (ARB-EKOVOZ-65): web/index.html must mount #btnOpenPreviewCarousel"
                .to_string(),
        );
    }
    for forbidden_root_href in [
        "href=\"/dist/",
        "href=\"/llms.txt\"",
        "href=\"/sitemap.xml\"",
    ] {
        if index_html.contains(forbidden_root_href) {
            return Err(format!(
                "D69 Violation (ARB-EKOVOZ-65): web/index.html still contains root-relative 404 pattern `{}`",
                forbidden_root_href
            ));
        }
    }
    if mostrador_src.contains("href=\"/${escapeHtml(quineRelUrl)}\"")
        || mostrador_src.contains("href=\"/${escapeHtml(quineUrl)}\"")
    {
        return Err("D69 Violation (ARB-EKOVOZ-65): web/mostrador.js still contains root-relative `/obras/biblia/packs/` Quine link".to_string());
    }

    // 4. D71..D80 (D1-A+..D10-A+ · ARB-EKOVOZ-61 · GOLD-631): Triple Provenance Closure & Zero Debris
    let mut data_layer_src = fs::read_to_string(web_dir.join("mostrador/data_layer.js"))
        .map_err(|e| format!("Failed reading web/mostrador/data_layer.js: {}", e))?;
    if let Ok(wasm_leaf) = fs::read_to_string(web_dir.join("mostrador/data_layer_wasm_codecs.js")) {
        data_layer_src.push('\n');
        data_layer_src.push_str(&wasm_leaf);
    }
    let evangelios_src = fs::read_to_string(web_dir.join("mostrador/evangelios.js"))
        .map_err(|e| format!("Failed reading web/mostrador/evangelios.js: {}", e))?;
    let dosis_src = fs::read_to_string(web_dir.join("mostrador/dosis.js"))
        .map_err(|e| format!("Failed reading web/mostrador/dosis.js: {}", e))?;
    let diachronic_src = fs::read_to_string(web_dir.join("mostrador/diachronic_register.js"))
        .map_err(|e| format!("Failed reading web/mostrador/diachronic_register.js: {}", e))?;
    let drawer_hydrators_src = fs::read_to_string(web_dir.join("mostrador/drawer_hydrators.js"))
        .map_err(|e| format!("Failed reading web/mostrador/drawer_hydrators.js: {}", e))?;
    let drawer_study_src =
        fs::read_to_string(web_dir.join("mostrador/drawer_study.js")).unwrap_or_default();
    let drawer_print_src =
        fs::read_to_string(web_dir.join("mostrador/drawer_print.js")).unwrap_or_default();
    let drawer_workshop_src =
        fs::read_to_string(web_dir.join("mostrador/drawer_workshop.js")).unwrap_or_default();
    let drawer_share_src =
        fs::read_to_string(web_dir.join("mostrador/drawer_share.js")).unwrap_or_default();
    let bridge_src =
        fs::read_to_string(web_dir.join("mostrador/bridge_and_chapter.js")).unwrap_or_default();
    let stage_bindings_src =
        fs::read_to_string(web_dir.join("mostrador/stage_dom_bindings.js")).unwrap_or_default();

    let mut combined_controllers = format!(
        "{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}",
        mostrador_src,
        i18n_ui_src,
        estudio_src,
        mejorar_src,
        evangelios_src,
        dosis_src,
        diachronic_src,
        drawer_hydrators_src,
        drawer_study_src,
        drawer_print_src,
        drawer_workshop_src,
        drawer_share_src,
        bridge_src,
        stage_bindings_src
    );
    if let Ok(datos_src) = fs::read_to_string(web_dir.join("datos/datos.js")) {
        combined_controllers.push('\n');
        combined_controllers.push_str(&datos_src);
    }
    if let Ok(rd) = fs::read_dir(web_dir.join("mostrador")) {
        for entry in rd.flatten() {
            let p = entry.path();
            if let Some(fname) = p.file_name().and_then(|s| s.to_str())
                && fname.ends_with(".js")
                && !fname.ends_with(".test.mjs")
                && let Ok(leaf_src) = fs::read_to_string(&p)
            {
                combined_controllers.push('\n');
                combined_controllers.push_str(&leaf_src);
            }
        }
    }

    for sym in [
        "ARTIFACT_PROJECTION_SCHEMA",
        "MOSTRADOR_DOM_SCOPE_CONTRACTS",
        "verifyArtifactProjectionClosure",
        "verifyVplDomScopeContainment",
        "resolveLocalizedBookMeta",
    ] {
        if !data_layer_src.contains(sym) {
            return Err(format!(
                "D71 / D1-B++ Violation: web/mostrador/data_layer.js is missing `{}`",
                sym
            ));
        }
    }

    if data_layer_src.contains("allowDynamicInCorpus: true")
        || data_layer_src.contains("allowDynamicInCorpus:true")
    {
        return Err("DEBRIS-B1 / D1-B++ Violation: web/mostrador/data_layer.js still contains allowDynamicInCorpus: true bypass".to_string());
    }
    if mostrador_src.contains("improvePatchPreviewCode") {
        return Err("DEBRIS-B3 / D1-B++ Violation: web/mostrador.js still references orphan selector improvePatchPreviewCode".to_string());
    }

    for req_dom_id in [
        "id=\"toggleA4\"",
        "id=\"toggleCarta\"",
        "id=\"nameCarta\"",
        "id=\"subCarta\"",
        "id=\"nameA4\"",
        "id=\"subA4\"",
        "id=\"bibleChapterPericopesRibbon\"",
        "id=\"rosettaSearchInput\"",
        "id=\"rosettaExplorerResultsRows\"",
        "id=\"tallerArtifactsCatalog\"",
        "id=\"tallerArtifactsDynamicList\"",
        "id=\"linkMoreDataPortal\"",
        "id=\"diachronicSubstitutionsDetails\"",
    ] {
        if !index_html.contains(req_dom_id) {
            return Err(format!(
                "D72/D75/D78/D79/D1-B++ Violation: web/index.html is missing required element `{}`",
                req_dom_id
            ));
        }
    }

    if mostrador_src.contains("verseText.slice(0, 140)") {
        return Err("DEBRIS-EKV-01 / D78 Violation: web/mostrador.js still truncates stationery card via `verseText.slice(0, 140)`".to_string());
    }

    for req_schema_key in [
        "cultural_glosses",
        "felices_28_plates",
        "masoretic_and_gospel_pericopes",
        "chapter_pericopes",
        "life_trails",
        "tier3a_continuums",
        "floor_1_sentence_spec",
        "reference_tier1",
        "total_sentences",
        "stp_vso_classifier_phrase",
        "typology_rule",
        "key_terms_glossary",
        "top_uncertainty_queue",
        "external_audit_8_locks",
        "nsm_subtitle",
        "name_source",
        "print_profiles_14",
        "branch_profiles_12",
        "canonical_80_blocks_catalog",
        "canonical_9_plus_2_editions",
        "versification_eng_org",
        "ketiv_qere_residuals",
        "canonical_metrology_units",
        "empirical_hg_pairs_total",
        "strong_lexicon_seed_total",
        "book_vectors_66",
        "corpus_summary",
        "tier1_archaic_lexicon",
        "tier2_morphological_rules",
        "tier3_postverbal_enclitics",
        "total_verses_audited",
        "modules",
        "residual_class_counts",
        "alignment_residuals_5_classes",
        "blind_calibration_report",
        "crdt_wal_semilattice",
        "patch_journal_lock_p2",
        "root_notes_stp",
        "stp_ledger_summary",
        "master_census_summary",
    ] {
        if !combined_controllers.contains(req_schema_key) {
            return Err(format!(
                "D71 / D1-B++..D4-B++ / D1-R32..D6-R32 Triple Provenance Closure Violation: compiled JSON schema key `{}` is not projected by any active UI controller",
                req_schema_key
            ));
        }
    }

    for r32_dom_id in [
        "id=\"diachronicRegisterAuditPanel\"",
        "id=\"editorialGraphicsPhotocopyHost\"",
        "id=\"workshopHarelSubtabsBar\"",
        // Wave C SLICE-HIG4-C02 promoted Offline Library to its own dedicated sheet (#bibleOfflineLibrarySheet).
        "id=\"bibleOfflineLibrarySheet\"",
    ] {
        if !index_html.contains(r32_dom_id) {
            return Err(format!(
                "D5-R32..D10-R32 Violation (ARB-EKOVOZ-69): web/index.html is missing required Round 32 container `{}`",
                r32_dom_id
            ));
        }
    }
    if !mostrador_src.contains("./mostrador/offline_mesh.js") {
        return Err("D1-R32 Violation (ARB-EKOVOZ-69): web/mostrador.js must directly import ./mostrador/offline_mesh.js".to_string());
    }

    Ok(())
}

/// Ronda 34 (`ARB-EKOVOZ-71` • `GOLD-652`):
/// Verifica determinísticamente `D1-B+`..`D7-B+` y la erradicación de `DEBRIS-R34-01..08`:
/// 1. `D1-B+`: `summary` con fondo explícito `background-color:var(--card-bg, #ffffff)` y `#languagePickerDialog` (antes `#bibleLanguageAndRegisterDrawer`, migrado en `D05-HIG18` / `WAVE-HIG19A`).
/// 2. `D2-B+`: `#evangeliosLangSelect` oculto (`display:none`) y `#evangeliosQuarterTabs` en rejilla compacta 4-col (`repeat(4, minmax(0, 1fr))`).
/// 3. `D3-B+`: Los 8 botones de `#bibleShareAndAuditSheet` particionados bajo `data-dosis-subtab-panel="mesh|pdf|graphics"` con `hidden` en los paneles no activos.
/// 4. `D4-B+`: `#btnSimulatePhotocopy3Gen` acoplado en vivo a `simulateKanungoSauvolaGeneration` + `formatPhotocopySimBadgeText` sin hardcode `4.85:1 PASS`.
/// 5. `D5-B+`: Objetivos táctiles normalizados a `min-height:48px; min-width:48px`.
/// 6. `D6-B+`: Eliminación física de `web/shards/nsm_realia_lexicon.json` y `0` referencias a `nsm_realia_lexicon` en `web/mostrador/data_layer.js`.
pub fn verify_r34_foveal_fold_and_dosis_harel_button_partition(
    workspace_root: &Path,
) -> Result<(), String> {
    let index_html_raw = fs::read_to_string(workspace_root.join("web/index.html"))
        .map_err(|e| format!("R34: failed reading web/index.html: {}", e))?;
    let mostrador_css_r34 =
        fs::read_to_string(workspace_root.join("web/mostrador.css")).unwrap_or_default();
    let index_html = format!("{}\n{}", index_html_raw, mostrador_css_r34);
    let index_html_compact: String = index_html.chars().filter(|c| !c.is_whitespace()).collect();
    let has_html_or_css = |n: &str| {
        index_html.contains(n)
            || index_html_compact
                .contains(&n.chars().filter(|c| !c.is_whitespace()).collect::<String>())
    };
    for req_html in [
        "background-color:var(--card-bg);",
        "id=\"languagePickerDialog\"",
        "grid-template-columns:repeat(3,minmax(0,1fr))",
        "id=\"bibleOfflineLibrarySheet\"",
        "id=\"bibleShareAndAuditSheet\"",
        "id=\"shareAuthenticityUnifiedCard\"",
        "#bibleVerseViewport[data-inspector-open=\"true\"]{min-height:200px;overflow-y:auto;}",
        "data-work-i18n=\"evangelios\"",
    ] {
        if !has_html_or_css(req_html) {
            return Err(format!(
                "R34/R36 (D1-B+..D12-R36): web/index.html missing required contract '{}'",
                req_html
            ));
        }
    }
    if index_html.contains("/obras/biblia/ediciones/") {
        return Err("R36 (D9-R36 / DEBRIS-R36-04): web/index.html must not contain root-relative '/obras/biblia/ediciones/' links".to_string());
    }

    let hydrators_facade =
        fs::read_to_string(workspace_root.join("web/mostrador/drawer_hydrators.js"))
            .map_err(|e| format!("R34: failed reading drawer_hydrators.js: {}", e))?;
    let hydrators_js = format!(
        "{}\n{}\n{}\n{}\n{}",
        hydrators_facade,
        fs::read_to_string(workspace_root.join("web/mostrador/drawer_study.js"))
            .unwrap_or_default(),
        fs::read_to_string(workspace_root.join("web/mostrador/drawer_print.js"))
            .unwrap_or_default(),
        fs::read_to_string(workspace_root.join("web/mostrador/drawer_workshop.js"))
            .unwrap_or_default(),
        fs::read_to_string(workspace_root.join("web/mostrador/drawer_share.js"))
            .unwrap_or_default(),
    );
    let datos_js =
        fs::read_to_string(workspace_root.join("web/datos/datos.js")).unwrap_or_default();
    if !hydrators_js.contains("export function formatPhotocopySimBadgeText")
        || !datos_js.contains("function renderCensusCard")
        || !hydrators_js.contains("export function renderEditorialGraphicsAndPrintSpecsCard")
    {
        return Err(
            "R34/R36/WSH1: drawer_hydrators.js or web/datos/datos.js missing formatPhotocopySimBadgeText, renderCensusCard, or renderEditorialGraphicsAndPrintSpecsCard"
                .to_string(),
        );
    }

    let mostrador_js = fs::read_to_string(workspace_root.join("web/mostrador.js"))
        .map_err(|e| format!("R34: failed reading web/mostrador.js: {}", e))?;
    let forbidden_hardcoded_badge = concat!("Gen 3 (300 DPI): ", "4.85:1 PASS");
    if mostrador_js.contains(forbidden_hardcoded_badge)
        || !mostrador_js.contains("formatPhotocopySimBadgeText")
    {
        return Err(
            "R34 (D4-B+ / DEBRIS-R34-06): web/mostrador.js still has hardcoded '4.85:1 PASS' or lacks formatPhotocopySimBadgeText coupling"
                .to_string(),
        );
    }
    if mostrador_js.contains("btn-evangelios-open-print")
        || mostrador_js.contains("btn-evangelios-open-share")
        || mostrador_js.contains("btn-evangelios-open-study")
    {
        return Err(
            "R36 (D11-R36 / DEBRIS-R36-02): web/mostrador.js still contains dead .btn-evangelios-open-* listeners"
                .to_string(),
        );
    }

    if workspace_root
        .join("web/shards/nsm_realia_lexicon.json")
        .exists()
    {
        return Err(
            "R34 (D6-B+ / DEBRIS-R34-01): obsolete web/shards/nsm_realia_lexicon.json still exists on disk"
                .to_string(),
        );
    }
    let data_layer_js = fs::read_to_string(workspace_root.join("web/mostrador/data_layer.js"))
        .map_err(|e| format!("R34: failed reading data_layer.js: {}", e))?;
    let forbidden_lex_token = concat!("nsm_realia_", "lexicon");
    if data_layer_js.contains(forbidden_lex_token) {
        return Err(
            "R34 (D6-B+ / DEBRIS-R34-02): web/mostrador/data_layer.js still references nsm_realia_lexicon"
                .to_string(),
        );
    }

    // R37 (ARB-EKOVOZ-74 / GOLD-662): D1-R37..D8-R37 & DEB-R37-01..12
    for r37_html in [
        ".bible-word-token{",
        "<div id=\"leipzig14ColStratumAction\"></div>",
        "id=\"impositionBookletPreviewHost\"",
        "data-print-tool=\"imposition\"",
        "data-print-tool=\"layout\"",
    ] {
        if !has_html_or_css(r37_html) {
            return Err(format!(
                "R37 (D1-R37..D6-R37): web/index.html missing required contract '{}'",
                r37_html
            ));
        }
    }
    if !workspace_root
        .join("web/obras/biblia/campo/refugio_4_hojas.pdf")
        .exists()
        || !workspace_root
            .join("web/obras/biblia/campo/checklist_80_bloques.pdf")
            .exists()
    {
        return Err(
            "R37 (D5-R37 / DEB-R37-07): field PDFs missing in web/obras/biblia/campo/".to_string(),
        );
    }
    if !workspace_root
        .join("web/mostrador/sister_works_controller.js")
        .exists()
        || !mostrador_js.contains("./mostrador/sister_works_controller.js")
    {
        return Err(
            "R37 (D8-R37 / DEB-R37-09): web/mostrador/sister_works_controller.js must exist and be imported by web/mostrador.js"
                .to_string(),
        );
    }

    // R38 (ARB-EKOVOZ-75 / GOLD-663): D1-R38..D11-R38 & DEB-R38-01..11
    if index_html.contains("max-height:124px !important")
        || index_html.contains("dist/en/v1/mostrador/felices-en-v1-a4.pdf")
    {
        return Err(
            "R38 (D1-R38 / D7-R38 / DEB-R38-01 / DEB-R38-10): web/index.html must not contain canvas self-mutilation max-height:124px or broken felices-en-v1 PDF links"
                .to_string(),
        );
    }
    for req_hydrator_fn in [
        "export function syncActiveStrongInStudyDrawer",
        "export async function hydrateStudyDrawerPanel",
        "export async function hydrateImproveDrawerPanel",
        "export function renderPrintDrawerPanelsSyncInDrawer",
        "export async function hydratePrintDrawerPanelsInDrawer",
        "export function hydrateShareAndAuditDrawerPanel",
        "export function applyStaticChromeTranslations",
    ] {
        if !hydrators_js.contains(req_hydrator_fn) {
            return Err(format!(
                "R38 (D10-R38 / DEB-R38-11): web/mostrador/drawer_hydrators.js missing '{}'",
                req_hydrator_fn
            ));
        }
    }

    // R39 (ARB-EKOVOZ-76 / GOLD-664): D1-R39..D9-R39 & DEB-R39-01..10
    if !has_html_or_css("--bg-secondary:#1c1917") {
        return Err(
            "R39 (D2-R39 / DEB-R39-02): web/index.html dark mode media query must define --bg-secondary:#1c1917"
                .to_string(),
        );
    }
    if index_html.contains("id=\"btnPrintAroundVerse\"") {
        return Err(
            "R39 (D5-R39 / DEB-R39-04): duplicate #btnPrintAroundVerse must be removed from web/index.html"
                .to_string(),
        );
    }
    if hydrators_js.contains("🔦 Abrir Estudio Óptico") {
        return Err(
            "R39 (D7-R39 / DEB-R39-08): dead self-link '🔦 Abrir Estudio Óptico' must be removed from web/mostrador/drawer_hydrators.js"
                .to_string(),
        );
    }

    // R40/R45 (ARB-EKOVOZ-77 / D9-R45): D1-R40..D9-R40 & DEB-R40-01..10
    for r40_html in [
        "--focal-frame-bg:#141210",
        "id=\"wfstAndScriptioContinuaHost\"",
        "id=\"printDosisHarelSubtabsBar\"",
        "data-print-subtab-panel=\"doses\"",
        "data-print-subtab-panel=\"imposition\"",
        "data-absorbed-from=\"stationery\"",
        "data-corpus-lang=\"pt\"",
        "data-corpus-lang=\"ar\"",
        "data-corpus-lang=\"hi\"",
        "data-corpus-lang=\"bn\"",
        "data-corpus-lang=\"ur\"",
        "data-corpus-lang=\"id\"",
        "data-corpus-lang=\"fa\"",
        "data-corpus-lang=\"ru\"",
        "data-corpus-lang=\"zh-Hans\"",
        "data-corpus-lang=\"stp\"",
    ] {
        if !has_html_or_css(r40_html) {
            return Err(format!(
                "R40 (D1-R40..D8-R40 / ARB-EKOVOZ-77): web/index.html missing required contract '{}'",
                r40_html
            ));
        }
    }
    if index_html.contains("typeof k !== 'undefined'") {
        return Err(
            "R40 (DEB-R40-05): inline <script> containing 'undefined' token must be moved out of web/index.html into bootBrowserMostrador"
                .to_string(),
        );
    }
    for r40_hydrator_sym in [
        "HAREL_PRINT_SUBTABS",
        "resolveRegionalPrintDefaults",
        "simulateFifthGenPhotocopySauvolaBilateral",
        "savePackToIndexedDb",
        "loadPackFromIndexedDb",
        "listPacksFromIndexedDb",
        "exportBundleAsFile",
        "importBundleFromFile",
    ] {
        if !hydrators_js.contains(r40_hydrator_sym) {
            return Err(format!(
                "R40 (D3-R40..D5-R40 / ARB-EKOVOZ-77): web/mostrador/drawer_hydrators.js missing '{}'",
                r40_hydrator_sym
            ));
        }
    }
    // D9-R44 (SLICE-171) + SLICE-V2D-11 (mostrador_viewport_dose1.js seam) + D3-RC (offline_mesh / quine_and_sneakernet seam):
    let viewport_seam_js =
        fs::read_to_string(workspace_root.join("web/mostrador/mostrador_viewport_dose1.js"))
            .unwrap_or_default();
    let offline_mesh_js =
        fs::read_to_string(workspace_root.join("web/mostrador/offline_mesh.js"))
            .unwrap_or_default();
    let quine_js =
        fs::read_to_string(workspace_root.join("web/mostrador/quine_and_sneakernet.js"))
            .unwrap_or_default();
    let drawer_share_js =
        fs::read_to_string(workspace_root.join("web/mostrador/drawer_share.js"))
            .unwrap_or_default();
    let quine_wired = mostrador_js.contains("buildQuineHtml")
        || (hydrators_js.contains("buildQuineHtml(")
            && mostrador_js.contains("bindShareDrawerActionEvents("))
        || (quine_js.contains("export function buildQuineHtml")
            && offline_mesh_js.contains("buildQuineHtml")
            && (mostrador_js.contains("offline_mesh") || drawer_share_js.contains("offline_mesh"))
            && mostrador_js.contains("bindShareDrawerActionEvents("));
    let inline_subst_suppressed = mostrador_js.contains("includeInlineSubstitutionsDetails: false")
        || (mostrador_js.contains("renderMostradorViewportFromState(")
            && viewport_seam_js.contains("includeInlineSubstitutionsDetails: false"));
    if !quine_wired || !inline_subst_suppressed {
        return Err(
            "R40 (D3-R40 / D4-R40 / DEB-R40-02 / D9-R44): buildQuineHtml must be wired (web/mostrador.js or drawer_share.js/offline_mesh.js seam) and web/mostrador.js (or mostrador_viewport_dose1.js seam) must pass includeInlineSubstitutionsDetails: false on stage"
                .to_string(),
        );
    }

    // R44/R45 (D9-R44 / D1-R44 / D10-R45 / ARB-EKOVOZ-81..82): partición LCOM4 del controlador y proyección reactiva del cromo.
    let mostrador_loc = mostrador_js.lines().count();
    if mostrador_loc >= 1_450 {
        return Err(format!(
            "R45 (D10-R45 / DEB-R45-12): web/mostrador.js must stay below 1,450 LOC after oral_portico_wasm.js & stage_dom_bindings.js extraction (found {})",
            mostrador_loc
        ));
    }
    for seam_call in [
        "bindShareDrawerActionEvents(",
        "bindSisterWorksStageEvents(",
        "bindFelicesStageEvents(",
        "syncStickyDrawerContextHeader(",
        "bindStageDomEvents(",
        "syncActiveChromeProjection(",
    ] {
        if !mostrador_js.contains(seam_call) && !viewport_seam_js.contains(seam_call) {
            return Err(format!(
                "R44/R45 (D10-R45 / D1-R45): web/mostrador.js (or mostrador_viewport_dose1.js seam) must delegate to `{}`",
                seam_call
            ));
        }
    }
    for required_seam_mod in [
        "web/mostrador/projection_contract.js",
        "web/mostrador/canonical_versification.js",
        "web/mostrador/stage_dom_bindings.js",
        "web/mostrador/mostrador_viewport_dose1.js",
    ] {
        if !workspace_root.join(required_seam_mod).exists() {
            return Err(format!(
                "R44/R45 (D10-R45): required seam module `{}` missing on disk",
                required_seam_mod
            ));
        }
    }

    // 7. R41 (D1-R41..D10-R41 / ARB-EKOVOZ-78 / GOLD-665): Study Harel 3-subtab bar, Felices language selector, and 4 clean-seam drawer modules
    for r41_dom_token in [
        "id=\"studyHarelSubtabsBar\"",
        "data-study-subtab-panel=\"words\"",
        "data-study-subtab-panel=\"rosetta\"",
        "data-study-subtab-panel=\"calibrate\"",
        "id=\"corpusWorkLanguagesBar\"",
    ] {
        if !index_html.contains(r41_dom_token) {
            return Err(format!(
                "R41 (D1-R41..D9-R41 / ARB-EKOVOZ-78): web/index.html missing '{}'",
                r41_dom_token
            ));
        }
    }
    for r41_module in [
        "drawer_study.js",
        "drawer_print.js",
        "drawer_workshop.js",
        "drawer_share.js",
    ] {
        let mod_path = workspace_root.join("web/mostrador").join(r41_module);
        if !mod_path.exists() {
            return Err(format!(
                "R41 (D1-R41 / GOLD-665): Clean-seam drawer module missing at {}",
                mod_path.display()
            ));
        }
    }

    // 8. R43 (D1-R43..D4-R43 / ARB-EKOVOZ-80 / DEB-R43-01..05):
    for r43_dom_contract in [
        "id=\"studyStrataPanelsHost\" data-study-subtab-panel=\"rosetta\" hidden",
        "id=\"nsm65StratumCard\"",
        "id=\"philologyRosettaStaticHost\" data-study-subtab-panel=\"calibrate\" hidden",
        "<details id=\"diachronicSubstitutionsDetails\" data-study-subtab-panel=\"calibrate\" hidden",
        "<option value=\"zh-Hans\">",
        "<option value=\"bn-BD\">",
        "<option value=\"bn-IN\">",
        "<option value=\"ur\">",
        "<option value=\"fa\">",
    ] {
        if !index_html.contains(r43_dom_contract) {
            return Err(format!(
                "R43 (D2-R43..D3-R43 / ARB-EKOVOZ-80): web/index.html missing '{}'",
                r43_dom_contract
            ));
        }
    }
    let deploy_ps1 = fs::read_to_string(workspace_root.join("deploy_web.ps1"))
        .map_err(|e| format!("R43: failed reading deploy_web.ps1: {}", e))?;
    if !deploy_ps1.contains("-notmatch \"\\\\dist\\\\\"") {
        return Err(
            "R43 (D1-R43 / DEB-R43-05): deploy_web.ps1 must exclude \\\\dist\\\\ from $ControlPlaneBytes"
                .to_string(),
        );
    }

    Ok(())
}

/// D6-B+ (`ARB-EKOVOZ-70`): Verifica estructuralmente el subtipado de registros ($\Gamma_{\text{Rust}} \le \Gamma_{\text{JS}}$)
/// entre los artefactos JSON emitidos por `crates/xtask/src/web_data.rs` y los hidratadores JS (`drawer_hydrators.js`, `mejorar.js`, `estudio.js`, `offline_mesh.js`).
pub fn verify_structural_dto_subtyping(workspace_root: &Path) -> Result<(), String> {
    let census_path = workspace_root.join("web/data/master_census_summary.json");
    let census_raw = fs::read_to_string(&census_path)
        .map_err(|e| format!("Failed reading {}: {}", census_path.display(), e))?;
    let census_val: serde_json::Value = serde_json::from_str(&census_raw)
        .map_err(|e| format!("Invalid JSON in {}: {}", census_path.display(), e))?;
    for req_key in [
        "total_living_languages",
        "regions",
        "macro_regions_12",
        "sovereign_tiers_4",
        "formulaic_entropy",
        "stp_ledger_progress",
    ] {
        if census_val.get(req_key).is_none() {
            return Err(format!(
                "[DTO-DROP] master_census_summary.json missing required key '{}'",
                req_key
            ));
        }
    }

    let rosetta_path = workspace_root.join("web/shards/philology_rosetta_index.json");
    let rosetta_raw = fs::read_to_string(&rosetta_path)
        .map_err(|e| format!("Failed reading {}: {}", rosetta_path.display(), e))?;
    let rosetta_val: serde_json::Value = serde_json::from_str(&rosetta_raw)
        .map_err(|e| format!("Invalid JSON in {}: {}", rosetta_path.display(), e))?;
    for req_key in [
        "residual_class_counts",
        "alignment_residuals_5_classes",
        "annotation_index_report",
        "blind_calibration_report",
    ] {
        if rosetta_val.get(req_key).is_none() {
            return Err(format!(
                "[DTO-DROP] philology_rosetta_index.json missing required key '{}'",
                req_key
            ));
        }
    }

    let mut estudio_js = fs::read_to_string(workspace_root.join("web/mostrador/estudio.js"))
        .map_err(|e| format!("Failed reading estudio.js: {}", e))?;
    if let Ok(rosetta_leaf) =
        fs::read_to_string(workspace_root.join("web/mostrador/estudio_rosetta_and_realia.js"))
    {
        estudio_js.push('\n');
        estudio_js.push_str(&rosetta_leaf);
    }
    for kind in [
        "KETIV_QERE",
        "VERSIFICATION",
        "TR_SUPPLEMENT",
        "SURFACE_VARIANT",
        "UNMATCHED",
    ] {
        if !estudio_js.contains(kind) {
            return Err(format!(
                "[DTO-DROP] web/mostrador/estudio.js missing ResidualKind '{}'",
                kind
            ));
        }
    }
    Ok(())
}
