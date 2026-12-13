// Zero-Mock E2E test against REAL JSONs (web/data/*), REAL .ekpack containers (es, abc, nay), and REAL WASM Worker.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test, { beforeEach } from "node:test";
import { fileURLToPath } from "node:url";

import { createDataLayer } from "../../web/mostrador/data_layer.js";
import { mountEvangeliosV2Stage } from "../../web/mostrador/evangelios_v2_stage.js";
import { syncSisterWorksTabsDom } from "../../web/mostrador/sister_works_controller.js";
import { resetWorkerCachesForTest, runEvangeliosV2WorkerJob } from "../../web/mostrador/tanda_print_worker.js";
import { parseInitialRouteAndLocale, serializeMostradorRouteQuery } from "../../web/mostrador/url_route_lens.js";

beforeEach(() => resetWorkerCachesForTest());

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");
const FONT_PATH = path.join(REPO_ROOT, "assets/fonts/CharisSIL-Regular.ttf");
const WASM_PATH = path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm");

function createRealDiskLayer(bookTextReads) {
  const resolveDisk = (rel) => {
    const clean = String(rel || "").replace(/^\/+/, "");
    if (clean.startsWith("packs/")) {
      const p = path.join(REPO_ROOT, clean);
      if (fs.existsSync(p)) return p;
    }
    return path.join(WEB_DIR, clean);
  };
  const source = {
    async getJson(rel) {
      const p = resolveDisk(rel);
      return fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
    },
    async getBytes(rel) {
      const p = resolveDisk(rel);
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
    async getRangeBytes(rel, startByte, endByteInclusive) {
      const p = resolveDisk(rel);
      if (!fs.existsSync(p)) return null;
      const fd = fs.openSync(p, "r");
      try {
        const size = fs.fstatSync(fd).size;
        if (size === 0 || startByte >= size) return null;
        const len = Math.min(size - 1, endByteInclusive) - startByte + 1;
        const buf = Buffer.allocUnsafe(len);
        fs.readSync(fd, buf, 0, len, startByte);
        return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength);
      } finally {
        fs.closeSync(fd);
      }
    },
    async getText(rel) {
      const p = resolveDisk(rel);
      return fs.existsSync(p) ? fs.readFileSync(p, "utf8") : "";
    },
  };
  const baseLayer = createDataLayer({ source });
  return {
    ...baseLayer,
    async loadBookText(lang, book) {
      bookTextReads.push(`${lang}:${book}`);
      return baseLayer.loadBookText(lang, book);
    },
  };
}

function makeInteractiveDomRoot() {
  const listeners = new Map();
  return {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async clickDataset(dataset) {
      for (const fn of listeners.get("click") || []) {
        await fn({ target: { closest: () => ({ dataset }) } });
      }
    },
  };
}

test("SLICE_EV2E_12_zero_mock_real_ekpack_es_abc_nay_weekly_merge_and_real_wasm_pdf", async () => {
  const catalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/offline_packs_catalog.json"), "utf8"));
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const fontBytes = new Uint8Array(fs.readFileSync(FONT_PATH));

  // 1. es Shelf Zero-Fetch -> 0 .ekpack reads on mount
  const esReads = [];
  const esRoot = makeInteractiveDomRoot();
  const esStage = await mountEvangeliosV2Stage({
    rootEl: esRoot,
    dataLayer: createRealDiskLayer(esReads),
    lang: "es",
    uiLocale: "es",
    catalog,
  });
  assert.equal(esReads.length, 0, "Shelf MUST NOT fetch any .ekpack books before opening Reader/Print");
  assert.equal(esStage.getState().shelf.books.length, 4);
  assert.equal(/object Promise|undefined|\bErr\b/.test(esRoot.innerHTML), false);
  esStage.unmount();

  // 2. es Reader con initialWeek="s20" + fusión 1y + Worker WASM real
  const wkReads = [];
  const wkRoot = makeInteractiveDomRoot();
  const realWorkerDispatch = (payload) => runEvangeliosV2WorkerJob({ ...payload, wasmBytes, fontBytes });
  const wkStage = await mountEvangeliosV2Stage({
    rootEl: wkRoot,
    dataLayer: createRealDiskLayer(wkReads),
    dispatchWorker: realWorkerDispatch,
    lang: "es",
    uiLocale: "es",
    initialWeek: "s20",
    catalog,
  });
  const stWk = wkStage.getState();
  assert.equal(stWk.screen, "reader");
  assert.equal(stWk.activeEncounter.annualWeek, 20, "initialWeek=s20 must open week 20, not mrk-01");
  assert.notEqual(stWk.activeEncounter.id, "mrk-01");
  assert.ok(stWk.bookEncounters.length <= 52, "1y pace merges 104 encounters into 52 weekly pairs");
  assert.equal(wkRoot.innerHTML.includes("[object Promise]"), false, "No unresolved Promise in Echo");
  assert.equal(/\b(?:undefined|Err|ISA\.|MRK\.|MAT\.|LUK\.|JHN\.)\b/.test(wkRoot.innerHTML), false, "Zero leaks/raw OSIS in Reader DOM");
  assert.equal((wkRoot.innerHTML.match(/<circle\b/g) || []).length, 4, "Exactly 4 station dots in compass SVG rail");

  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const blobs = [];
  URL.createObjectURL = (b) => { blobs.push(b); return `blob:e2e-${blobs.length}`; };
  URL.revokeObjectURL = () => {};
  try {
    await wkRoot.clickDataset({ evaAction: "run-wasm-single" });
    assert.equal(wkStage.getState().wasmStatus, "1 PDF", `Worker export must succeed cleanly, got: ${wkStage.getState().wasmStatus}`);
    assert.equal(blobs.length, 1);
    const pdfHead = Buffer.from(await blobs[0].arrayBuffer()).subarray(0, 5).toString("latin1");
    assert.equal(pdfHead, "%PDF-", "Exported blob from real WASM must start with %PDF-");
  } finally {
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
    wkStage.unmount();
  }

  // 3. abc (1 solo Evangelio completo: MRK) y nay (porción < 85% sin week-pairing)
  const abcReads = [], abcRoot = makeInteractiveDomRoot();
  const abcStage = await mountEvangeliosV2Stage({ rootEl: abcRoot, dataLayer: createRealDiskLayer(abcReads), lang: "abc", catalog });
  assert.equal(abcReads.length, 0);
  assert.deepEqual(abcStage.getState().shelf.books.map((b) => b.book), ["MRK"]);
  assert.equal(abcStage.getState().shelf.books[0].isPortion, false);
  abcStage.unmount();

  const nayReads = [], nayRoot = makeInteractiveDomRoot();
  const nayStage = await mountEvangeliosV2Stage({ rootEl: nayRoot, dataLayer: createRealDiskLayer(nayReads), lang: "nay", catalog });
  assert.equal(nayReads.length, 0);
  assert.deepEqual(nayStage.getState().shelf.books.map((b) => b.book), ["MAT", "JHN"]);
  assert.ok(nayStage.getState().shelf.books.every((b) => b.isPortion === true));
  assert.match(nayRoot.innerHTML, /Porción|Portion/);
  nayStage.unmount();
});

test("SLICE_EV2F_16_assembled_portal_flow_shelf_first_nay_5_mrk_18_and_rtl_pdfs", async () => {
  const catalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/offline_packs_catalog.json"), "utf8"));
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const latinBytes = new Uint8Array(fs.readFileSync(FONT_PATH));
  const arabBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const hebrBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "assets/fonts/NotoSansHebrew-Regular.ttf")));

  // 1. Portal assembly: ?work=evangelios -> Shelf first, #evaV2Symbols loaded, #sovereignGlobalDrawersHost hidden
  const route = parseInitialRouteAndLocale({ search: "?work=evangelios", defaultUi: "es", defaultLang: "es" });
  assert.equal(route.work, "evangelios");
  assert.equal(route.week, null);
  assert.ok(!route.encounterId);
  assert.equal(serializeMostradorRouteQuery({ activeWork: "evangelios", lang: "es", uiLocale: "es", evangeliosWeekId: "" }).includes("week="), false);

  const domById = new Map();
  const makeNode = (tag) => ({
    tagName: tag.toUpperCase(),
    id: "",
    hidden: false,
    attrs: {},
    children: [],
    setAttribute(k, v) { this.attrs[k] = String(v); },
    appendChild(c) { this.children.push(c); if (c.id) domById.set(c.id, c); return c; },
  });
  for (const id of ["tabWorkBiblia", "tabWorkFelices", "tabWorkEvangelios", "bibleSovereignSection", "felicesSovereignSection", "evangeliosSovereignSection", "sovereignGlobalDrawersHost", "bibleEasyDrawer"]) {
    const n = makeNode("div"); n.id = id; domById.set(id, n);
  }
  syncSisterWorksTabsDom("evangelios", (id) => domById.get(id) || null);
  assert.equal(domById.get("sovereignGlobalDrawersHost").hidden, false, "Unified contextual drawers remain accessible on ?work=evangelios (SLICE-MA-A10)");

  const fakeDoc = {
    head: makeNode("head"),
    body: makeNode("body"),
    getElementById: (id) => domById.get(id) || null,
    createElement: (tag) => makeNode(tag),
  };
  const portalRoot = makeInteractiveDomRoot();
  const capturedPayloads = [];
  const portalStage = await mountEvangeliosV2Stage({
    rootEl: portalRoot,
    doc: fakeDoc,
    dataLayer: createRealDiskLayer([]),
    dispatchWorker: async (payload) => {
      capturedPayloads.push(payload);
      return runEvangeliosV2WorkerJob({ ...payload, wasmBytes, fontBytes: latinBytes, fallbackLatinBytes: latinBytes });
    },
    lang: "es",
    uiLocale: "es",
    initialEncounterId: route.encounterId,
    initialWeek: route.week || "",
    catalog,
  });
  assert.equal(portalStage.getState().screen, "shelf");
  assert.match(portalRoot.innerHTML, /data-eva-screen="shelf"/);
  const mostCss = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(mostCss.includes(".e2{"), "web/mostrador.css must contain bundled .e2 rules");
  assert.equal(domById.get("evaV2Style"), undefined, "#evaV2Style inline injection must stay removed");
  assert.match(domById.get("evaV2Symbols")?.innerHTML || "", /<svg[\s\S]*<defs>/, "#evaV2Symbols must mount on Shelf");

  // 2. es MRK 1y merged screen (9 slots) vs full WASM manual export (18 unmerged) + single merged slot
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const blobs = [];
  URL.createObjectURL = (b) => { blobs.push(b); return `blob:f-${blobs.length}`; };
  URL.revokeObjectURL = () => {};
  try {
    await portalRoot.clickDataset({ evaOpenEnc: "mrk-01" });
    assert.equal(portalStage.getState().screen, "reader");
    assert.equal(portalStage.getState().bookEncounters.length, 9, "MRK 1y Reader must merge 18 into 9 pairs");
    await portalRoot.clickDataset({ evaAction: "toggle-print" });
    await portalRoot.clickDataset({ evaAction: "run-wasm-pdf" });
    assert.equal(capturedPayloads.at(-1).encounters.length, 18, "Full MRK WASM export must keep all 18 encounters");
    assert.equal(portalStage.getState().wasmStatus, "1 PDF");
    assert.equal(Buffer.from(await blobs.at(-1).arrayBuffer()).subarray(0, 5).toString("latin1"), "%PDF-");

    await portalRoot.clickDataset({ evaAction: "run-wasm-single" });
    assert.equal(capturedPayloads.at(-1).encounters.length, 2, "Single encounter on 1y merged slot must export the 2 visible encounters");
    assert.equal(Buffer.from(await blobs.at(-1).arrayBuffer()).subarray(0, 5).toString("latin1"), "%PDF-");
  } finally {
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
    portalStage.unmount();
  }

  // 3. nay real .ekpack portion renders 5 non-empty JHN encounters (no MRK)
  const nayRoot = makeInteractiveDomRoot();
  const nayStage = await mountEvangeliosV2Stage({ rootEl: nayRoot, dataLayer: createRealDiskLayer([]), lang: "nay", uiLocale: "es", catalog });
  await nayRoot.clickDataset({ evaOpenEnc: "jhn-01" });
  assert.equal(nayStage.getState().shelf.books.some((b) => b.book === "MRK"), false);
  assert.equal(nayStage.getState().bookEncounters.length, 5, "nay JHN portion must show strictly 5 real non-empty encounters");
  nayStage.unmount();

  // 4. RTL & zh-Hans mixed guarda WASM export (ar, ydd, uig)
  for (const cfgCase of [
    { lang: "ar", sc: "Arab", fBytes: arabBytes, rtl: true, textRtl: true, gTxt: "أعد القصة", vTxt: "فِي الْبَدْءِ" },
    { lang: "ydd", sc: "Hebr", fBytes: hebrBytes, rtl: true, textRtl: false, gTxt: "Retell", vTxt: "דער אנהייב" },
    { lang: "uig", sc: "Arab", fBytes: arabBytes, rtl: true, textRtl: false, gTxt: "重述 分享", vTxt: "بېشىدا" },
  ]) {
    const out = await runEvangeliosV2WorkerJob({
      type: "RENDER_EVANGELIOS_V2",
      langCode: cfgCase.lang,
      vehicularLangCode: cfgCase.lang === "uig" ? "zh-Hans" : "en",
      bookCode: "MRK",
      bookTitle: cfgCase.lang,
      script: cfgCase.sc,
      marksMode: cfgCase.sc === "Arab" ? "arab_rtl" : "hebr_rtl",
      editionId: 17,
      wasmBytes,
      fontBytes: cfgCase.fBytes,
      fallbackLatinBytes: latinBytes,
      guarda: {
        marks: cfgCase.sc === "Arab" ? ["★", "؟", "←"] : ["★", "?", "←"],
        retell: cfgCase.gTxt,
        shine: cfgCase.gTxt,
        question: cfgCase.gTxt,
        step: cfgCase.gTxt,
        isRtl: cfgCase.rtl,
        textIsRtl: cfgCase.textRtl,
      },
      encounters: [{
        id: "mrk-01", book: "MRK", encounterInBook: 1, station: 1, annualWeek: 1, annualPrimary: true,
        symbolId: "sym-boat-net", rangeLabel: "1:1", echoLabel: "1:1", echoText: cfgCase.vTxt,
        verses: [{ chapter: 1, verse: 1, text: cfgCase.vTxt, isAnchor: true }],
      }],
    });
    assert.equal(out.type, "evangelios-v2-complete", `${cfgCase.lang} worker export failed`);
    assert.ok(out.parts.length >= 1);
    assert.equal(Buffer.from(out.parts[0].pdfBytes).subarray(0, 5).toString("latin1"), "%PDF-");
  }
});

test("SLICE_EV2G_14_zero_mock_portal_e2e_all_seven_fixes_24_locales_and_fonts", async () => {
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const latinBytes = new Uint8Array(fs.readFileSync(FONT_PATH));
  const arabBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const mfDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/fonts_zst_manifest.json"), "utf8"));
  const mfCharis = mfDoc.fonts.find((f) => f.file === "CharisSIL-Regular.ttf");
  assert.ok(mfCharis?.rawSha256, "fonts_zst_manifest.json must contain CharisSIL-Regular.ttf rawSha256");

  // 1. CSS encapsulation: 0 unprefixed global selectors in styles/evangelios_v2.src.css
  const ev2Css = fs.readFileSync(path.join(REPO_ROOT, "styles/evangelios_v2.src.css"), "utf8")
    .replace(/^\s*@layer\s+components\s*\{/, "")
    .replace(/\}\s*$/, "");
  for (const rule of ev2Css.split("}")) {
    const clean = rule.trim();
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
        `Leaked global CSS selector: ${s}`,
      );
    }
  }

  // 2. Real autonyms via loadOfflinePacksCatalog (when caller passes catalog: null), focus-preserving input filter,
  //    French localization from web/i18n/fr.json, Continuar pill from localStorage, 1..9 sequential selector,
  //    onRouteChange URL roundtrip, diglossic blocks ar+es, batcher {}, Blob cleanup & Ver PDF
  const frDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/fr.json"), "utf8"));
  const arDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/ar.json"), "utf8"));
  const reads = [];
  const baseLayer = createRealDiskLayer(reads);
  const batchedCalls = [];
  const diskWithBatch = {
    ...baseLayer,
    async loadEvangeliosManualBooksBatched(lang, books, conc) {
      batchedCalls.push({ lang, books, conc });
      const out = {};
      for (const b of books) out[b] = await baseLayer.loadBookText(lang, b);
      return out;
    },
  };
  const listeners = new Map();
  let htmlWrites = 0, htmlBuf = "";
  const mockLangSelect = { innerHTML: "" };
  const liveRoot = {
    get innerHTML() { return htmlBuf; },
    set innerHTML(v) { htmlWrites += 1; htmlBuf = v; },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    querySelector: (sel) => (sel === '[data-eva-control="lang"]' ? mockLangSelect : null),
    clickDataset: async (dataset) => {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
  };

  const routeHistory = [];
  const memStorage = new Map([["evangelios_v2_last", JSON.stringify({ lang: "es", book: "MRK", enc: "mrk-01" })]]);
  const origStorage = globalThis.localStorage;
  const origNav = globalThis.navigator;
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const createdUrls = [], revokedUrls = [];
  globalThis.localStorage = {
    getItem: (k) => memStorage.get(k) ?? null,
    setItem: (k, v) => memStorage.set(k, String(v)),
  };
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { clipboard: { writeText: async () => {} } },
  });
  URL.createObjectURL = () => { const u = `blob:real-e2e-${createdUrls.length + 1}`; createdUrls.push(u); return u; };
  URL.revokeObjectURL = (u) => revokedUrls.push(u);

  try {
    const stage = await mountEvangeliosV2Stage({
      rootEl: liveRoot,
      dataLayer: diskWithBatch,
      lang: "es",
      uiLocale: "fr",
      catalog: null,
      t: (k, fb = "") => frDoc.messages[k] || fb,
      onRouteChange: (ev) => routeHistory.push(ev),
      dispatchWorker: async (job, onProg) => runEvangeliosV2WorkerJob(
        {
          ...job, wasmBytes, fontBytes: latinBytes,
          vehicularFontBytes: job.vehicularLangCode === "ar" ? arabBytes : undefined,
          fontManifestMap: { "CharisSIL-Regular.ttf": mfCharis },
        },
        onProg,
      ),
    });

    const stpOpt = stage.getState().langOptions.find(([c]) => c === "stp");
    assert.ok(stpOpt && stpOpt[1] !== "stp" && /O.?dam/i.test(stpOpt[1]), `Expected real O'dam autonym for stp, got ${JSON.stringify(stpOpt)}`);
    assert.match(htmlBuf, /Série complète \(4 manuels\)/);
    assert.match(htmlBuf, /Continuer ·/);
    assert.equal(htmlBuf.includes("data-eva-print-book"), false);

    // Filter language keeps focus (0 innerHTML rewrites)
    for (const fn of listeners.get("input") || []) fn({ target: { dataset: { evaFilter: "lang" }, value: "O'dam" } });
    assert.equal(htmlWrites, 1);
    assert.match(mockLangSelect.innerHTML, /value="stp"/);

    // Open mrk-03 -> sequential 2 in 1y, route sync push & roundtrip
    await liveRoot.clickDataset({ evaOpenEnc: "mrk-03" });
    assert.equal(routeHistory.at(-1)?.encounterId, "mrk-03");
    const serialized = serializeMostradorRouteQuery({
      activeWork: "evangelios", lang: "es", uiLocale: "fr", evangeliosEncounterId: "mrk-03", previewWorks: ["evangelios"], previewParam: "1",
    });
    assert.equal(parseInitialRouteAndLocale({ search: serialized }).encounterId, "mrk-03");
    assert.match(htmlBuf, /<option value="mrk-03" selected>2 · /);
    assert.match(htmlBuf, /data-eva-mark-tip="1"/);

    // Enable diglossic with Arabic bridge & Arabic i18n verification -> interleaved blocks + RTL isolation
    await liveRoot.clickDataset({ evaSet: "diglossic:1" });
    const selEv = { target: { dataset: { evaControl: "vehLang" }, value: "ar" } };
    for (const fn of listeners.get("change") || []) await fn(selEv);
    assert.ok((htmlBuf.match(/class="e2dgb"/g) || []).length >= 2);
    assert.match(htmlBuf, /class="e2v e2ser" lang="es" dir="ltr"/);
    assert.match(htmlBuf, /class="e2v" lang="ar" dir="rtl"/);

    // Single encounter real WASM export -> manifest SHA-256 verified + Ver PDF link + Blob revoked on fontPt change
    await liveRoot.clickDataset({ evaAction: "toggle-print" });
    assert.match(htmlBuf, /id="evaV2PrintSheet"/);
    await liveRoot.clickDataset({ evaAction: "run-wasm-single" });
    assert.equal(stage.getState().wasmStatus, "1 PDF");
    assert.match(htmlBuf, /href="blob:real-e2e-1" target="_blank" rel="noopener">Voir le PDF<\/a>/);
    const cssThemes = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
    assert.match(cssThemes, /:root\[data-theme="dark"\] \.e2/);
    assert.match(cssThemes, /:root\[data-theme="sepia"\] \.e2/);
    const idxHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
    assert.equal(/data-work-scope="evangelios"/.test(idxHtml), false, "web/index.html must contain 0 legacy V1 evangelios controls");
    await liveRoot.clickDataset({ evaSet: "fontPt:13" });
    assert.deepEqual(revokedUrls, ["blob:real-e2e-1"]);
    assert.equal(stage.getState().pdfLinks.length, 0);

    // Switch printBook to JHN hides single-encounter button; toggle-done persists; share-enc notes copy
    await liveRoot.clickDataset({ evaSetBook: "JHN" });
    assert.equal(htmlBuf.includes("run-wasm-single"), false, "run-wasm-single must hide when printBook !== activeEncounter.book");
    await liveRoot.clickDataset({ evaAction: "toggle-done" });
    assert.ok(JSON.parse(memStorage.get("evangelios_v2_done")).es.includes("mrk-03"));
    await liveRoot.clickDataset({ evaAction: "share-enc" });
    assert.equal(stage.getState().shareNote, 1);

    // Back to shelf clears enc & shows ✓ 2/18 progress (mrk-03 + mrk-04 pair in 1y), and 0-tap guarda + 2-row footer were rendered
    assert.match(htmlBuf, /e2f1/);
    assert.match(htmlBuf, /e2f2/);
    await liveRoot.clickDataset({ evaAction: "back-shelf" });
    assert.match(htmlBuf, /✓ 2\/18/);
    assert.equal(routeHistory.at(-1)?.encounterId, "");
    assert.equal(stage.getState().screen, "shelf");
    assert.ok(arDoc.messages["evangelios.viewPdfBtn"].includes("PDF"));

    // Worker SHA-256 mismatch rejection with real CharisSIL manifest entry
    await assert.rejects(
      () => runEvangeliosV2WorkerJob({
        wasmBytes,
        fontBytes: new Uint8Array(128).fill(9),
        fontManifestMap: { "CharisSIL-Regular.ttf": mfCharis },
        encounters: [],
      }),
      /SHA-256 mismatch/,
    );
    stage.unmount();
  } finally {
    globalThis.localStorage = origStorage;
    Object.defineProperty(globalThis, "navigator", { configurable: true, value: origNav });
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
  }
});

test("SLICE_EV2KA_16_real_dom_oracle_253_zero_osis_dark_svg_mymr_gb9c_and_single_boot", async () => {
  const { renderEvangeliosShelfHtml, renderEvangeliosReaderHtml } = await import(
    "../../web/mostrador/evangelios_v2_render.js"
  );
  const { renderEvangeliosPrintSheetHtml, compute4nSheetPairs } = await import(
    "../../web/mostrador/evangelios_v2_print_sheet.js"
  );
  const { formatLocalizedNumeralWeb } = await import("../../web/mostrador/i18n.js");
  const { bootBrowserMostrador } = await import("../../web/mostrador.js");

  const evDir = path.join(WEB_DIR, "data", "evangelios");
  const lp = JSON.parse(fs.readFileSync(path.join(evDir, "profiles_shelf_v2.json"), "utf8"));
  const gd = JSON.parse(fs.readFileSync(path.join(evDir, "guarda_3_v2.json"), "utf8"));
  const arMsgs = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n", "ar.json"), "utf8")).messages;

  // 1. 253/253 languages render native Gospel titles on Shelf (0 raw OSIS fallback)
  for (const langCode of Object.keys(lp.p)) {
    const html = renderEvangeliosShelfHtml({
      lang: langCode,
      uiLocale: "es",
      profilesTable: lp,
      guardaTable: gd,
      shelf: {
        productMode: "full_series",
        books: ["MRK", "MAT", "LUK", "JHN"].map((book) => ({
          book, encounterCount: 18, firstEncounterId: `${book.toLowerCase()}-01`, totalVerses: 600,
        })),
      },
    });
    assert.equal(/>\s*(?:MRK|MAT|LUK|JHN)\s*</.test(html), false, `OSIS card leak for ${langCode}`);
  }

  // 2. Dark SVG uses currentColor + 24-locale ar labels, real totalPages, thead, and RTL pairs
  const cssFlowRoot = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(cssFlowRoot, /\.e2 p\{display:flow-root;?\}/);
  const arSheet = renderEvangeliosPrintSheetHtml({
    lang: "ar",
    uiLocale: "ar",
    guardaTable: gd,
    profilesTable: lp,
    guarda: { sc: "Arab", rtl: true, textRtl: true },
    cfg: { booklet4n: true, paper: "a4", fontPt: 11.5 },
    t: (k, fb = "") => arMsgs[k] || fb,
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, totalVerses: 678 }] },
  });
  assert.equal(/#1c1917|#44403c|#fffdf9/i.test(arSheet), false, "SVG must use currentColor/CSS vars, not fixed hex");
  assert.match(arSheet, /<thead><tr><th>#<\/th><th>/);
  assert.match(arSheet, /الوجه أ/);
  const rtlPairs = compute4nSheetPairs(8, true);
  assert.deepEqual(rtlPairs[0], { sheet: 1, front: [1, 8], back: [7, 2] });

  // 3. Mymr GB9c cluster safety (never splits after \u1039 virama, nor before index 0 or space)
  const mymHtml = renderEvangeliosReaderHtml({
    lang: "mya",
    uiLocale: "es",
    guarda: { sc: "Mymr", rtl: false, textRtl: false, marks: { icons: ["★", "?", "→"] } },
    cfg: { pace: "1y", fontPt: 11.5 },
    shelf: { productMode: "full_series", books: [{ book: "MRK", isPortion: false }] },
    activeEncounter: { id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, startRef: "MRK.1.1", endRef: "MRK.1.2" },
    verses: [{ chapter: 1, verse: 1, text: "“က\u1039ခ တ", isAnchor: true }],
  });
  assert.equal(mymHtml.includes("\u1039<wbr>"), false, "Virama conjunct must never break");
  assert.equal(/>(<wbr>|\s<wbr>)/.test(mymHtml), false, "Must never emit leading or post-space <wbr>");
  assert.equal(mymHtml.includes("hang-punct"), false, "Mymr non-simple script must not receive .hang-punct");

  // 4. Expanded numerals across Indic/SEA/Perso-Arabic
  assert.notEqual(formatLocalizedNumeralWeb(25, "mya"), "25");
  assert.notEqual(formatLocalizedNumeralWeb(25, "tha"), "25");
  assert.notEqual(formatLocalizedNumeralWeb(25, "tam"), "25");

  // 5. Direct boot with ?work=evangelios makes 0 Bible JHN.1.1 fetches & 0 pushState on popstate
  const fetched = [];
  let pushCount = 0;
  let popHandler = null;
  const diskSource = {
    async getJson(rel) {
      fetched.push(rel);
      const p = path.join(WEB_DIR, rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
    },
    async getBytes(rel) {
      fetched.push(rel);
      const p = path.join(WEB_DIR, rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
  };
  const winMock = {
    document: {
      documentElement: { setAttribute() {}, getAttribute: () => "es" },
      body: { setAttribute() {}, getAttribute: () => null, dataset: {} },
      getElementById: () => null,
      querySelectorAll: () => [],
    },
    location: { search: "?work=evangelios&lang=es&ui=es", pathname: "/", href: "https://ekovoz.github.io/?work=evangelios&lang=es&ui=es" },
    navigator: { languages: ["es"], language: "es" },
    history: {
      replaceState() {},
      pushState() { pushCount += 1; },
    },
    addEventListener(ev, fn) { if (ev === "popstate") popHandler = fn; },
  };
  await bootBrowserMostrador(winMock, { source: diskSource });
  assert.equal(fetched.some((r) => /JHN/i.test(r)), false, "Direct ?work=evangelios must not fetch JHN.1.1");
  assert.equal(pushCount, 0);
  if (popHandler) {
    winMock.location.search = "?work=evangelios&lang=es&ui=es&enc=mrk-03";
    await popHandler();
    assert.equal(pushCount, 0, "popstate on ?work=evangelios must never call pushState");
  }
  const { resolveActiveWorkDrawerContext } = await import("../../web/mostrador/projection_contract.js");
  const evCtx = resolveActiveWorkDrawerContext({ activeWork: "evangelios", evangeliosEncounterId: "mrk-03", uiLocale: "es", book: "MRK", chapter: 2, verse: 1 });
  assert.match(evCtx.workLabel, /MRK-03/);
  const swSrc = fs.readFileSync(path.join(WEB_DIR, "sw.js"), "utf8");
  assert.match(swSrc, /ekovoz-mostrador-v\d+-[0-9a-f]{8}/);
});
