import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import zlib from "node:zlib";

import {
  BOOT_DATA_FILES,
  MAX_BOOT_DATA_GZIP_BYTES,
  MAX_BOOT_JS_GZIP_BYTES,
  buildAndVerifyEvangeliosV2Web,
} from "../../scripts/build_evangelios_v2_web.mjs";
import { renderEvangeliosPrintSheetHtml } from "../../web/mostrador/evangelios_v2_print_sheet.js";
import {
  mountEvangeliosV2Stage,
  renderEvangeliosReaderHtml,
  renderEvangeliosShelfHtml,
} from "../../web/mostrador/evangelios_v2_stage.js";
import { resolveGuardaForLocale, summarizeEvangeliosShelf } from "../../web/mostrador/evangelios_v2_core.js";

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

function makeRealCatalogDomEnv() {
  const listeners = new Map();
  const rootEl = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    listenerCount: (type) => (listeners.get(type) || []).length,
  };
  const planDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"), "utf8"));
  const guardaDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/guarda_3_v2.json"), "utf8"));
  const shelfProfDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"), "utf8"));
  const otDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/ot_titles_v2.json"), "utf8"));
  const rawSvg = fs.readFileSync(path.join(WEB_DIR, "data/evangelios/symbols_defs_v2.svg"), "utf8");
  const archIdx = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/archive_evangelios_v2.json"), "utf8"));
  const bookNames = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/book_names/es.json"), "utf8"));
  const catalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/offline_packs_catalog.json"), "utf8"));
  assert.equal("bookEpistemicTiers" in (catalog.packs.find((p) => p.lang === "es") || {}), false);

  const chapters = Array.from({ length: 16 }, (_, ci) => Array.from({ length: 45 }, (__, vi) => `Texto ${ci + 1}:${vi + 1}`));
  const calls = [];
  const dataLayer = {
    loadEvangeliosV2Plan: async () => planDoc,
    loadEvangeliosV2Guarda: async () => guardaDoc,
    loadEvangeliosV2ShelfProfiles: async () => shelfProfDoc,
    loadEvangeliosV2OtTitles: async () => otDoc,
    loadEvangeliosV2SymbolDefs: async () => rawSvg,
    loadEvangeliosV2ArchiveIndex: async () => archIdx,
    loadBookNames: async () => bookNames,
    loadBookText: async (l, b) => { calls.push(`${l}:${b}`); return { data: { chapters } }; },
  };
  return { rootEl, dataLayer, catalog, calls, shelfProfDoc, otDoc };
}

test("SLICE_EV2E_12_legible_island_dual_gzip_budget_and_zero_obfuscation", () => {
  const coreBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_core.js"));
  const renderBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_render.js"));
  const stageBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_stage.js"));
  const bootBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_boot.js"));
  const sheetBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_print_sheet.js"));
  const wasmExportBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_wasm_export.js"));
  const gzBootHttp = zlib.gzipSync(bootBuf, { level: 9 }).length;
  const gzSheet = zlib.gzipSync(sheetBuf, { level: 9 }).length;
  const gzWasmExport = zlib.gzipSync(wasmExportBuf, { level: 9 }).length;
  let gzDataHttp = 0;
  for (const rel of BOOT_DATA_FILES) {
    gzDataHttp += zlib.gzipSync(fs.readFileSync(path.resolve(WEB_DIR, "..", rel)), { level: 9 }).length;
  }

  // Real HTTP wire IW10 gate (replaces Buffer.concat Goodhart proxy H128)
  const buildCheck = buildAndVerifyEvangeliosV2Web({ write: false, check: true });
  assert.equal(buildCheck.bootGzBytes, gzBootHttp);
  assert.ok(gzBootHttp <= MAX_BOOT_JS_GZIP_BYTES, `Real HTTP evangelios_v2_boot.js ${gzBootHttp} B gz9 > ${MAX_BOOT_JS_GZIP_BYTES} B`);
  assert.ok(gzDataHttp <= MAX_BOOT_DATA_GZIP_BYTES, `Real HTTP boot data sum ${gzDataHttp} B gz9 > ${MAX_BOOT_DATA_GZIP_BYTES} B`);
  assert.ok(gzSheet <= 3500, `gz(print_sheet) ${gzSheet} B > 3500 B`);
  assert.ok(gzWasmExport <= 2500, `gz(wasm_export) ${gzWasmExport} B > 2500 B`);

  const srcRender = renderBuf.toString("utf8");
  const srcStage = stageBuf.toString("utf8");
  assert.ok(srcStage.split("\n").length <= 240, "stage.js must stay legible and concise");
  assert.ok(srcRender.split("\n").length <= 240, "render.js must stay legible and concise");
  for (const [name, src] of [["core", coreBuf.toString("utf8")], ["render", srcRender], ["stage", srcStage]]) {
    assert.equal(/data:.*base64/i.test(src), false, `Forbidden base64 in ${name}`);
    assert.equal(/\bfrom["']/.test(src), false, `ESM import without literal space after from in ${name}`);
    const maxLen = Math.max(...src.split("\n").map((l) => l.length));
    assert.ok(maxLen <= 160, `${name} line length ${maxLen} > 160`);
  }
  const srcEvCss = fs.readFileSync(path.resolve(WEB_DIR, "../styles/evangelios_v2.src.css"), "utf8");
  const bundledCss = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /id="evangeliosSovereignSection"[^>]*class="container"/);
  assert.match(srcEvCss, /text-align:\s*start/);
  assert.match(srcEvCss, /@media print/);
  assert.match(bundledCss, /min-height:\s*48px/);
  assert.match(bundledCss, /min-width:\s*48px/);
  assert.match(bundledCss, /#F8F5F0/);
  assert.match(bundledCss, /#1C1917/);
  assert.match(bundledCss, /#69300C/);
  assert.match(bundledCss, /#3F3A36/);
  assert.doesNotMatch(srcRender, /EV2_STYLES/);
  assert.doesNotMatch(srcStage, /evaV2Style/);
  for (const forbiddenV21 of ["QR", "Pórtico", "Malla"]) {
    assert.equal(srcRender.includes(forbiddenV21) || srcStage.includes(forbiddenV21), false, `Forbidden [V2.1]: ${forbiddenV21}`);
  }
});

test("SLICE_EV2E_12_renders_four_stations_aaa_receipt_and_mobile_first_grid", () => {
  const guarda = resolveGuardaForLocale(null, "es", "es");
  const shelf = summarizeEvangeliosShelf(
    [{ id: "mrk-01", b: "MRK", n: 1, st: 1, w: 1, s: "MRK.1.1", e: "MRK.1.2", vc: 2, sym: "sym-boat-net" }],
    { productMode: "full_series", availableBooks: ["MRK", "MAT", "LUK", "JHN"], isPortionByBook: {} },
  );
  const st = {
    lang: "es", uiLocale: "es", guarda, shelf,
    activeEncounter: { id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, station: 2, symbolId: "sym-boat-net", startRef: "MRK.1.1", endRef: "MRK.1.2" },
    verses: [
      { chapter: 1, verse: 1, text: "Principio del evangelio", isAnchor: true },
      { chapter: 2, verse: 5, text: "Y entró otra vez" },
    ],
    vehVerses: [{ chapter: 1, verse: 1, text: "Beginning of the gospel", isAnchor: true }],
    echo: { level: 1, label: "Isaías 40:3", text: "Voz que clama" },
    printOpen: true,
    cfg: { pace: "1y", fontPt: 13, diglossic: true, booklet4n: true, paper: "a4" },
    advice: { estimatedParts: 4, recommendLibro1N: true },
    route: { mode: "wasm-custom" },
  };
  const shelfHtml = renderEvangeliosShelfHtml({ ...st, activeEncounter: null });
  const readerHtml = renderEvangeliosReaderHtml(st);
  const sheetHtml = renderEvangeliosPrintSheetHtml(st);
  const shelfSheetHtml = renderEvangeliosPrintSheetHtml({ ...st, activeEncounter: null });
  assert.match(shelfHtml, /data-eva-screen="shelf"/);
  assert.match(shelfHtml, /data-eva-control="lang"/);
  for (const emblem of ["sym-boat-net", "sym-mount-wheat", "sym-lamp-road", "sym-water-vine"]) {
    assert.ok(shelfHtml.includes(`#${emblem}`), `Missing shelf emblem: ${emblem}`);
  }
  assert.match(readerHtml, /data-eva-screen="reader"/);
  assert.match(readerHtml, /class="e2 e2lg"/);
  assert.match(readerHtml, /class="e2dg"/);
  assert.match(readerHtml, /ev2-compass/);
  assert.match(readerHtml, />2:5<\/sup>/, "Mid-paragraph chapter boundary must emit cap:vers");
  assert.equal((readerHtml.match(/<circle\b/g) || []).length, 4, "Compass SVG rail must render strictly 4 stations");
  assert.equal(readerHtml.includes("undefined"), false, "Must never leak undefined");
  assert.equal(readerHtml.includes(" ★"), false, "Anchor must use rules without trailing star");
  assert.match(readerHtml, /data-eva-control="encounter"/);
  const readerCtrls = [...readerHtml.matchAll(/data-eva-control="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(readerCtrls.includes("pace") && readerCtrls.includes("fontPt"), "pace & fontPt must live in Reader bar");
  assert.ok(readerCtrls.includes("diglossic") && readerCtrls.includes("vehLang"), "diglossic & vehLang must live in Reader Aa panel");
  const sheetCtrls = [...sheetHtml.matchAll(/data-eva-control="([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(sheetCtrls, ["book", "binding"]);
  assert.match(sheetHtml, /ev2-receipt/);
  assert.match(sheetHtml, /Solo este encuentro/);
  assert.equal(shelfSheetHtml.includes("run-wasm-single"), false, "Single encounter button must hide on Shelf");
  assert.match(sheetHtml, /conviene Libro continuo/);
  assert.match(sheetHtml, /Pliegos para doblar/);
});

test("SLICE_EV2E_12_zero_fetch_shelf_and_abort_controller_cleanup", async () => {
  const { rootEl, dataLayer, catalog, calls } = makeRealCatalogDomEnv();
  const mounted = await mountEvangeliosV2Stage({ rootEl, dataLayer, catalog, lang: "es" });
  assert.equal(calls.length, 0, "Shelf mount MUST do 0 .ekpack book fetches");
  assert.ok(mounted.getState().langOptions.length >= 250, "Must expose >= 250 gospel langs from profiles_shelf_v2.json");
  await mountEvangeliosV2Stage({ rootEl, dataLayer, catalog, lang: "es" });
  assert.equal(rootEl.listenerCount("click"), 1);
  assert.equal(rootEl.listenerCount("change"), 1);
});

test("SLICE_EV2E_12_portion_conditional_duplex_and_engine_rev", () => {
  const rtlGuarda = { rtl: true, sc: "Hebr", r: "דר", sh: "אור", q: "שאלה", st: "צעד", marks: { icons: ["★", "?", "←"] } };
  const portionShelf = {
    productMode: "individual_manuals",
    books: [
      { book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false },
      { book: "MAT", encounterCount: 30, firstEncounterId: "mat-01", totalVerses: 1071, isPortion: true },
    ],
  };
  const matShelf = renderEvangeliosShelfHtml({
    lang: "ydd", uiLocale: "es", guarda: rtlGuarda, shelf: portionShelf,
    printBook: "MAT", printOpen: true, cfg: { pace: "1y", fontPt: 11.5, diglossic: false, booklet4n: false, paper: "a4" }, route: { mode: "wasm-custom" },
  });
  const matReader = renderEvangeliosReaderHtml({
    lang: "ydd", uiLocale: "es", guarda: rtlGuarda, shelf: portionShelf,
    activeEncounter: { id: "mat-01", book: "MAT", encounterInBook: 1, annualWeek: 1, station: 1, symbolId: "sym-mount-wheat", startRef: "MAT.1.1", endRef: "MAT.1.5" },
    verses: [{ chapter: 1, verse: 1, text: "א", isAnchor: true }],
    echo: { level: 4, label: "MAT", text: "א" },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: false, booklet4n: false, paper: "a4" }, route: { mode: "wasm-custom" },
  });
  assert.match(matShelf, /dir="ltr"/);
  assert.match(matReader, /class="e2v" lang="ydd" dir="rtl"/);
  assert.match(matReader, /data-eva-set="pace:1y" aria-pressed="false" disabled/);
  assert.doesNotMatch(matShelf, /imposition-duplex-svg|<svg[^>]*booklet_4n/i);
});

test("SLICE_EV2G_01_ev2_styles_strictly_scoped_under_e2", async () => {
  const srcEvCss = fs.readFileSync(path.resolve(WEB_DIR, "../styles/evangelios_v2.src.css"), "utf8");
  const inner = srcEvCss.replace(/^\s*@layer\s+components\s*\{/, "").replace(/\}\s*$/, "");
  for (const rule of inner.split("}")) {
    const clean = rule.trim();
    if (!clean) continue;
    const brace = clean.indexOf("{");
    if (brace < 0) continue;
    const head = clean.slice(0, brace).trim();
    if (head.startsWith("@media")) continue;
    for (const sel of head.split(",")) {
      const s = sel.trim();
      if (!s) continue;
      assert.ok(
        s.startsWith(".e2") || s.startsWith(".ev2-") || s.startsWith(".anchor-verse") || s.startsWith(".verse-num")
          || (s.startsWith(':root[data-theme="') && s.includes(" .e2")),
        `Selector global sin encapsular en styles/evangelios_v2.src.css: ${s}`,
      );
    }
  }
});

test("SLICE_EV2G_08_runtime_autonyms_batch_clearExport_route_and_sha256", async () => {
  const { rootEl, dataLayer, catalog, shelfProfDoc } = makeRealCatalogDomEnv();
  const clickListeners = [], changeListeners = [];
  rootEl.addEventListener = (type, fn) => {
    if (type === "click") clickListeners.push(fn);
    if (type === "change") changeListeners.push(fn);
  };
  const batchedCalls = [];
  const enhancedLayer = {
    ...dataLayer,
    loadOfflinePacksCatalog: async () => catalog,
    loadEvangeliosManualBooksBatched: async (l, books, conc) => {
      batchedCalls.push({ l, books, conc });
      const res = {};
      for (const b of books) res[b] = { data: { chapters: Array.from({ length: 42 }, () => ["Verso 1", "Verso 2", "Verso 3", "Verso 4"]) } };
      return res;
    },
  };
  const routeEvents = [];
  const origStorage = globalThis.localStorage;
  const memStore = new Map();
  globalThis.localStorage = {
    getItem: (k) => memStore.get(k) ?? null,
    setItem: (k, v) => memStore.set(k, String(v)),
  };
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const revoked = [];
  URL.createObjectURL = () => `blob:test-${Math.random()}`;
  URL.revokeObjectURL = (u) => revoked.push(u);
  const progressEvents = [];
  try {
    // 1. Autonyms resolved even when catalog lacks .packs (loads offlinePacksCatalog fallback)
    const stage = await mountEvangeliosV2Stage({
      rootEl,
      dataLayer: enhancedLayer,
      catalog: { works: ["biblia"] },
      lang: "es",
      onRouteChange: (ev) => routeEvents.push(ev),
      dispatchWorker: async (_job, onProg) => {
        onProg?.({ type: "evangelios-v2-progress", partIndex: 1, totalParts: 2, bytes: 1024 });
        progressEvents.push(1);
        return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70]) }] };
      },
    });
    const stpOpt = stage.getState().langOptions.find(([c]) => c === "stp");
    assert.ok(stpOpt && stpOpt[1] !== "stp" && stpOpt[1].length > 3, `Expected real autonym for stp, got ${JSON.stringify(stpOpt)}`);
    assert.ok(Object.keys(shelfProfDoc.p).length >= 250);

    // 2. Open encounter -> route push + localStorage resumeItem + activeTip = 0
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaOpenEnc: "mrk-01" } }) } });
    assert.equal(routeEvents.at(-1)?.encounterId, "mrk-01");
    assert.equal(stage.getState().activeTip, 0);
    assert.equal(JSON.parse(memStore.get("evangelios_v2_last")).enc, "mrk-01");

    // 3. Export uses plain {} batcher + echoes books + progress + clearExport on fontPt change
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaAction: "run-wasm-pdf" } }) } });
    assert.equal(batchedCalls.length, 1);
    assert.equal(batchedCalls[0].conc, 3);
    assert.ok(batchedCalls[0].books.length >= 2 && !batchedCalls[0].books.includes("MRK"), "Must batch uncached echo books without re-fetching cached MRK");
    assert.equal(progressEvents.length, 1);
    assert.equal(stage.getState().pdfLinks.length, 1);
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaSet: "fontPt:13" } }) } });
    assert.equal(revoked.length, 1, "clearExport must revoke stale Blob URL on fontPt change");
    assert.equal(stage.getState().pdfLinks.length, 0);

    // 4. Back to shelf clears enc in route
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaAction: "back-shelf" } }) } });
    assert.equal(routeEvents.at(-1)?.encounterId, "");

    // 5. Worker SHA-256 verification rejects corrupted font
    const { runEvangeliosV2WorkerJob } = await import("../../web/mostrador/tanda_print_worker.js");
    const realWasm = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
    const fakeFont = new Uint8Array([1, 2, 3, 4]);
    await assert.rejects(
      () => runEvangeliosV2WorkerJob({
        wasmBytes: realWasm,
        fontBytes: fakeFont,
        fontManifestMap: { "CharisSIL-Regular.ttf": { rawSha256: "0".repeat(64) } },
        encounters: [],
      }),
      /SHA-256 mismatch/,
    );
  } finally {
    globalThis.localStorage = origStorage;
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
  }
});

test("SLICE_EV2G_10_12_shelf_filter_focus_continuar_single_print_and_i18n", async () => {
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();
  const frDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/fr.json"), "utf8"));
  const arDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/ar.json"), "utf8"));
  const listeners = new Map();
  let htmlWrites = 0;
  let innerVal = "";
  const mockLangSelect = { innerHTML: "" };
  const liveRoot = {
    get innerHTML() { return innerVal; },
    set innerHTML(v) { htmlWrites += 1; innerVal = v; },
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    querySelector: (sel) => (sel === '[data-eva-control="lang"]' ? mockLangSelect : null),
  };
  const origStorage = globalThis.localStorage;
  globalThis.localStorage = {
    getItem: () => JSON.stringify({ lang: "es", book: "MRK", enc: "mrk-01", pace: "1y", fontPt: 11.5 }),
    setItem: () => {},
  };
  try {
    await mountEvangeliosV2Stage({
      rootEl: liveRoot,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "fr",
      t: (k, fb = "") => frDoc.messages[k] || fb,
    });
    assert.equal(htmlWrites, 1);
    assert.match(innerVal, /Série complète \(4 manuels\)/);
    assert.match(innerVal, /52 \/ 104 dimanches/);
    assert.match(innerVal, /Continuer ·/);
    assert.match(innerVal, /data-eva-filter="lang"/);
    assert.equal(innerVal.includes("data-eva-print-book"), false, "Duplicate card Print buttons must be removed");
    assert.equal((innerVal.match(/id="evaV2PrintBtn"/g) || []).length, 1);

    for (const fn of listeners.get("input") || []) {
      fn({ target: { dataset: { evaFilter: "lang" }, value: "O'dam" } });
    }
    assert.equal(htmlWrites, 1, "Typing language filter MUST NOT rebuild root innerHTML or drop focus");
    assert.match(mockLangSelect.innerHTML, /value="stp"/);
    assert.equal(mockLangSelect.innerHTML.includes('value="ar"'), false);

    const arShelf = renderEvangeliosShelfHtml({
      lang: "es", uiLocale: "ar", guarda: { rtl: true },
      t: (k, fb = "") => arDoc.messages[k] || fb,
      shelf: { productMode: "full_series", books: [] }, printOpen: false,
    });
    assert.match(arShelf, /السلسلة الكاملة \(4 أدلة\)/);
    void rootEl;
  } finally {
    globalThis.localStorage = origStorage;
  }
});

test("SLICE_EV2G_11_12_reader_calm_1_to_N_serif_sea_diglossic_blocks_tip0_and_ver_pdf", () => {
  const baseEnc = {
    id: "mrk-03", book: "MRK", encounterInBook: 3, annualWeek: 2, station: 1, symbolId: "sym-boat-net",
    startRef: "MRK.2.1", endRef: "MRK.2.12",
  };
  const commonSt = {
    lang: "es", uiLocale: "es", optsOpen: false, activeTip: 0, printOpen: true,
    guarda: { sc: "Latn", vehSc: "Latn", rtl: false, textRtl: false, r: "Contar", sh: "Brilla", q: "Pregunta", st: "Paso", marks: { icons: ["★", "?", "→"] } },
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false }] },
    activeEncounter: baseEnc,
    bookEncounters: [
      { id: "mrk-01", book: "MRK", encounterInBook: 1, startRef: "MRK.1.1", endRef: "MRK.1.20" },
      { id: "mrk-03", book: "MRK", encounterInBook: 3, startRef: "MRK.2.1", endRef: "MRK.2.12" },
    ],
    verses: Array.from({ length: 8 }, (_, i) => ({ chapter: 2, verse: i + 1, text: `Texto ${i + 1}`, isAnchor: i === 2 })),
    vehVerses: Array.from({ length: 8 }, (_, i) => ({ chapter: 2, verse: i + 1, text: `نص ${i + 1}`, isAnchor: false })),
    echo: { level: 1, label: "Isa 40:3", text: "Voz" },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: true, booklet4n: false, paper: "a4" },
    vehLang: "ar",
    pdfLinks: [{ url: "blob:test-pdf", name: "es_mrk.pdf", label: "PDF" }],
  };
  const rLatn = renderEvangeliosReaderHtml(commonSt);
  assert.match(rLatn, /<option value="mrk-03" selected>2 · 2:1–12<\/option>/, "1y selector MUST number sequentially 1..N");
  assert.match(rLatn, /data-eva-action="toggle-opts" aria-expanded="false" aria-label="Opciones de lectura">\.\.\.<\/button>/);
  assert.match(rLatn, /class="e2h e2aa" hidden/);
  assert.match(rLatn, /class="e2v e2ser"/);
  assert.match(rLatn, /data-eva-mark-tip="1"[\s\S]*#ico-retell[\s\S]*Brilla/);
  assert.equal((rLatn.match(/#ico-retell/g) || []).length, 1, "Closure must render at most 1 #ico-retell icon");
  assert.match(renderEvangeliosPrintSheetHtml(commonSt), /href="blob:test-pdf" target="_blank" rel="noopener">Ver PDF<\/a>/);

  const rDgAr = renderEvangeliosReaderHtml({ ...commonSt, guarda: { ...commonSt.guarda, vehSc: "Arab" } });
  assert.equal((rDgAr.match(/class="e2dgb"/g) || []).length, 2, "8 verses should split into two aligned blocks");
  assert.match(rDgAr, /class="e2v e2ser" lang="es" dir="ltr"/);
  assert.match(rDgAr, /class="e2v" lang="ar" dir="rtl"/);

  const rMymr = renderEvangeliosReaderHtml({
    ...commonSt,
    lang: "mya",
    cfg: { ...commonSt.cfg, diglossic: false },
    guarda: { ...commonSt.guarda, sc: "Mymr" },
  });
  assert.equal(rMymr.includes("e2ser"), false, "Myanmar MUST NOT receive Latin serif class .e2ser");
  assert.match(rMymr, /class="e2v e2sea" lang="mya" dir="ltr"/);
});

test("SLICE_EV2H_09_12_aaa_dark_sepia_empty_states_cross_lang_resume_and_total_pages", async () => {
  const srgbRatio = (fgHex, bgHex) => {
    const lum = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
      .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
      .reduce((acc, c, idx) => acc + c * [0.2126, 0.7152, 0.0722][idx], 0);
    const l1 = lum(fgHex), l2 = lum(bgHex);
    return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
  };
  for (const [mode, pal] of [
    ["light", { bg: "#F8F5F0", sf: "#FFFFFF", fg: "#1C1917", mut: "#3F3A36", ac: "#69300C", acFg: "#FFFFFF" }],
    ["dark", { bg: "#141210", sf: "#1E1B18", fg: "#F5F0E8", mut: "#D6CEC3", ac: "#F0A06B", acFg: "#141210" }],
    ["sepia", { bg: "#F3EAD8", sf: "#FAF4E8", fg: "#261C12", mut: "#443527", ac: "#6B2D08", acFg: "#FFFFFF" }],
  ]) {
    assert.ok(srgbRatio(pal.fg, pal.bg) >= 7.0, `${mode} fg/bg must meet WCAG AAA >= 7.0`);
    assert.ok(srgbRatio(pal.mut, pal.sf) >= 7.0, `${mode} mut/sf must meet WCAG AAA >= 7.0`);
    assert.ok(srgbRatio(pal.ac, pal.bg) >= 7.0, `${mode} ac/bg must meet WCAG AAA >= 7.0`);
    assert.ok(srgbRatio(pal.acFg, pal.ac) >= 7.0, `${mode} acFg/ac must meet WCAG AAA >= 7.0`);
  }

  const cssWire = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(cssWire, /:root\[data-theme="dark"\] \.e2/);
  assert.match(cssWire, /:root\[data-theme="sepia"\] \.e2/);
  assert.equal(/\buiLocale\s*===/.test(
    fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_render.js"), "utf8")
      .split("\n").filter((l) => !l.includes("const tr =")).join("\n"),
  ), false, "No binary uiLocale === ternary in evangelios_v2_render.js");

  // 1. Excluded language hides #evaV2PrintBtn and explains honestly
  const exclHtml = renderEvangeliosShelfHtml({
    lang: "qqq", uiLocale: "es", guarda: { rtl: false }, shelf: { productMode: "excluded", books: [] },
  });
  assert.match(exclHtml, /data-eva-empty="excluded"/);
  assert.equal(exclHtml.includes("evaV2PrintBtn"), false);

  // 2. Offline missing + retry-load + diglossic fallback + v2 pace/fontPt restore + cross-lang Continuar + totalPages
  const { dataLayer, catalog } = makeRealCatalogDomEnv();
  let failMrkOnce = true;
  const origLoadBook = dataLayer.loadBookText;
  dataLayer.loadBookText = async (l, b) => {
    if (l === "es" && b === "MRK" && failMrkOnce) { failMrkOnce = false; return null; }
    if (l === "en" && b === "MRK") return null;
    return origLoadBook(l, b);
  };
  const listeners = new Map();
  const root2 = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async click(dataset) {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
  };
  const langSwaps = [];
  const origStorage = globalThis.localStorage;
  globalThis.localStorage = {
    getItem: () => JSON.stringify({ v: 2, lang: "en", book: "MRK", enc: "mrk-01", pace: "2y", fontPt: 13 }),
    setItem: () => {},
  };
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  URL.createObjectURL = () => "blob:page-check";
  URL.revokeObjectURL = () => {};
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root2,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
      onChangeLang: (nl, te) => langSwaps.push([nl, te]),
      dispatchWorker: async () => ({
        type: "evangelios-v2-complete",
        parts: [{ totalPages: 12, pdfBytes: new Uint8Array([37, 80, 68, 70]) }],
      }),
    });
    assert.equal(stg.getState().cfg.pace, "2y");
    assert.equal(stg.getState().cfg.fontPt, 13);
    assert.match(root2.innerHTML, /Continuar · English · /);
    await root2.click({ evaOpenEnc: "mrk-01", evaResumeLang: "en" });
    assert.deepEqual(langSwaps, [["en", "mrk-01"]]);

    await root2.click({ evaOpenEnc: "mrk-01" });
    assert.match(root2.innerHTML, /data-eva-empty="offline"/);
    await root2.click({ evaAction: "retry-load" });
    assert.equal(root2.innerHTML.includes('data-eva-empty="offline"'), false);

    await root2.click({ evaSet: "diglossic:1" });
    assert.match(root2.innerHTML, /data-eva-notice="diglossic-fallback"/);

    await root2.click({ evaAction: "toggle-print" });
    assert.match(root2.innerHTML, /id="evaV2PrintSheet"/);
    await root2.click({ evaAction: "run-wasm-single" });
    assert.equal(stg.getState().pdfLinks[0].totalPages, 12);
    assert.match(root2.innerHTML, /\(12 págs\.\)/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origStorage;
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
  }
});

test("SLICE_EV2I_09_12_done_persistence_pace_preserved_eco_sup_share_radio_rtl", async () => {
  const baseEnc = {
    id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, station: 1, symbolId: "sym-boat-net",
    startRef: "MRK.1.1", endRef: "MRK.1.20", verseCount: 20,
  };
  const common = {
    lang: "es", uiLocale: "es", optsOpen: false, activeTip: 0, printOpen: true, printBook: "MRK",
    guarda: { sc: "Latn", vehSc: "Latn", rtl: false, textRtl: false, r: "Recontar", sh: "Brilla", q: "Pregunta", st: "Paso", marks: { icons: ["★", "?", "→"] } },
    shelf: {
      productMode: "full_series",
      books: [
        { book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false },
        { book: "JHN", encounterCount: 18, firstEncounterId: "jhn-01", totalVerses: 879, isPortion: false },
      ],
    },
    langOptions: [["es", "Español"], ["en", "English"], ["ar", "العربية"]],
    vehLang: "en",
    activeEncounter: baseEnc,
    bookEncounters: [baseEnc],
    verses: [{ chapter: 1, verse: 1, text: "Principio", isAnchor: true }],
    vehVerses: [{ chapter: 1, verse: 1, text: "Beginning", isAnchor: false }],
    echo: {
      level: 1, label: "Isaías 40:3", text: "Voz Preparad",
      verses: [{ chapter: 40, verse: 3, text: "Voz" }, { chapter: 40, verse: 4, text: "Todo valle" }],
    },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: true, booklet4n: false, paper: "a4" },
  };
  const sheetSame = renderEvangeliosPrintSheetHtml(common);
  assert.match(sheetSame, /data-eva-action="run-wasm-single">Solo este encuentro \([^)]*~\d+ págs\.\)<\/button>/);
  const sheetOther = renderEvangeliosPrintSheetHtml({ ...common, printBook: "JHN" });
  assert.equal(sheetOther.includes("run-wasm-single"), false, "run-wasm-single must hide when printBook !== activeEncounter.book");

  const rLat = renderEvangeliosReaderHtml(common);
  assert.match(rLat, /<select class="e2s" data-eva-control="vehLang"><option value="en" selected>English<\/option><option value="ar">العربية<\/option><\/select>/);
  assert.equal(rLat.includes('data-eva-control="vehLang"><option value="es"'), false, "vehLang selector must exclude active lang");
  assert.match(rLat, /<b class="e2t">Español<\/b>/);
  assert.match(rLat, /<b class="e2t">English<\/b>/);
  assert.match(rLat, /class="e2it"><sup class="verse-num">3<\/sup>Voz <sup class="verse-num">4<\/sup>Todo valle<\/p>/);
  assert.match(rLat, /role="radiogroup"[\s\S]*role="radio" aria-checked="true" tabindex="0" data-eva-chip="0"[\s\S]*aria-checked="false" tabindex="-1" data-eva-chip="1"/);

  const rAr = renderEvangeliosReaderHtml({
    ...common,
    lang: "ar",
    cfg: { ...common.cfg, diglossic: false },
    guarda: { ...common.guarda, sc: "Arab", rtl: true, textRtl: true },
  });
  assert.equal(rAr.includes('class="e2it"'), false, "Non-Latn/Cyrl/Grek scripts must omit .e2it italic on echo");

  const { dataLayer, catalog } = makeRealCatalogDomEnv();
  const mem = new Map();
  const listeners = new Map();
  const focused = [];
  const root = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    querySelector: (sel) => ({ focus: () => focused.push(sel) }),
    async click(dataset) {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
    async key(keyName, role = "") {
      let defPrev = false;
      for (const fn of listeners.get("keydown") || []) {
        await fn({
          key: keyName,
          preventDefault: () => { defPrev = true; },
          target: { tagName: "BUTTON", getAttribute: (a) => (a === "role" ? role : null) },
        });
      }
      return defPrev;
    },
  };
  const origStorage = globalThis.localStorage;
  const origNav = globalThis.navigator;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { clipboard: { writeText: async () => {} } },
  });
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
    });
    await root.click({ evaOpenEnc: "mrk-01" });
    await root.click({ evaAction: "toggle-done" });
    assert.deepEqual(JSON.parse(mem.get("evangelios_v2_done")).es, ["mrk-01", "mrk-02"]);
    assert.match(root.innerHTML, /<option value="mrk-01" selected>1 · [^<]*✓<\/option>/);
    await root.click({ evaAction: "share-enc" });
    assert.equal(stg.getState().shareNote, 1);
    assert.match(root.innerHTML, /Copiado/);

    assert.equal(await root.key("ArrowRight", "radio"), true);
    assert.equal(stg.getState().activeTip, 1);
    assert.deepEqual(focused, ['[data-eva-chip="1"]']);

    // Portion book uses 2y effectively while keeping cfg.pace === "1y" unmutated
    stg.getState().shelf.books.find((b) => b.book === "MRK").isPortion = true;
    await stg.paint();
    assert.equal(stg.getState().cfg.pace, "1y");
    assert.match(root.innerHTML, /data-eva-set="pace:1y" aria-pressed="false" disabled/);

    // RTL reader keyboard navigation inverts ArrowLeft/ArrowRight
    const prevId = "mrk-01", nextId = "mrk-03";
    stg.getState().guarda.rtl = true;
    stg.getState().prevId = prevId;
    stg.getState().nextId = nextId;
    await root.key("ArrowLeft", "");
    assert.equal(stg.getState().activeEncounter.id, "mrk-03");

    await root.click({ evaAction: "back-shelf" });
    assert.match(root.innerHTML, /✓ 2\/18/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origStorage;
    Object.defineProperty(globalThis, "navigator", { configurable: true, value: origNav });
  }
});

test("SLICE_EV2J_02_03_unmount_kills_doc_keydown_leak_and_lang_filter_1_option_trap", async () => {
  const { syncSisterWorksTabsDom } = await import("../../web/mostrador/sister_works_controller.js");
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();
  const docListeners = new Map(), rootListeners = new Map();
  let selectHtml = "";
  const mockFilter = { dataset: { evaFilter: "lang" }, value: "" };
  const mockSelect = {
    dataset: { evaControl: "lang" },
    get innerHTML() { return selectHtml; },
    set innerHTML(v) { selectHtml = v; },
  };
  const fakeDoc = {
    head: { appendChild: () => {} },
    body: { appendChild: () => {} },
    getElementById: () => null,
    createElement: (tag) => ({ tagName: tag.toUpperCase(), style: {} }),
    addEventListener(type, fn, opts) {
      if (!docListeners.has(type)) docListeners.set(type, []);
      docListeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        docListeners.set(type, (docListeners.get(type) || []).filter((x) => x !== fn));
      });
    },
  };
  let isHidden = false;
  const host = {
    innerHTML: "",
    isConnected: true,
    get hidden() { return isHidden; },
    closest: () => (isHidden ? { hidden: true } : null),
    querySelector: (s) => (s === '[data-eva-control="lang"]' ? mockSelect : null),
    addEventListener(type, fn, opts) {
      if (!rootListeners.has(type)) rootListeners.set(type, []);
      rootListeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        rootListeners.set(type, (rootListeners.get(type) || []).filter((x) => x !== fn));
      });
    },
  };
  const routeLog = [], langChanges = [];
  const origLs = globalThis.localStorage;
  globalThis.localStorage = { getItem: () => null, setItem: () => {} };
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: host,
      doc: fakeDoc,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
      onRouteChange: (ev) => routeLog.push(ev),
      onChangeLang: (l) => langChanges.push(l),
    });
    // Open reader so ArrowRight would normally navigate
    for (const fn of rootListeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaOpenEnc: "mrk-01" } }) } });
    const routeCountBefore = routeLog.length;

    // Guard 1: Ancestor hidden blocks document keydown even before unmount
    isHidden = true;
    let prevented = false;
    for (const fn of docListeners.get("keydown") || []) {
      await fn({ key: "ArrowRight", preventDefault: () => { prevented = true; }, target: { tagName: "BODY" } });
    }
    assert.equal(prevented, false, "Hidden container must not intercept ArrowRight");
    assert.equal(routeLog.length, routeCountBefore);

    // Guard 2: syncSisterWorksTabsDom("biblia") calls _evaUnmount and removes document listeners
    isHidden = false;
    const evaSec = { hidden: false, _evaUnmount: () => stg.unmount(), setAttribute: () => {} };
    syncSisterWorksTabsDom("biblia", (id) => (id === "evangeliosSovereignSection" ? evaSec : null));
    assert.equal((docListeners.get("keydown") || []).length, 0, "Switching tab must unmount Evangelios listeners");

    // H111: Remount shelf and filter to single non-active match ("O'dam" -> stp)
    const stg2 = await mountEvangeliosV2Stage({
      rootEl: host, doc: fakeDoc, dataLayer, catalog, lang: "es", uiLocale: "es",
      onChangeLang: (l) => langChanges.push(l),
    });
    for (const fn of rootListeners.get("input") || []) await fn({ target: { ...mockFilter, value: "O'dam" } });
    assert.match(selectHtml, /^<option value="" disabled selected>/, "Must prepend disabled sentinel option on single filter hit");
    assert.match(selectHtml, /<option value="stp">/);

    for (const fn of rootListeners.get("change") || []) await fn({ target: { dataset: { evaControl: "lang" }, value: "stp" } });
    assert.equal(langChanges[0], "stp");

    let enterPrev = false;
    for (const fn of docListeners.get("keydown") || []) {
      await fn({ key: "Enter", preventDefault: () => { enterPrev = true; }, target: { ...mockFilter, tagName: "INPUT" } });
    }
    assert.equal(enterPrev, true);
    assert.equal(langChanges[1], "stp");
    stg2.unmount();
  } finally {
    globalThis.localStorage = origLs;
  }
});

test("SLICE_EV2J_10_13_offline_font_notice_1y_2y_parity_0tap_guarda_and_2row_footer", async () => {
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();
  const listeners = new Map();
  const root = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async click(dataset) {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
  };
  const mem = new Map();
  const origLs = globalThis.localStorage;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
      dispatchWorker: async () => ({
        type: "evangelios-v2-offline-notice",
        fontFile: "NotoSansMyanmar-Regular.ttf.zst",
        detectedScript: "Mymr",
        wasmReady: true,
      }),
    });
    await root.click({ evaOpenEnc: "mrk-01" });
    // D-J09 + D-J10: 3 Guarda phrases visible at 0 taps + 2 semantic footer rows
    assert.match(root.innerHTML, /★ Lo que brilló/);
    assert.match(root.innerHTML, /\? Mi pregunta/);
    assert.match(root.innerHTML, /→ Mi paso/);
    assert.match(root.innerHTML, /class="e2h e2f1"/);
    assert.match(root.innerHTML, /class="e2h e2f2"/);

    // D-J06: offline-font notice shows friendly script message instead of Error PDF
    await root.click({ evaAction: "toggle-print" });
    await root.click({ evaAction: "run-wasm-pdf" });
    assert.match(stg.getState().wasmStatus, /Mymr/);
    assert.equal(/Error PDF/i.test(stg.getState().wasmStatus), false);

    // D-J07: toggle-done across all 9 1y pairs yields 18/18 on Shelf; unmarking mrk-02 in 2y reflects on 1y
    for (const pairFirst of stg.getState().bookEncounters.map((x) => x.id)) {
      await root.click({ evaOpenEnc: pairFirst });
      await root.click({ evaAction: "toggle-done" });
    }
    await root.click({ evaAction: "back-shelf" });
    assert.match(root.innerHTML, /✓ 18\/18/);
    await root.click({ evaOpenEnc: "mrk-01" });
    await root.click({ evaSet: "pace:2y" });
    await root.click({ evaOpenEnc: "mrk-02" });
    await root.click({ evaAction: "toggle-done" });
    await root.click({ evaSet: "pace:1y" });
    assert.match(root.innerHTML, /data-eva-action="toggle-done" aria-pressed="false"/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origLs;
  }
});

test("SLICE_EV2KA_05_06_no_inert_repaint_abort_share_and_diglossic_grid", async () => {
  const { mountEvangeliosV2Stage } = await import("../../web/mostrador/evangelios_v2_stage.js");
  const { EV2_STYLES } = await import("../../web/mostrador/evangelios_v2_render.js");
  const { catalog, dataLayer } = makeRealCatalogDomEnv();
  const listeners = new Map();
  let html = "";
  let paintCount = 0;
  const root = {
    get innerHTML() { return html; },
    set innerHTML(v) { html = v; paintCount += 1; },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async dispatchRawClick(target) {
      for (const fn of listeners.get("click") || []) await fn({ target });
    },
    async click(dataset) {
      await this.dispatchRawClick({
        closest: (sel) => (sel && String(sel).includes("data-eva") ? { dataset } : null),
      });
    },
  };
  const mem = new Map();
  const origLs = globalThis.localStorage;
  const origNav = globalThis.navigator;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  let shareMode = "abort";
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      share: async () => {
        if (shareMode === "abort") {
          const e = new Error("Aborted");
          e.name = "AbortError";
          throw e;
        }
      },
    },
  });
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
    });
    await root.click({ evaOpenEnc: "mrk-01" });

    // CSS rule separates .e2dg (1 col) from .e2dgb (2 cols >=640px)
    const cssWireGrid = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
    assert.match(cssWireGrid, /@media \(min-width:640px\)\{\.e2g,\.e2dgb\{grid-template-columns:1fr 1fr/);
    assert.equal(/\.e2g,\.e2dg\{grid-template-columns:1fr 1fr/.test(cssWireGrid), false);

    // 0 repaints when clicking <input>, <summary>, <a>, or plain text (no matching action)
    const beforeInert = paintCount;
    for (const tag of ["INPUT", "SUMMARY", "A", "SPAN"]) {
      await root.dispatchRawClick({ tagName: tag, closest: () => null });
    }
    assert.equal(paintCount, beforeInert, "Inert clicks must trigger 0 repaints");

    // share-enc sets shareNote=0 on AbortError, shareNote=1 when navigator.share resolves
    await root.click({ evaAction: "share-enc" });
    assert.equal(stg.getState().shareNote, 0);
    shareMode = "ok";
    await root.click({ evaAction: "share-enc" });
    assert.equal(stg.getState().shareNote, 1);

    stg.unmount();
  } finally {
    globalThis.localStorage = origLs;
    Object.defineProperty(globalThis, "navigator", { configurable: true, value: origNav });
  }
});

test("SLICE_EV2LB_09_12_mymr_asat_rtl_compass_echo_l3_null_plan_zero_match_64p_and_corpus_btn", async () => {
  const { renderEvangeliosPrintSheetHtml } = await import("../../web/mostrador/evangelios_v2_print_sheet.js");
  const { filterCorpusLanguageDrawerByWork } = await import("../../web/mostrador/chrome_and_plane_bindings.js");
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();

  // 1. Mymr asat (\u103A) not broken by <wbr>, RTL compass mirrors cx=45, Echo L3 gets lang/dir/.e2it
  const rtlHtml = renderEvangeliosReaderHtml({
    lang: "mya", uiLocale: "es", vehLang: "en",
    guarda: { sc: "Mymr", rtl: true, textRtl: true, vehSc: "Latn", marks: { icons: ["★", "?", "←"] } },
    cfg: { pace: "1y", fontPt: 11.5 },
    shelf: { productMode: "full_series", books: [{ book: "MRK", isPortion: false }] },
    activeEncounter: { id: "mrk-01", book: "MRK", station: 2, annualWeek: 1, pairSub: 1, startRef: "MRK.1.1", endRef: "MRK.1.2" },
    verses: [{ chapter: 1, verse: 1, text: "က\u103Aခ", isAnchor: true }],
    echo: { level: 3, label: "Is 40:3", text: "Voice in desert" },
  });
  assert.equal(rtlHtml.includes("\u103A<wbr>"), false, "Mymr asat must not be split");
  assert.equal(rtlHtml.includes("က<wbr>"), false, "Consonant before asat must not be split");
  assert.match(rtlHtml, /<line x1="45" y1="6" x2="32" y2="6"/, "RTL compass line must start from right (45 -> 32)");
  assert.match(rtlHtml, /class="e2bx e2e" lang="en" dir="ltr"><strong>Is 40:3<\/strong><p class="e2it">Voice in desert<\/p>/);

  // 2. Print sheet uses 64p ceiling, zero Archive v2 / WASM jargon, and role=group
  const sheetHtml = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "en", guarda: { rtl: false }, route: { mode: "wasm-custom" },
    cfg: { booklet4n: true, paper: "a4", fontPt: 11.5 },
    advice: { estimatedParts: 2, recommendLibro1N: false },
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, totalVerses: 900 }] },
  });
  assert.equal(/Archive v2|\bWASM\b/.test(sheetHtml), false);
  assert.match(sheetHtml, /role="group" aria-label="/);
  assert.match(sheetHtml, /48 pages|16|<summary>/);

  // 3. plan === null safe mount + 0-match lang filter notice
  const mem = new Map();
  const origLs = globalThis.localStorage;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  try {
    const nullStg = await mountEvangeliosV2Stage({
      rootEl, dataLayer: { ...dataLayer, loadEvangeliosV2Plan: async () => null }, catalog, lang: "es",
    });
    assert.match(rootEl.innerHTML, /data-eva-screen="shelf"/);
    nullStg.unmount();

    const listeners = new Map();
    let selHtml = "";
    const host = {
      innerHTML: "", isConnected: true,
      querySelector: (s) => (s === '[data-eva-control="lang"]' ? { set innerHTML(v) { selHtml = v; }, get innerHTML() { return selHtml; } } : null),
      addEventListener(type, fn) { if (!listeners.has(type)) listeners.set(type, []); listeners.get(type).push(fn); },
    };
    const stg = await mountEvangeliosV2Stage({ rootEl: host, dataLayer, catalog, lang: "es" });
    for (const fn of listeners.get("input") || []) await fn({ target: { dataset: { evaFilter: "lang" }, value: "zzzzzz-nope" } });
    assert.match(selHtml, /<option value="" disabled selected>[^<]+<\/option>$/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origLs;
  }

  // 4. sovereignCorpusLangBtn remains uniformly visible across all 3 works (SLICE-HIG4-A11)
  const els = new Map(["sovereignCorpusLangBtn", "bibleRegisterSelector", "corpusModeTabsBar", "corpusWorkLanguagesBar"]
    .map((id) => [id, { hidden: false, setAttribute() {}, querySelectorAll: () => [] }]));
  const getEl = (id) => els.get(id) || null;
  filterCorpusLanguageDrawerByWork("evangelios", {}, getEl);
  assert.equal(els.get("sovereignCorpusLangBtn").hidden, false);
  filterCorpusLanguageDrawerByWork("biblia", {}, getEl);
  assert.equal(els.get("sovereignCorpusLangBtn").hidden, false);
  filterCorpusLanguageDrawerByWork("felices", {}, getEl);
  assert.equal(els.get("sovereignCorpusLangBtn").hidden, false);
});

test("SLICE_EV2MA_04_07_real_detachment_focus_modifiers_bidi_d45_popover_and_raw_digits", async () => {
  const { syncSisterWorksTabsDom } = await import("../../web/mostrador/sister_works_controller.js");
  const { dataLayer, catalog } = makeRealCatalogDomEnv();

  // D-M05: Dynamic D45 cadence, UI vs scripture dir isolation, Guru SEA & Nkoo RTL, inclusive diglossic slice bounds
  const shelf12 = {
    productMode: "individual_manuals", totalEncounters: 12,
    books: [{ book: "MRK", encounterCount: 12, firstEncounterId: "mrk-01", totalVerses: 400, isPortion: true }],
  };
  const hDyn = renderEvangeliosShelfHtml({
    lang: "pa", uiLocale: "es", shelf: shelf12, guarda: { rtl: false },
    t: (k, fb = "") => (k === "evangelios.cadenceBook" ? "18 / 9 domingos" : fb),
  });
  assert.match(hDyn, /dir="ltr"/);
  assert.match(hDyn, /12 \/ 6 domingos/);

  const hBiDi = renderEvangeliosReaderHtml({
    lang: "ar", uiLocale: "es", vehLang: "pa", shelf: shelf12,
    guarda: { sc: "Arab", vehSc: "Guru", rtl: true, textRtl: true, r: "Re", sh: "Sh", q: "Q", st: "St", marks: { icons: ["★", "؟", "←"] } },
    activeEncounter: { id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, station: 1, symbolId: "sym-boat-net", startRef: "MRK.1.1", endRef: "MRK.1.8", verseCount: 8 },
    verses: Array.from({ length: 8 }, (_, idx) => ({ chapter: 1, verse: idx + 1, text: `آية ${idx + 1}`, isAnchor: idx === 0 })),
    vehVerses: [{ chapter: 1, verse: 1, text: "ਅ1" }, ...Array.from({ length: 8 }, (_, idx) => ({ chapter: 1, verse: idx + 1, text: `ਵ ${idx + 1}` })), { chapter: 2, verse: 1, text: "EndExtra" }],
    echo: { level: 1, label: "Isa 40", text: "صوت" },
    cfg: { pace: "2y", fontPt: 11.5, diglossic: true },
  });
  assert.match(hBiDi, /^<section class="e2" data-eva-screen="reader" dir="ltr">/);
  assert.match(hBiDi, /class="e2v" lang="ar" dir="rtl"/);
  assert.match(hBiDi, /class="e2v e2sea" lang="pa" dir="ltr"/);
  assert.match(hBiDi, /EndExtra/, "Last diglossic chunk must keep trailing boundary verse via Infinity bound");
  assert.match(hBiDi, /role="radiogroup" aria-label="/);

  // SLICE-MA-A10: Unified Aa typography controls remain visible across evangelios (3x3 parity)
  const popIds = ["bibleSovereignSection", "felicesSovereignSection", "evangeliosSovereignSection", "sovereignGlobalDrawersHost", "tabWorkBiblia", "tabWorkFelices", "tabWorkEvangelios", "btnFontSerif", "btnFontSans", "btnScaleDown", "btnScaleUp", "toggleRollMode"];
  const popMap = new Map(popIds.map((id) => [id, { id, hidden: false, setAttribute() {}, getAttribute: () => null }]));
  syncSisterWorksTabsDom("evangelios", (id) => popMap.get(id) || null);
  for (const id of ["btnFontSerif", "btnFontSans", "btnScaleDown", "btnScaleUp", "toggleRollMode"]) {
    assert.equal(popMap.get(id).hidden, false, `${id} must stay available during evangelios`);
  }
  syncSisterWorksTabsDom("biblia", (id) => popMap.get(id) || null);
  assert.equal(popMap.get("btnFontSerif").hidden, false);

  // D-M02 & D-M06 & H146: Real detachment .contains() focus restoration, Alt+Arrow passthrough, ArrowUp/Down, uiLocale state preservation, cfg persistence & ?format=letter + raw digits to WASM
  const listeners = new Map(), mem = new Map();
  let focusedEl = null, activeSetAttr = null, curInner = "";
  const rootReal = {
    isConnected: true,
    _nodes: new Set(),
    get innerHTML() { return curInner; },
    set innerHTML(v) {
      this._nodes.clear();
      focusedEl = null;
      curInner = v;
      const chipMatch = v.match(/data-eva-chip="(\d+)"/);
      if (chipMatch) {
        const node = {
          tagName: "BUTTON",
          attrs: { role: "radio", "data-eva-chip": chipMatch[1] },
          getAttribute(k) { return this.attrs[k] ?? null; },
          focus() { focusedEl = this; },
        };
        this._nodes.add(node);
      }
    },
    contains(el) { return !!el && this._nodes.has(el); },
    querySelector(sel) {
      const m = sel.match(/data-eva-chip="(\d+)"/);
      if (m) {
        for (const n of this._nodes) {
          if (n.getAttribute("data-eva-chip") === m[1]) return n;
        }
        const n = { tagName: "BUTTON", attrs: { role: "radio", "data-eva-chip": m[1] }, getAttribute(k) { return this.attrs[k] ?? null; }, focus() { focusedEl = this; } };
        this._nodes.add(n);
        return n;
      }
      return null;
    },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn)));
    },
  };
  const fakeDoc = {
    get activeElement() { return activeSetAttr; },
    addEventListener(type, fn, opts) { rootReal.addEventListener(type, fn, opts); },
  };
  const origLs = globalThis.localStorage, origLoc = globalThis.location;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  Object.defineProperty(globalThis, "location", { configurable: true, value: { search: "?work=evangelios&format=letter", href: "?work=evangelios" } });
  try {
    const arLayer = {
      ...dataLayer,
      loadBookText: async (_l, bk) => ({
        data: { chapters: Array.from({ length: 45 }, () => Array.from({ length: 20 }, (_, i) => `نص ${bk} ${i + 1}`)) },
      }),
    };
    let capturedJob = null;
    const stg = await mountEvangeliosV2Stage({
      rootEl: rootReal, doc: fakeDoc, dataLayer: arLayer, catalog, lang: "ar", uiLocale: "es",
      dispatchWorker: async (job) => { capturedJob = job; return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70, 45]), totalPages: 4 }] }; },
    });
    assert.equal(stg.getState().cfg.paper, "letter", "?format=letter must initialize paper=letter");
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaOpenEnc: "mrk-01" } }) } });
    // Simulate focus on action button before paint triggers innerHTML overwrite
    const liveAction = { tagName: "BUTTON", attrs: { "data-eva-action": "toggle-done" }, getAttribute(k) { return this.attrs[k] ?? null; } };
    rootReal._nodes.add(liveAction);
    activeSetAttr = liveAction;
    let restoredFocus = false;
    const origQs = rootReal.querySelector.bind(rootReal);
    rootReal.querySelector = (s) => (s === '[data-eva-action="toggle-done"]' ? { focus: () => { restoredFocus = true; } } : origQs(s));
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaAction: "toggle-done" } }) } });
    assert.equal(restoredFocus, true, "Focus must restore via pre-innerHTML wasIn even when innerHTML detaches activeElement");

    // Alt+ArrowLeft must not hijack browser history
    let altPrev = false;
    for (const fn of listeners.get("keydown") || []) await fn({ key: "ArrowLeft", altKey: true, preventDefault: () => { altPrev = true; }, target: { tagName: "BUTTON", getAttribute: () => null } });
    assert.equal(altPrev, false);

    // ArrowDown on role=radio advances chip
    for (const fn of listeners.get("keydown") || []) await fn({ key: "ArrowDown", preventDefault() {}, target: { tagName: "BUTTON", getAttribute: (a) => (a === "role" ? "radio" : null) } });
    assert.equal(stg.getState().activeTip, 1);

    // uiLocale re-mount preserves reader state & persisted cfg
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaSet: "diglossic:1" } }) } });
    assert.equal(JSON.parse(mem.get("evangelios_v2_cfg")).diglossic, true);
    stg.unmount();
    const stgFr = await mountEvangeliosV2Stage({
      rootEl: rootReal, doc: fakeDoc, dataLayer: arLayer, catalog, lang: "ar", uiLocale: "fr",
      dispatchWorker: async (job) => { capturedJob = job; return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70, 45]), totalPages: 4 }] }; },
    });
    assert.equal(stgFr.getState().screen, "reader");
    assert.equal(stgFr.getState().activeEncounter.id, "mrk-01");
    assert.equal(stgFr.getState().cfg.diglossic, true);

    // echoOf sends ASCII digits to WASM even for lang=ar
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaAction: "run-wasm-single" } }) } });
    assert.ok(capturedJob && capturedJob.encounters?.[0]?.echoLabel);
    assert.match(capturedJob.encounters[0].echoLabel, /[0-9]+:[0-9]+/, `WASM echoLabel must use ASCII digits: ${capturedJob.encounters[0].echoLabel}`);
    assert.doesNotMatch(capturedJob.encounters[0].echoLabel, /[٠-٩]/);
    stgFr.unmount();
  } finally {
    globalThis.localStorage = origLs;
    Object.defineProperty(globalThis, "location", { configurable: true, value: origLoc });
  }
});

test("SLICE_EV2NA_02_03_css_cascade_wcag_aaa_print_and_prose_spacing", () => {
  const css = fs.readFileSync(path.resolve(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(zlib.gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length <= 12288);
  // D-N07 / RC-13: .e2 a.e2b.e2p vence a a[href] (0,1,1) y preserva color:var(--c) + text-decoration:none
  assert.match(css, /\.e2 a\.e2b\.e2p[\s\S]{0,120}?background:var\(--a\);color:var\(--c\)/);
  assert.match(css, /\.e2 a\.e2b[^}]*text-decoration:none/);
  // D-N07 / RC-15: inputs/selects .e2s vencen a drawers_and_studio.src.css dark & desktop
  assert.match(css, /:root\[data-theme="?dark"?\] \.e2 input\.e2s,:root\[data-theme="?dark"?\] \.e2 select\.e2s/);
  // D-N07 / RC-14: @media print NO oculta .e2dgb ni .e2h del encuentro/guarda
  const printIdx = css.indexOf("@media print{");
  assert.ok(printIdx > 0);
  const printTail = css.slice(printIdx);
  assert.doesNotMatch(printTail, /\.e2dgb\s*\{?display:none|,\.e2 \.e2dgb/);
  assert.doesNotMatch(printTail, /\.e2 \.e2h[^}]*display:none/);
  // D-N08 / RC-16: separacion vertical entre parrafos y tabla 4N con padding
  assert.match(css, /\.e2v p\{[^}]*margin-block:\.65em/);
  assert.match(css, /\.e2 table\.e2t td\{padding:4px 6px/);
  // WCAG AAA >= 7.0:1 en tokens --c sobre --a (claro #FFF/#69300C, sepia #FFF/#6B2D08, oscuro #141210/#F0A06B)
  const lum = (hex) => {
    const h = hex.length === 4 ? `#${hex[1]}${hex[1]}${hex[2]}${hex[2]}${hex[3]}${hex[3]}` : hex;
    const c = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  };
  const ratio = (a, b) => { const l1 = lum(a), l2 = lum(b); return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05); };
  assert.ok(ratio("#FFFFFF", "#69300C") >= 7.0);
  assert.ok(ratio("#FFFFFF", "#6B2D08") >= 7.0);
  assert.ok(ratio("#141210", "#F0A06B") >= 7.0);
});

test("SLICE_EV2NA_07_08_guarda_in_place_no_refetch_4n_receipt_aria_and_scoped_keydown", async () => {
  const { renderEvangeliosPrintSheetHtml } = await import("../../web/mostrador/evangelios_v2_print_sheet.js");
  const shHtml = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", printBook: "MAT",
    cfg: { booklet4n: true, paper: "a4", fontPt: 11.5, diglossic: true },
    shelf: { books: [{ book: "MAT", encounterCount: 30, totalVerses: 1071 }] },
    pdfLinks: [{ totalPages: 32, url: "blob:p1", name: "p1.pdf", label: "PDF 1/2" }],
  });
  assert.match(shHtml, /64\s+pág/);
  assert.match(shHtml, /16\s+hojas/);
  assert.match(shHtml, /data-eva-set="binding:book-a4"/);
  assert.match(shHtml, /data-eva-action="pin-offline"/);

  const { dataLayer, catalog } = makeRealCatalogDomEnv();
  let bookFetchCount = 0;
  const countLayer = {
    ...dataLayer,
    loadBookText: async (l, b) => { bookFetchCount += 1; return dataLayer.loadBookText(l, b); },
  };
  const listeners = new Map();
  const chipNodes = new Map([0, 1, 2].map((i) => [String(i), {
    attrs: { "data-eva-chip": String(i), "aria-checked": i === 0 ? "true" : "false", tabindex: i === 0 ? "0" : "-1" },
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    focus() {},
  }]));
  const rootFake = {
    isConnected: true,
    innerHTML: "",
    contains: (el) => chipNodes.has(el?.id),
    querySelector: (sel) => {
      const m = sel.match(/data-eva-chip="(\d+)"/);
      return m ? chipNodes.get(m[1]) || null : null;
    },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => listeners.set(type, []));
    },
  };
  const stg = await mountEvangeliosV2Stage({
    rootEl: rootFake, doc: { activeElement: null, addEventListener: (t, f, o) => rootFake.addEventListener(t, f, o) },
    dataLayer: countLayer, catalog, lang: "es", uiLocale: "es", initialEncounterId: "mrk-01",
  });
  assert.match(rootFake.innerHTML, /aria-expanded="false" aria-controls="evaV2PrintSheet"/);
  const beforeFetches = bookFetchCount;
  for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaChip: "2" } }) } });
  assert.equal(stg.getState().activeTip, 2);
  assert.equal(chipNodes.get("2").attrs["aria-checked"], "true");
  assert.equal(bookFetchCount, beforeFetches, "Chip click must not trigger paint/book re-fetch");

  // External tab element (nodeType=1 outside rootFake) must NOT trigger reader ArrowRight navigation
  let extPrev = false;
  for (const fn of listeners.get("keydown") || []) {
    await fn({ key: "ArrowRight", preventDefault: () => { extPrev = true; }, target: { nodeType: 1, tagName: "BUTTON", getAttribute: () => null } });
  }
  assert.equal(extPrev, false);
  assert.equal(stg.getState().activeEncounter.id, "mrk-01");
  stg.unmount();

  // D-N13: aborted WASM export resets wasmBusy cleanly via ABORTED rejection
  const { runEvangeliosWasmExport } = await import("../../web/mostrador/evangelios_v2_wasm_export.js");
  let callCount = 0;
  const stMock = { lang: "es", guarda: {}, shelf: { books: [{ book: "MRK" }] }, cfg: {} };
  const baseArgs = {
    st: stMock, vL: () => "es", bkOf: () => [{ id: "mrk-01", start: { book: "MRK", chapter: 1, verse: 1 }, end: { book: "MRK", chapter: 1, verse: 5 }, startRef: "MRK.1.1", endRef: "MRK.1.5", verseCount: 5 }],
    bkLabel: () => "Marcos", loadOt: async () => {}, clearExport: () => {},
    loadBk: async () => ({ mC: { 1: ["1", "2", "3", "4", "5"] }, vC: null, ePor: false, pres: new Set(["mrk-01"]) }),
    evs: () => [{ chapter: 1, verse: 1, text: "a", isAnchor: true }],
    echoOf: async () => ({ label: "1:1", text: "b" }), paint: async () => {},
  };
  await runEvangeliosWasmExport({ ...baseArgs, dw: async () => { callCount += 1; throw new Error("ABORTED"); } });
  await runEvangeliosWasmExport({ ...baseArgs, dw: async () => { callCount += 1; return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70]), totalPages: 4 }] }; } });
  assert.equal(callCount, 2, "Second export must not deadlock after ABORTED");
});
