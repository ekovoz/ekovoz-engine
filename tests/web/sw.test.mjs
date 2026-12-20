import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "node:vm";
import * as _imp6 from "../../scripts/build_evangelios_v2_web.mjs";
import * as _imp7 from "../../web/mostrador/sw_routing_core.js";
import * as _imp8 from "../../web/mostrador/offline_mesh.js";
import * as _imp9 from "../../web/mostrador/ekpack_binary_codec.js";

// === [sw.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const vm = _imp5.default ?? _imp5;
const { buildAndVerifyEvangeliosV2Web } = _imp6;
const swMod = _imp7;
const { CACHE_NAME, OPT_IN_META_KEY, SHELL_CORE_ASSETS, SUPPORTED_BOOK_NAMES_LANGS, buildOptInAssetList, classifyRequestRoute, deriveDeterministicCacheName, isCacheableResponse, isFullBibleOrWorkPdfUrl, serializeFieldFeedbackPatchL1L5, setOfflineOptInState, shouldFallbackToIndexHtml } = _imp7;

const SW_PATH = fileURLToPath(new URL("../../web/sw.js", import.meta.url));
const WEB_DIR = path.dirname(SW_PATH);

test("classify_request_routes", () => {
  assert.equal(
    swMod.classifyRequestRoute("/index.html", { offlineOptIn: true }),
    "network-first",
  );
  assert.equal(
    swMod.classifyRequestRoute("/wasm/wasm_manifest.json", { offlineOptIn: true }),
    "network-first",
  );
  assert.equal(
    swMod.classifyRequestRoute("/data/offline_packs_catalog.json", { offlineOptIn: true }),
    "network-first",
  );
  assert.equal(
    swMod.classifyRequestRoute("/data/text/es/ROM.json", { offlineOptIn: true }),
    "cache-first",
  );
  assert.equal(
    swMod.classifyRequestRoute("/data/blocks/es/2col-a4/B45.pdf", { offlineOptIn: true }),
    "cache-first",
  );
  assert.equal(
    swMod.classifyRequestRoute("/obras/biblia/ediciones/es/biblia_es_completa_2col-a4.pdf", {
      offlineOptIn: true,
    }),
    "bypass-full-pdf",
  );
});

test("no_cache_without_opt_in", () => {
  for (const path of [
    "/data/text/es/ROM.json",
    "/data/blocks/es/2col-a4/B45.pdf",
    "/packs/es.ekpack",
  ]) {
    assert.equal(
      swMod.classifyRequestRoute(path, { offlineOptIn: false }),
      "network-only",
    );
  }
  for (const shellPath of [
    "/",
    "/index.html",
    "/mostrador.js",
    "/mostrador.css",
    "/mostrador/data_layer.js",
    "/mostrador/vault_indexeddb.js",
    "/i18n/en.json",
    "/data/offline_packs_catalog.json",
    "/data/catalog.json",
  ]) {
    assert.equal(
      swMod.classifyRequestRoute(shellPath, { offlineOptIn: false }),
      "network-first",
    );
  }
  for (const lazyEv of [
    "/data/evangelios/plan_evangelios_v2.json",
    "/data/evangelios/guarda_3_v2.json",
    "/data/evangelios/profiles_shelf_v2.json",
    "/data/archive_evangelios_v2.json",
    "/wasm/ekovoz_player_wasm.wasm",
    "/packs/fonts/CharisSIL-Regular.ttf.zst",
  ]) {
    assert.equal(
      swMod.classifyRequestRoute(lazyEv, { offlineOptIn: false }),
      "cache-first",
    );
  }
});

test("never_caches_full_pdf", () => {
  assert.equal(
    swMod.classifyRequestRoute("/obras/biblia/ediciones/es/biblia_es_completa_2col-a4.pdf", {
      offlineOptIn: true,
    }),
    "bypass-full-pdf",
  );
  assert.equal(
    swMod.classifyRequestRoute("/dist/es/v1/mostrador/felices-es-v1-booklet.pdf", {
      offlineOptIn: true,
    }),
    "bypass-full-pdf",
  );
});

test("zero_legacy_eco_zst_slicing", () => {
  const src = fs.readFileSync(SW_PATH, "utf8");
  assert.equal("serveVirtualRangeSlice206" in swMod, false);
  assert.equal("synthesizeOfflineClientQuine" in swMod, false);
  assert.doesNotMatch(src, /serveVirtualRangeSlice206/);
  assert.doesNotMatch(src, /synthesizeOfflineClientQuine/);
});

test("R45_SLICE_187_shell_core_assets_includes_bible_constants_and_r45_seams", () => {
  assert.match(CACHE_NAME, /^ekovoz-mostrador-v\d+-[0-9a-f]{8}$/);
  assert.equal(CACHE_NAME, deriveDeterministicCacheName("ekovoz-mostrador-v86", SHELL_CORE_ASSETS));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/boot.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/stage_dom_bindings.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/surface_contracts.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/datos/validator_and_census_lab.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/evangelios_v2_boot.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/evangelios_v2_core.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/evangelios_v2_stage.js"), false);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/orthography_wfst.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/workshop_inbox_and_support.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/vault_and_offline_library.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/drawer_study.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/data/field_workshop_stp.json"), false);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/drawer_share.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/datos/authenticity_lab.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/reading_register_controls.js"), false);
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/svg_icons.js"), false);
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/oral_audio_crc_verifier.js"), false);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_guide_and_imposition.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/estudio.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/datos/typography_lab.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/data/onomasticon_3657.json.zst"), "SHELL_CORE_ASSETS must precache onomasticon_3657.json.zst");
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/evangelios.js"), "D5-R11 (Chesterton): SHELL_CORE_ASSETS keeps evangelios.js shared by Biblia & Felices");
  assert.equal(SHELL_CORE_ASSETS.includes("/data/evangelios/corpus.json"), false, "Obsolete V1 corpus.json never cached");
  for (const v2Asset of [
    "/data/evangelios/plan_evangelios_v2.json",
    "/data/evangelios/guarda_3_v2.json",
    "/data/evangelios/profiles_shelf_v2.json",
    "/data/evangelios/ot_titles_v2.json",
    "/data/evangelios/symbols_defs_v2.svg",
    "/data/archive_evangelios_v2.json",
  ]) {
    assert.equal(classifyRequestRoute(v2Asset, { offlineOptIn: true }), "cache-first", `Must cache-first ${v2Asset}`);
  }
  const swSrc = fs.readFileSync(SW_PATH, "utf8");
  const cacheMatch = swSrc.match(/const CACHE_NAME = ["']([^"']+)["'];/);
  assert.equal(cacheMatch?.[1], CACHE_NAME, "web/sw.js CACHE_NAME must match sw_routing_core.js");
  const coreBlock = swSrc.match(/const SHELL_CORE_ASSETS = \[([\s\S]*?)\];/);
  assert.ok(coreBlock, "web/sw.js must define SHELL_CORE_ASSETS");
  const swAssets = new Set([...coreBlock[1].matchAll(/"([^"]+)"/g)].map((m) => m[1]));
  const coreSet = new Set(SHELL_CORE_ASSETS);
  assert.deepEqual(
    [...coreSet].filter((x) => !swAssets.has(x)),
    [],
    "web/sw.js SHELL_CORE_ASSETS missing entries from sw_routing_core.js",
  );
  assert.deepEqual(
    [...swAssets].filter((x) => !coreSet.has(x)),
    [],
    "web/sw.js SHELL_CORE_ASSETS has extra drift entries vs sw_routing_core.js",
  );
  assert.doesNotMatch(swSrc, /^\s*export\b/m, "web/sw.js clásico no debe contener sentencias export");
  assert.doesNotMatch(swSrc, /^\s*import\b/m, "web/sw.js clásico no debe contener sentencias import");
  assert.equal(OPT_IN_META_KEY, "/__ekovoz_meta/offline-opt-in");
  assert.equal(shouldFallbackToIndexHtml({ mode: "navigate" }), true);
  assert.equal(shouldFallbackToIndexHtml({ mode: "cors" }), false);
  assert.equal(isCacheableResponse({ status: 200, type: "basic" }), true);
  assert.equal(isCacheableResponse({ status: 200, type: "opaque" }), false);
  assert.equal(SUPPORTED_BOOK_NAMES_LANGS.size, 17);
  for (const requiredAsset of [
    "/bible_constants.js",
    "/mostrador/stage_dom_bindings.js",
    "/mostrador/print_guide_and_imposition.js",
    "/mostrador/drawer_print.js",
    "/mostrador/sw_routing_core.js",
    "/mostrador/surface_compositor.js",
    "/mostrador/state_store.js",
    "/mostrador/vault_and_offline_library.js",
    "/canon_lexicon.json",
    "/downloads_manifest.json",
    "/wasm/wasm_manifest.json",
    "/data/offline_packs_catalog.json",
    "/data/book_names/es.json",
    "/data/book_names/ar.json",
    "/data/book_names/zh-Hans.json",
  ]) {
    assert.ok(
      SHELL_CORE_ASSETS.includes(requiredAsset),
      `SHELL_CORE_ASSETS missing ${requiredAsset}`,
    );
    const diskPath = path.join(WEB_DIR, requiredAsset.slice(1));
    assert.equal(fs.existsSync(diskPath), true, `Missing on disk: ${diskPath}`);
  }
  assert.equal(isFullBibleOrWorkPdfUrl("/data/blocks/es/2col-a4/B01.pdf"), false);
  assert.equal(isFullBibleOrWorkPdfUrl("/dist/es/v1/mostrador/felices-es-v1-a4.pdf"), true);
  assert.equal(setOfflineOptInState(false), false);
  const optInUrls = buildOptInAssetList({ uiLocale: "es", lang: "es", books: ["ROM"] });
  assert.ok(optInUrls.includes("/bible_constants.js"));
  assert.equal(optInUrls.includes("/mostrador/oral_portico_wasm.js"), false);
  assert.ok(optInUrls.includes("/mostrador/stage_dom_bindings.js"));
  assert.equal(classifyRequestRoute("/mostrador/stage_dom_bindings.js", { offlineOptIn: true }), "network-first");
  const patch = serializeFieldFeedbackPatchL1L5({ langCode: "stp", cascadeLevel: "L2" });
  assert.equal(patch.audio_bytes, 0);

  // SLICE-EKO-V2H-09: Exact casing for zh-Hans / bn-BD and 0 nonexistent /i18n/*.json URLs
  const zhOptIn = buildOptInAssetList({ uiLocale: "zh-Hans", lang: "zh-Hans" });
  assert.ok(zhOptIn.includes("/i18n/zh-Hans.json"), "zh-Hans must preserve exact case /i18n/zh-Hans.json");
  assert.equal(zhOptIn.includes("/i18n/zh-hans.json"), false, "Lowercase /i18n/zh-hans.json 404 must not be emitted");
  for (const unlocalizedUi of ["de", "stp", "he", "grc"]) {
    const list = buildOptInAssetList({ uiLocale: unlocalizedUi, lang: "es" });
    assert.equal(
      list.includes(`/i18n/${unlocalizedUi}.json`),
      false,
      `Nonexistent /i18n/${unlocalizedUi}.json must not be emitted`,
    );
  }
  for (const wsh1Asset of [
    "/mostrador/i18n.js",
    "/mostrador/workshop_inbox_and_support.js",
    "/mostrador/offline_mesh.js",
    "/datos/",
    "/datos/index.html",
    "/datos/datos.js",
    "/data/formulaic_index.json",
  ]) {
    assert.ok(SHELL_CORE_ASSETS.includes(wsh1Asset), `SHELL_CORE_ASSETS missing ${wsh1Asset}`);
  }
  for (const purgedAsset of [
    "/mostrador/workshop_overlay_store.js",
    "/mostrador/cascade_l1_l5.js",
    "/mostrador/drawer_workshop_cards.js",
    "/mostrador/mejorar_audit_renderers.js",
    "/mostrador/workshop_audit_and_langs.js",
  ]) {
    assert.equal(SHELL_CORE_ASSETS.includes(purgedAsset), false, `Obsolete module still in SW precache: ${purgedAsset}`);
  }
});

test("T_OBS_V2LB_03_transitive_static_esm_closure_from_mostrador_100pct_in_SHELL_CORE_ASSETS", () => {
  const visited = new Set();
  const queue = [path.join(WEB_DIR, "mostrador.js")];
  const missingFromSw = [];
  const missingOnDisk = [];
  const importRe = /(?:^|\n)\s*(?:import|export)\b[^"'`]*?\bfrom\s+["'](\.[^"']+)["']|import\(\s*["'](\.[^"']+)["']\s*\)/g;

  while (queue.length > 0) {
    const absPath = path.normalize(queue.shift());
    if (visited.has(absPath)) continue;
    visited.add(absPath);
    const relUrl = "/" + path.relative(WEB_DIR, absPath).replace(/\\/g, "/");
    if (!fs.existsSync(absPath)) {
      missingOnDisk.push(relUrl);
      continue;
    }
    if (!SHELL_CORE_ASSETS.includes(relUrl)) {
      missingFromSw.push(relUrl);
    }
    const src = fs.readFileSync(absPath, "utf8");
    let m;
    while ((m = importRe.exec(src)) !== null) {
      const spec = m[1] || m[2];
      if (!spec || spec.endsWith(".json") || spec.endsWith(".wasm")) continue;
      const targetAbs = path.resolve(path.dirname(absPath), spec);
      if (!visited.has(path.normalize(targetAbs))) {
        queue.push(targetAbs);
      }
    }
  }
  assert.deepEqual(missingOnDisk, [], "Transitive ESM graph must resolve 100% on disk");
  assert.deepEqual(missingFromSw, [], "SHELL_CORE_ASSETS must cover 100% of transitive mostrador ESM modules");
  assert.ok(visited.size >= 34, `Expected full transitive web/mostrador module graph (>= 34), got ${visited.size}`);
  assert.equal(fs.existsSync(path.join(WEB_DIR, "data", "formulaic_index.json")), true);
  assert.ok(SHELL_CORE_ASSETS.includes("/data/formulaic_index.json"));
});

test("SLICE_EKO_V2I_24_quine_purged_and_sneakernet_guard", async () => {
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");
  const { exportBundleAsFile } = await import("../../web/mostrador/drawer_print.js");
  const { parseEkpackContainerJs } = await import("../../web/mostrador/ekpack_binary_codec.js");

  // 1. DEB-HIG20-03: client Quine HTML synthesis purged from L1 runtime
  assert.equal(offlineMod.buildQuineHtml, undefined);
  assert.equal(offlineMod.buildFullCorpusDeflateQuineHtml, undefined);

  // 2. Real es.ekpack container parses 66 books offline via playerWasm
  const webPackPath = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const rootPackPath = path.resolve(WEB_DIR, "..", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPackPath) ? webPackPath : rootPackPath));
  const playerWasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")));
  const playerWasm = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {});
  const parsed = parseEkpackContainerJs(esBytes, playerWasm);
  assert.ok(parsed && parsed.books?.length === 66, "es.ekpack must contain 66 parsed books");

  // 3. Sneakernet file export rejects missing packBytes (0 fake signingMessage export)
  assert.throws(
    () => exportBundleAsFile({ lang: "es", packBytes: null }),
    /ERR_SNEAKERNET_MISSING_PACK_BYTES/,
  );
});

test("SLICE_EKO_V2LC_B04_sw_caches_typeset_worker_wasm_schema_and_he_grc_biblical_fonts", () => {
  for (const requiredAsset of [
    "/mostrador/dosis_profiles_and_fonts.js",
    "/mostrador/ekovoz_typeset_worker.wasm",
    "/assets/fonts/Cardo-Hebrew-Biblical.ttf",
    "/assets/fonts/EBGaramond-Greek-Biblical.ttf",
  ]) {
    assert.ok(SHELL_CORE_ASSETS.includes(requiredAsset), `SHELL_CORE_ASSETS missing ${requiredAsset}`);
    assert.equal(fs.existsSync(path.join(WEB_DIR, requiredAsset.slice(1))), true, `Missing asset: ${requiredAsset}`);
  }
  assert.equal(
    classifyRequestRoute("/mostrador/ekovoz_typeset_worker.wasm", { offlineOptIn: true }),
    "cache-first",
  );
  assert.equal(
    classifyRequestRoute("/assets/fonts/Cardo-Hebrew-Biblical.ttf", { offlineOptIn: true }),
    "cache-first",
  );
  assert.equal(
    classifyRequestRoute("/assets/fonts/EBGaramond-Greek-Biblical.ttf", { offlineOptIn: true }),
    "cache-first",
  );
  assert.ok(
    SHELL_CORE_ASSETS.includes("/mostrador/ekpack_binary_codec.js"),
    "SHELL_CORE_ASSETS must precache extracted ekpack_binary_codec.js",
  );
  assert.ok(
    SHELL_CORE_ASSETS.includes("/mostrador/offline_mesh.js"),
    "SHELL_CORE_ASSETS must precache offline_mesh.js",
  );
  assert.ok(
    SHELL_CORE_ASSETS.includes("/mostrador/estudio.js"),
    "SHELL_CORE_ASSETS must precache estudio.js",
  );
  assert.equal(
    classifyRequestRoute("/packs/fonts/NotoSansDevanagari-Regular.ttf.zst", { offlineOptIn: true }),
    "cache-first",
  );
  assert.equal(
    classifyRequestRoute("/packs/fonts/ekovoz_fonts_bundle_v1.ekfonts", { offlineOptIn: true }),
    "cache-first",
  );
  assert.equal(
    classifyRequestRoute("https://evil.example/packs/fonts/NotoSansDevanagari-Regular.ttf.zst", {
      offlineOptIn: true,
    }),
    "network-first",
  );
  const hiOptIn = buildOptInAssetList({ uiLocale: "hi", lang: "hi" });
  assert.ok(
    hiOptIn.includes("/packs/fonts/NotoSansDevanagari-Regular.ttf.zst"),
    "Active non-Latin opt-in must include its .ttf.zst font asset",
  );
  const esOptIn = buildOptInAssetList({ uiLocale: "es", lang: "es" });
  assert.equal(
    esOptIn.some((u) => u.startsWith("/packs/fonts/")),
    false,
    "Latin opt-in must not pull extra /packs/fonts assets beyond Tier-0",
  );
});

test("SLICE_EKO_HIG3_04_study_verse_viewmodel_pure_and_in_sw", async () => {
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/estudio.js"), "SHELL_CORE_ASSETS must precache estudio.js");
  const { resolveTestamentRegime, selectPrimaryLexicalToken, buildCompactVersificationSummary } = await import("../../web/mostrador/estudio.js");
  const rom = resolveTestamentRegime("ROM", 8, 28, { hasDivergence: false, mtRef: "ROM.8.28", label: "MT = Occidental (ROM.8.28)" }, "es");
  assert.equal(rom.isNt, true);
  assert.equal(rom.sourceTradition, "SBLGNT");
  assert.doesNotMatch(rom.label, /\bMT\b/);
  assert.equal(rom.label, "NT Griego (ROM.8.28)");

  const picked = selectPrimaryLexicalToken(
    [{ c07_strong_id: "G3708", func: true }, { c07_strong_id: "G3933", func: false }],
    (r) => !r.func,
  );
  assert.equal(picked.strongId, "G3933");

  const compact = buildCompactVersificationSummary({ mtRef: "PSA.23.1", hasDivergence: true }, null, "es");
  assert.match(compact.oneLineText, /PSA 23:1/);
});

test("SLICE_EV2I_01_sw_cache_parity_and_dynamic_imports_precached", () => {
  const swSrc = fs.readFileSync(SW_PATH, "utf8");
  const m = swSrc.match(/const\s+CACHE_NAME\s*=\s*"([^"]+)"/);
  assert.ok(m && m[1] === CACHE_NAME, `sw.js CACHE_NAME (${m?.[1]}) must match sw_routing_core.js (${CACHE_NAME})`);
  const evFiles = fs.readdirSync(path.join(WEB_DIR, "mostrador")).filter((f) => /^evangelios_v2_.*\.js$/.test(f));
  for (const f of evFiles) {
    const src = fs.readFileSync(path.join(WEB_DIR, "mostrador", f), "utf8");
    for (const hit of src.matchAll(/\bimport\(\s*["']\.\/([^"']+\.js)["']\s*\)/g)) {
      const assetPath = `/mostrador/${hit[1]}`;
      assert.ok(SHELL_CORE_ASSETS.includes(assetPath), `Dynamic import ${assetPath} in ${f} missing from SHELL_CORE_ASSETS`);
      assert.ok(swSrc.includes(assetPath), `Dynamic import ${assetPath} in ${f} missing from sw.js SHELL_CORE_ASSETS`);
    }
  }
  // SLICE-EV2KA-02: evaluate real generated web/sw.js directly in vm (0 mirror-only blindspot H120)
  const sandbox = { URL, Response, self: undefined, caches: undefined };
  const realSw = vm.runInNewContext(
    `${swSrc}\n({ classifyRequestRoute, buildOptInAssetList, KNOWN_I18N_CATALOG_FILES, SHELL_CORE_ASSETS, EVANGELIOS_LITE_SHELL_ASSETS, ACTIVE_LANG_FONT_ZST_MAP, CACHE_NAME });`,
    sandbox,
  );
  assert.equal(realSw.CACHE_NAME, CACHE_NAME);
  assert.match(realSw.CACHE_NAME, /^ekovoz-mostrador-v\d+-[0-9a-f]{8}$/);
  assert.equal(
    CACHE_NAME,
    deriveDeterministicCacheName("ekovoz-mostrador-v86", SHELL_CORE_ASSETS),
    "CACHE_NAME debe derivarse determinísticamente de SHELL_CORE_ASSETS",
  );
  for (const evShellUrl of [
    "/",
    "/index.html",
    "/mostrador.js",
    "/mostrador.css",
    "/mostrador/data_layer.js",
    "/i18n/es.json",
    "/mostrador/evangelios_v2_boot.js",
    "/mostrador/evangelios_v2_route_tiny.js",
    "/mostrador/tanda_print_worker.js",
  ]) {
    assert.equal(realSw.classifyRequestRoute(evShellUrl, { offlineOptIn: false }), "network-first", `Real web/sw.js must serve ${evShellUrl} without opt-in`);
  }
  assert.equal(
    realSw.classifyRequestRoute("/mostrador/ekovoz_typeset_worker.wasm", { offlineOptIn: false }),
    "cache-first",
  );
  assert.equal(
    realSw.classifyRequestRoute("/wasm/ekovoz_player_wasm.wasm", { offlineOptIn: false }),
    "cache-first",
  );
  assert.equal(
    realSw.classifyRequestRoute("/packs/fonts/CharisSIL-Regular.ttf.zst", { offlineOptIn: false }),
    "cache-first",
  );
  assert.equal(
    realSw.classifyRequestRoute("/assets/fonts/CharisSIL-Regular.ttf", { offlineOptIn: false }),
    "cache-first",
  );
  assert.equal(
    realSw.classifyRequestRoute("/data/catalog.json", { offlineOptIn: false }),
    "network-first",
  );
  const fManifest = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "fonts_zst_manifest.json"), "utf8"));
  assert.equal(realSw.ACTIVE_LANG_FONT_ZST_MAP.ar, `${fManifest.script_fonts.Arab}.zst`);
  assert.equal(realSw.ACTIVE_LANG_FONT_ZST_MAP.ur, `${fManifest.script_fonts.Arab}.zst`);
  assert.equal(realSw.ACTIVE_LANG_FONT_ZST_MAP.he, `${fManifest.script_fonts.Hebr}.zst`);
  assert.equal(realSw.ACTIVE_LANG_FONT_ZST_MAP.ru, `${fManifest.script_fonts.Cyrl}.zst`);
  assert.ok(realSw.EVANGELIOS_LITE_SHELL_ASSETS.includes("/index.html"));
  assert.match(swSrc, /caches\.match\("\/index\.html",\s*\{\s*ignoreSearch:\s*true\s*\}/);
  for (const evDataUrl of [
    "/data/evangelios/plan_evangelios_v2.json",
    "/data/evangelios/guarda_3_v2.json",
    "/data/evangelios/profiles_shelf_v2.json",
    "/data/evangelios/ot_titles_v2.json",
    "/data/evangelios/symbols_defs_v2.svg",
    "/data/archive_evangelios_v2.json",
  ]) {
    assert.equal(realSw.classifyRequestRoute(evDataUrl, { offlineOptIn: false }), "cache-first", `Real web/sw.js must cache-first ${evDataUrl} without opt-in`);
    assert.ok(realSw.SHELL_CORE_ASSETS.includes(evDataUrl), `Real web/sw.js SHELL_CORE_ASSETS must include ${evDataUrl}`);
  }
  const diskLocales = fs.readdirSync(path.join(WEB_DIR, "i18n")).filter((f) => f.endsWith(".json") && f !== "index.json");
  for (const locFile of diskLocales) {
    const key = locFile.replace(/\.json$/i, "").toLowerCase();
    assert.equal(realSw.KNOWN_I18N_CATALOG_FILES[key], locFile, `Real web/sw.js missing i18n locale ${locFile}`);
  }
  buildAndVerifyEvangeliosV2Web({ write: false, check: true });
});

test("SLICE_HRV_EKO_03_web_input_digest_is_deterministic_without_build", async () => {
  const { computeWebInputDigest } = await import("../no_process_runner.mjs");
  const repoRoot = path.resolve(WEB_DIR, "..");
  const d1 = computeWebInputDigest(repoRoot);
  const d2 = computeWebInputDigest(repoRoot);
  assert.match(d1, /^[0-9a-f]{64}$/);
  assert.equal(d1, d2, "SHA-256 web digest debe ser determinista entre invocaciones");
});
}

// === [sw_and_quine.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
assert.equal(_imp8.buildQuineHtml, undefined);
assert.equal(_imp8.buildFullCorpusDeflateQuineHtml, undefined);
const { decodeRfc8878RawZstdFrameJs, parseEkpackContainerJs } = _imp9;
const { SHELL_CORE_ASSETS, buildOptInAssetList, classifyRequestRoute, serializeFieldFeedbackPatchL1L5 } = _imp7;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("test_sw_opt_in_shell_closure_and_client_quine (REQ-BIB-013 | R45 SLICE-187 + SLICE-EKO-V2G-13)", () => {
  // 1. Clausura transitiva de SHELL_CORE_ASSETS y cero rutas /data/text/*.json inexistentes (DEBRIS-V2G-05)
  for (const modPath of [
    "/bible_constants.js",
    "/mostrador.js",
    "/mostrador/stage_dom_bindings.js",
    "/mostrador/offline_mesh.js",
    "/mostrador/data_layer_wasm_codecs.js",
    "/mostrador/bridge_and_chapter.js",
  ]) {
    assert.ok(
      SHELL_CORE_ASSETS.includes(modPath),
      `SHELL_CORE_ASSETS debe incluir ${modPath}`,
    );
    assert.equal(
      fs.existsSync(path.join(REPO_ROOT, "web", modPath.slice(1))),
      true,
      `El módulo ${modPath} debe existir en disco`,
    );
  }
  const optInAssets = buildOptInAssetList({ uiLocale: "es", lang: "es" });
  assert.equal(
    optInAssets.some((u) => u.includes("/data/text/")),
    false,
    "DEBRIS-V2G-05: buildOptInAssetList must never include nonexistent /data/text/*.json URLs",
  );
  assert.equal(
    classifyRequestRoute("/packs/es.ekpack", { offlineOptIn: true, hasRangeHeader: false }),
    "cache-first",
  );
  assert.equal(
    classifyRequestRoute("/packs/es.ekpack", { offlineOptIn: true, hasRangeHeader: true }),
    "network-only",
  );
  assert.equal(
    classifyRequestRoute("/obras/biblia/ediciones/es/biblia_es_completa_2col-a4.pdf", {
      offlineOptIn: true,
    }),
    "bypass-full-pdf",
  );

  // 2. DEB-HIG20-03: sin Quine cliente en drawer_share.js y sin URL muerta /obras/biblia/packs/
  const shareSrc = fs.readFileSync(path.join(REPO_ROOT, "web", "mostrador", "drawer_share.js"), "utf8");
  assert.equal(
    shareSrc.includes("obras/biblia/packs/"),
    false,
    "DEBRIS-V2G-06: dead obras/biblia/packs/.../lector_offline URL must be purged from drawer_share.js",
  );
  assert.equal(_imp8.buildQuineHtml, undefined, "DEB-HIG20-03: client Quine generator purged from offline_mesh.js");

  // 3. Retroalimentación de campo en Texto Puro L1-L5 (35C — 0 Bytes Audio)
  const patch = serializeFieldFeedbackPatchL1L5({
    langCode: "stp",
    cascadeLevel: "L3",
    targetRefOrLemma: "G1577",
    oldSurface: "templo",
    newSurface: "comunidad reunida",
    notePureText: "Corrección léxica comunitaria en texto puro",
  });
  assert.equal(patch.audio_bytes, 0);
  assert.equal(patch.jpg_bytes, 0);
  assert.equal(patch.cascade_level, "L3");

  // 4. Verificar que web/index.html incluye #bibleFieldWorkshopSheet y #cascadeImpactPreviewList
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web", "index.html"), "utf8");
  assert.ok(indexHtml.includes('id="bibleFieldWorkshopSheet"'));
  assert.ok(indexHtml.includes('id="cascadeImpactPreviewList"'));
});

test("SLICE_EKO_V2H_10_full_66_book_ekpack_zstd_decompression_roundtrip_zero_fetch", async () => {
  const primaryPackPath = path.join(REPO_ROOT, "packs", "es.ekpack");
  const fallbackPackPath = path.join(REPO_ROOT, "web", "data", "packs", "es.ekpack");
  const esPackBytes = new Uint8Array(
    fs.readFileSync(fs.existsSync(primaryPackPath) ? primaryPackPath : fallbackPackPath),
  );
  const { parseEkpackFrame0UnverifiedLayout } = await import("../../web/mostrador/ekpack_binary_codec.js");
  const { decodeZstdFrameInPlayerWasm } = await import("../../web/mostrador/data_layer_wasm_codecs.js");
  const wasmBytes = new Uint8Array(
    fs.readFileSync(path.join(REPO_ROOT, "web", "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerWasm = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {});
  const parsed = parseEkpackContainerJs(esPackBytes, playerWasm);
  assert.equal(parsed.books.length, 66, "es.ekpack must expose all 66 books");
  const f0 = parseEkpackFrame0UnverifiedLayout(esPackBytes, playerWasm);
  const decodedSym = decodeZstdFrameInPlayerWasm(playerWasm, f0.symZstdSlice);
  assert.ok(decodedSym instanceof Uint8Array && decodedSym.byteLength > 0, "Zstd symbol table decode must yield bytes");

  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/offline_mesh.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_guide_and_imposition.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/estudio.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/datos/typography_lab.js"));
});

test("SLICE_EKO_RC23_quine_progressive_vault_and_zero_network", () => {
  const rsPath = fileURLToPath(new URL("../../crates/ekovoz-cli/src/quine_builder.rs", import.meta.url));
  const rsSrc = fs.readFileSync(rsPath, "utf8");
  assert.ok(rsSrc.includes('id="btnQuineOpenVault" class="btn" hidden'), "Quine builder must include hidden progressive #btnQuineOpenVault");
  assert.ok(rsSrc.includes("ekovoz_vault_v2"), "Quine builder must progressively probe IndexedDB ekovoz_vault_v2");
  assert.ok(rsSrc.includes("openVaultQuickSwitch"), "Quine builder must define openVaultQuickSwitch");
  assert.equal(rsSrc.includes("fetch("), false, "quine_builder.rs must retain 0 fetch() calls");
});
}
