import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

import { buildAndVerifyEvangeliosV2Web } from "../../scripts/build_evangelios_v2_web.mjs";

import * as swMod from "../../web/mostrador/sw_routing_core.js";
import {
  CACHE_NAME,
  OPT_IN_META_KEY,
  SHELL_CORE_ASSETS,
  SUPPORTED_BOOK_NAMES_LANGS,
  buildOptInAssetList,
  classifyRequestRoute,
  deriveDeterministicCacheName,
  isCacheableResponse,
  isFullBibleOrWorkPdfUrl,
  serializeFieldFeedbackPatchL1L5,
  setOfflineOptInState,
  shouldFallbackToIndexHtml,
} from "../../web/mostrador/sw_routing_core.js";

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
  assert.equal(CACHE_NAME, deriveDeterministicCacheName("ekovoz-mostrador-v84", SHELL_CORE_ASSETS));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/boot.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/work_plugin_host.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/surface_contract_l1.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/lab_and_cli_contract.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/datos/validator_and_census_lab.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/evangelios_v2_boot.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/evangelios_v2_core.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/evangelios_v2_render.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/evangelios_v2_stage.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/uax24_script_core.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/inbox_relay_transport.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/distribution_and_ooni_client.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/study_word_pager.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/data/field_workshop_stp.json"), false);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/support_contact_modal.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/workshop_live_overlay.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/chrome_and_plane_bindings.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/docx_client_reader.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/datos/authenticity_lab.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/reading_register_controls.js"), false);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/plugins/felices_plugin.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/oral_audio_crc_verifier.js"), false);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_page_contour_preview.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/study_bicanonical_and_diachronic.js"));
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
    "/mostrador/print_work_and_photocopy.js",
    "/mostrador/print_catalog_actions.js",
    "/mostrador/sw_routing_core.js",
    "/mostrador/dom_patch.js",
    "/mostrador/state_store.js",
    "/mostrador/vault_indexeddb.js",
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
    "/mostrador/chrome_static_i18n.js",
    "/mostrador/workshop_inbox_client.js",
    "/mostrador/quine_and_sneakernet.js",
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

test("SLICE_EKO_V2I_24_quine_fallback_doc_rtl_frame67_es1909_and_sneakernet_guard", async () => {
  const {
    buildFullCorpusDeflateQuineHtml,
    buildQuineHtml,
    exportBundleAsFile,
    parseEkpackContainerJs,
  } = await import("../../web/mostrador/offline_mesh.js");

  // 1. RTL attribute on Hebrew/Arabic Quine + __resetToInitialQuineSeed fixed-point reset
  const heQuine = buildQuineHtml("he", "Ekovoz Offline Quine", {
    book: "GEN",
    chapter: 1,
    verses: { "1": "בְּרֵאאשִׁית בָּרָא אֱלֹהִים" },
  });
  assert.match(heQuine, /<html lang="he" dir="rtl">/);
  assert.match(heQuine, /window\.__resetToInitialQuineSeed/);

  // 2. fallbackChapterDoc signature honored when packBytes == null
  const fbQuine = await buildFullCorpusDeflateQuineHtml("es", "Ekovoz Offline Quine", {
    packBytes: null,
    fallbackChapterDoc: {
      book: "JHN",
      chapter: 3,
      verses: { "16": "Porque tanto amó Dios al mundo..." },
    },
  });
  assert.match(fbQuine, /JHN 3/);
  assert.match(fbQuine, /Porque tanto amó Dios al mundo/);

  // 3. Frame 67 es-1909 decoded in Quine when lang === 'es-1909'
  const webPackPath = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const rootPackPath = path.resolve(WEB_DIR, "..", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPackPath) ? webPackPath : rootPackPath));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const quine1909 = await buildFullCorpusDeflateQuineHtml("es-1909", "RV1909 Quine", {
    packBytes: esBytes,
    parseEkpackContainerJs,
    playerWasm: { exports: playerExports },
    fallbackChapterDoc: { book: "GEN", chapter: 1, verses: {} },
  });
  assert.match(quine1909, /data-quine-books="66"/);
  assert.match(quine1909, /ES-1909/);

  // 4. Sneakernet file export rejects missing packBytes (0 fake signingMessage export)
  assert.throws(
    () => exportBundleAsFile({ lang: "es", packBytes: null }),
    /ERR_SNEAKERNET_MISSING_PACK_BYTES/,
  );
});

test("SLICE_EKO_V2LC_B04_sw_caches_typeset_worker_wasm_schema_and_he_grc_biblical_fonts", () => {
  for (const requiredAsset of [
    "/mostrador/dosis_profiles_schema.js",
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
    SHELL_CORE_ASSETS.includes("/mostrador/offline_font_bundle.js"),
    "SHELL_CORE_ASSETS must precache offline_font_bundle.js",
  );
  assert.ok(
    SHELL_CORE_ASSETS.includes("/mostrador/concordance_search.js"),
    "SHELL_CORE_ASSETS must precache concordance_search.js",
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
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/study_verse_viewmodel.js"), "SHELL_CORE_ASSETS must precache study_verse_viewmodel.js");
  const { resolveTestamentRegime, selectPrimaryLexicalToken, buildCompactVersificationSummary } = await import(
    "../../web/mostrador/study_verse_viewmodel.js"
  );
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
    deriveDeterministicCacheName("ekovoz-mostrador-v84", SHELL_CORE_ASSETS),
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


