// Pruebas del Dosificador e Imprenta Bimodal V2I (SLICE-EKO-V2I-11..12, Familia A).
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { CANONICAL_16_MACRO_TANDAS } from "../../web/mostrador/dosis.js";

const here = path.dirname(fileURLToPath(import.meta.url));

test("SLICE_EKO_V2I_11_and_12_macro_tandas_cover_all_66_books_braille_brf_and_authentic_edition_substrates", async () => {
  const allBooksIn16MacroTandas = new Set(CANONICAL_16_MACRO_TANDAS.flatMap((mt) => mt.booksIncluded));
  assert.equal(
    allBooksIn16MacroTandas.size,
    66,
    `Expected all 66 canonical books in CANONICAL_16_MACRO_TANDAS, got ${allBooksIn16MacroTandas.size}`,
  );
  for (const shortBook of ["OBA", "JON", "NAM", "HAB", "ZEP", "HAG", "PHM", "2JN", "3JN", "JUD"]) {
    assert.equal(
      allBooksIn16MacroTandas.has(shortBook),
      true,
      `Short book ${shortBook} must not be omitted between startBook and endBook`,
    );
  }

  const viewportSrc = fs.readFileSync(path.join(here, "../../web/mostrador/mostrador_viewport_dose1.js"), "utf8");
  assert.equal(
    viewportSrc.includes('syncedLive.mode !== "precompiled"'),
    false,
    "DEBRIS-V2I-02: Dead precompiled branch in updateMostradorDoseLinks must be physically purged",
  );
  const drawerPrintSrc = fs.readFileSync(path.join(here, "../../web/mostrador/drawer_print.js"), "utf8");
  assert.equal(
    drawerPrintSrc.includes("!resolvePrecompiledDiskLang(effectiveLang)"),
    false,
    "DEBRIS-V2I-03: False needsLiveWorkerTanda gate blocking es/en/stp/he/grc must be physically purged",
  );

  const { resolveEditionSubstrateForProfile, renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const mockDataLayer = {
    async loadBookFromEkpackRange(langCode, bookCode) {
      return {
        status: "ready",
        data: {
          chapters: {
            "1": { "1": `[${langCode}:${bookCode} 1:1] Texto íntegro`, "2": `[${langCode}:${bookCode} 1:2] Luz` },
            "2": { "1": `[${langCode}:${bookCode} 2:1] Día séptimo` },
            "5": { "1": `[${langCode}:${bookCode} 5:1] Dichosos` },
          },
        },
      };
    },
    async loadChapterMatrix() {
      return {
        status: "ready",
        rows: [
          [1, "בראשית", "ראשית", "H7225", "HR/Ncfsa", "", "beginning", "principio"],
        ],
      };
    },
  };

  const bilingualSub = await resolveEditionSubstrateForProfile("06_bilingue_paralela", {
    state: { fullBookVerses: [{ ref: "GEN 1:1", text: "En el principio" }] },
    dataLayer: mockDataLayer,
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.equal(bilingualSub.editionMode, 15);
  assert.equal(bilingualSub.bilingualRatio, "62/38");
  assert.equal(bilingualSub.maternalWidthPct, 62);
  assert.equal(bilingualSub.bridgeWidthPct, 38);
  assert.ok(
    Array.isArray(bilingualSub.bridgeVerses) && bilingualSub.bridgeVerses.length > 0,
    "06_bilingue_paralela must provide non-empty bridgeVerses",
  );

  const interlinearSub = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    state: { lastNavResult: { chapter: { verses: { "1": "En el principio" } } } },
    dataLayer: mockDataLayer,
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.equal(interlinearSub.columns, 1);
  assert.match(interlinearSub.verses[0].text, /H7225/, "05_interlineal_estudio must include Strong/morph tokens");

  const full15ColSub = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    state: {
      lastNavResult: {
        chapter: { verses: { "1": "En el principio" } },
        matrix: {
          rows: [
            [1, "בְּרֵאשִׁית", "רֵאשִׁית", "H7225", "NCFSA", "COSMOS", "beginning", "principio", "CL-01", "NSM:TIME", "CLICS:START", "L0", "V0.98", "bereshit", "bə·rē·šîṯ"],
          ],
        },
      },
    },
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.match(full15ColSub.verses[0].text, /COSMOS\|CL-01\|NSM:TIME/);
  assert.match(full15ColSub.verses[0].text, /\|w1\|/);
  assert.match(full15ColSub.verses[0].text, /principio\/beginning/);
  assert.match(full15ColSub.verses[0].text, /bereshit\|bə·rē·šîṯ/);

  const gospelSub = await resolveEditionSubstrateForProfile("10_evangelio_14_pericopas", {
    state: { fullBookVerses: [{ ref: "GEN 1:1", text: "En el principio" }] },
    dataLayer: mockDataLayer,
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.equal(gospelSub.book, "JHN");
  assert.ok(
    gospelSub.verses.some((v) => v.ref.startsWith("JHN ") || v.ref.startsWith("MAT ")),
    "10_evangelio_14_pericopas must load Gospels even when activeBook is GEN",
  );

  const checklistSub = await resolveEditionSubstrateForProfile("16_checklist_80_bloques", {
    curLang: "stp",
  });
  assert.equal(checklistSub.verses.length, 80);
  assert.equal(checklistSub.editionMode, 0);

  const { buildEditionRenderSpecBytes16, resolveNumericEditionId } = await import("../../web/mostrador/dosis_editions_catalog.js");
  for (let ed = 1; ed <= 15; ed += 1) {
    const b16 = buildEditionRenderSpecBytes16(ed);
    assert.equal(b16.byteLength, 16);
    assert.equal(b16[0], ed);
  }
  assert.equal(resolveNumericEditionId("12_dislexia_espaciado_amplio"), 12);
  assert.equal(buildEditionRenderSpecBytes16("12_dislexia_espaciado_amplio")[7], 80);
  assert.equal(buildEditionRenderSpecBytes16("13_contraste_extremo_baja_vision")[12], 90);

  const listeners = new Map();
  const dose3El = {
    href: "#",
    attrs: { href: "#" },
    setAttribute(k, v) {
      this.attrs[k] = String(v);
      if (k === "href") this.href = String(v);
    },
    getAttribute(k) {
      return this.attrs[k] ?? null;
    },
    addEventListener(ev, fn) {
      listeners.set(ev, fn);
    },
  };
  const clickState = {
    lang: "es",
    effectiveCorpusLang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    columns: 2,
    fontSizePt: 9.5,
    paperFormat: "a4",
  };
  let hydratedWithFull66 = false;
  let hydratedPlanLen = 0;
  renderPrintDrawerPanelsSyncInDrawer({
    state: clickState,
    targetDoc: {},
    getEl: (id) => (id === "linkDose3FullBiblePdf" ? dose3El : null),
    hydratePrintDrawerPanels: async () => {
      hydratedWithFull66 = Boolean(clickState.generateFull66BookBible);
      hydratedPlanLen = Array.isArray(clickState.fullBible16MacroTandasPlan)
        ? clickState.fullBible16MacroTandasPlan.length
        : 0;
      clickState.dose3LastCompletedTandas = 16;
      clickState._dose3Streamed16Of16 = true;
      clickState.dose3ObjectUrl = "blob:full-66-books";
    },
  });
  await listeners.get("click")?.({ preventDefault() { } });
  assert.equal(hydratedWithFull66, true, "Direct click on #linkDose3FullBiblePdf must enable 16/16 full Bible streaming");
  assert.equal(hydratedPlanLen, 16, "Direct click on #linkDose3FullBiblePdf must schedule all 16/16 Macro-Tandas");
  assert.equal(clickState.dose3LastCompletedTandas, 16);

  const gridEl = { innerHTML: "", setAttribute() { }, addEventListener() { } };
  const mockState = {
    lang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    editionObjectUrls: { "01_1col_lectura": "data:application/pdf;base64,AAA=" },
    _editionObjectUrlsScope: "es::GEN::1::B01",
  };
  mockState.book = "EXO";
  renderPrintDrawerPanelsSyncInDrawer({
    state: mockState,
    targetDoc: {},
    getEl: (id) => (id === "bibleEditionsCatalogGrid" ? gridEl : null),
    hydratePrintDrawerPanels: () => { },
  });
  assert.deepEqual(mockState.editionObjectUrls, {}, "editionObjectUrls must invalidate when active book changes");
});

test("SLICE_EKO_V2J_11_12_paper_sizes_ezk_block_portrait_2col_and_dose23_listeners", async () => {
  const {
    computeKindlePrintBudget,
    syncPrintDrawerControlsFromEditionProfile,
  } = await import("../../web/mostrador/dosis.js");
  const { resolveCanonicalBlockCode } = await import("../../web/mostrador/dosis_editions_catalog.js");

  const indexHtml = fs.readFileSync(path.join(here, "../../web/index.html"), "utf8");
  for (const val of ["a4", "letter", "a3", "folio"]) {
    assert.ok(indexHtml.includes(`<option value="${val}"`), `#kindlePaperFormatSelector must contain option ${val}`);
  }
  assert.equal(indexHtml.includes('<option value="b70"'), false);

  const f09 = syncPrintDrawerControlsFromEditionProfile("09_atril_liturgico");
  assert.equal(f09.paper, "folio");
  assert.equal(f09.columns, 2);
  assert.equal(f09.orientation, "portrait", "2-col editions must stay portrait unless paper explicitly specifies landscape");

  const a14 = syncPrintDrawerControlsFromEditionProfile("14_pliego_mural_comunitario");
  assert.equal(a14.paper, "a3");

  const ezkBlk = resolveCanonicalBlockCode("EZK", 1, 1);
  assert.ok(ezkBlk.blockNumber > 40, `Expected EZK blockNumber > 40, got ${ezkBlk.blockNumber}`);
});

test("SLICE_EKO_V2K_22_dose1_script_fonts_checklist_mode_and_local_manifest", async () => {
  const { dispenseMostradorDose1 } = await import("../../web/mostrador/mostrador_viewport_dose1.js");
  const { listCatalogEditionsForLang } = await import("../../web/mostrador/dosis.js");
  const { probeFederationShardReachabilityOnce } = await import("../../web/mostrador/bimodal_tanda_print.js");

  const { resolveTier0AssetFontFilename } = await import("../../web/mostrador/tanda_print_worker.js");
  assert.equal(resolveTier0AssetFontFilename("Cardo-Regular.ttf"), "Cardo-Hebrew-Biblical.ttf");
  assert.equal(resolveTier0AssetFontFilename("EBGaramond-Regular.ttf"), "EBGaramond-Greek-Biblical.ttf");
  assert.equal(resolveTier0AssetFontFilename("NotoNaskhArabic-Regular.ttf"), null);

  // 1. Dose 1 script-aware font selection: Hebrew/Greek must NOT request CharisSIL-Regular.ttf
  for (const [langCode, expectedSub] of [["he", "Cardo-Regular"], ["grc", "EBGaramond-Regular"]]) {
    const requestedPaths = [];
    await dispenseMostradorDose1({
      opts: { sheets: 1, duplex: true },
      state: {
        lang: langCode,
        book: "GEN",
        chapter: 1,
        verse: 1,
        columns: 1,
        fontSizePt: 10,
        paperFormat: "a4",
        countryIso2: "MX",
        lastNavResult: { chapter: { verses: { 1: "Texto prueba" } } },
      },
      dataLayer: {
        async loadCatalog() {
          return null;
        },
        async loadBytes(relPath) {
          requestedPaths.push(relPath);
          return null;
        },
      },
    });
    assert.equal(
      requestedPaths.some((p) => p.includes("CharisSIL")),
      false,
      `Dose 1 for '${langCode}' must never force CharisSIL-Regular.ttf (requested: ${requestedPaths.join(", ")})`,
    );
    assert.ok(
      requestedPaths.some((p) => p.includes(expectedSub)),
      `Dose 1 for '${langCode}' must request '${expectedSub}' (got: ${requestedPaths.join(", ")})`,
    );
  }

  // 2. checklist_80_bloques has editionMode === 0 and 11_braille_nemeth_b70 is excluded
  const editions = listCatalogEditionsForLang("es", { includeAll14Profiles: true });
  const checklist = editions.find((e) => e.id === "16_checklist_80_bloques");
  assert.equal(checklist?.editionMode, 0);
  assert.equal(editions.some((e) => e.id === "11_braille_nemeth_b70"), false);

  // 4. Local web/ manifest probe hits ./data/fonts_zst_manifest.json when no external federation base is set
  const probedUrls = [];
  const prevFed = globalThis.EKOVOZ_FEDERATION_BASE_URL;
  delete globalThis.EKOVOZ_FEDERATION_BASE_URL;
  try {
    const reached = await probeFederationShardReachabilityOnce({
      forceRefresh: true,
      fetchImpl: async (url) => {
        probedUrls.push(String(url));
        return { ok: true, status: 200 };
      },
    });
    assert.equal(reached, true);
    assert.equal(probedUrls[0], "./data/fonts_zst_manifest.json");
  } finally {
    if (prevFed !== undefined) globalThis.EKOVOZ_FEDERATION_BASE_URL = prevFed;
  }
});

test("SLICE_EKO_V2LC_B03_full_bible_filename_zero_double_dose2_and_cold_import_anti_tdz", async () => {
  const { syncDose2AndDose3LinksForActiveLang } = await import("../../web/mostrador/dosis.js");
  const { hydratePrintDrawerPanelsInDrawer } = await import("../../web/mostrador/drawer_print.js");

  // 1. Full 16/16 Bible filename & scope when _dose3Streamed16Of16 === true
  const link3 = {
    href: "#",
    textContent: "",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    addEventListener() { },
  };
  syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      uiLocale: "es",
      columns: 2,
      fontSizePt: 9.5,
      federationReachable: false,
      _dose3Streamed16Of16: true,
      dose3ObjectUrl: "blob:full-66",
      lastNavResult: { chapter: { verses: { 1: "En el principio" } } },
    },
    getEl: (id) => (id === "linkDose3FullBiblePdf" ? link3 : null),
  });
  assert.equal(link3.getAttribute("download"), "ekovoz-es-biblia-completa-2col.pdf");
  assert.equal(link3.getAttribute("data-tanda-scope"), "full-bible-16-tandas");
  assert.match(link3.textContent, /Biblia Completa PDF \(66 libros/);

  // 2. When generateFull66BookBible === true, hydratePrintDrawerPanelsInDrawer must only run 1 worker job (no redundant Dose 2)
  const workerCalls = [];
  const origWorker = globalThis.Worker;
  const origWindow = globalThis.window;
  globalThis.window = globalThis;
  globalThis.Worker = class MockWorker {
    constructor() {
      this.listeners = new Map();
    }
    addEventListener(ev, fn) {
      if (!this.listeners.has(ev)) this.listeners.set(ev, []);
      this.listeners.get(ev).push(fn);
    }
    removeEventListener() { }
    terminate() { }
    postMessage(msg) {
      workerCalls.push(msg);
      const pdfBytes = new TextEncoder().encode("%PDF-1.7\n%%EOF\n");
      setTimeout(() => {
        for (const fn of this.listeners.get("message") || []) {
          fn({ data: { type: "tanda-complete", blobParts: [pdfBytes], pdfBytes } });
        }
      }, 0);
    }
  };
  try {
    const mockState = {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: false,
      generateFull66BookBible: true,
      fullBible16MacroTandasPlan: Array.from({ length: 16 }, (_, idx) => ({
        macroTandaNumber: idx + 1,
        booksIncluded: ["GEN"],
      })),
    };
    const mockDataLayer = {
      async loadBookFromEkpackRange() {
        return { status: "ready", data: { chapters: { 1: { 1: "En el principio" } } } };
      },
    };
    await hydratePrintDrawerPanelsInDrawer({
      state: mockState,
      dataLayer: mockDataLayer,
      targetDoc: {},
      getEl: () => null,
    });
    assert.equal(workerCalls.length, 1, "Full Bible Dose 3 must not synthesize redundant Dose 2 concurrently");
    assert.equal(mockState._dose3Streamed16Of16, true);
  } finally {
    globalThis.Worker = origWorker;
    if (origWindow === undefined) delete globalThis.window;
    else globalThis.window = origWindow;
  }
});

test("SLICE_EKO_V3UX_15_stealth_mode_css_paged_media_and_local_dist_fallback", async () => {
  const {
    resolveLocalPrintArtifactFallback,
    buildCssPagedMediaPrintHtml,
  } = await import("../../web/mostrador/bimodal_tanda_print.js");
  const { stealthNeutralFilenameWeb, effectiveThreatClassWeb } = await import(
    "../../web/mostrador/dosis.js"
  );
  const { renderPrintDrawerPanelsSyncInDrawer } = await import(
    "../../web/mostrador/drawer_print.js"
  );

  const fallback = resolveLocalPrintArtifactFallback({
    href: "dist/es/ekovoz-es-2col.pdf",
    distAvailable: false,
    lang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    verses: [{ ref: "GEN 1:1", text: "En el principio creó Dios los cielos y la tierra." }],
    stealthMode: true,
    blockNumber: 1,
    stealthFilename: stealthNeutralFilenameWeb(1, "html"),
  });
  assert.equal(fallback.isFallback, true);
  assert.equal(fallback.mode, "css-paged-media");
  assert.equal(fallback.filename, "notas_estudio_01.html");
  assert.match(fallback.href, /^data:text\/html;charset=utf-8,/);
  assert.match(fallback.printHtml, /@media print/);

  const cssHtml = buildCssPagedMediaPrintHtml({
    lang: "es",
    book: "PSA",
    chapter: 23,
    verses: [{ ref: "PSA 23:1", text: "Jehová es mi pastor; nada me faltará." }],
  });
  assert.match(cssHtml, /Jehová es mi pastor/);

  const makeEl = (id, extra = {}) => {
    const attrs = {};
    const listeners = {};
    return {
      id,
      attrs,
      href: "#",
      innerHTML: "",
      textContent: "",
      checked: false,
      setAttribute(k, v) { attrs[k] = String(v); },
      getAttribute(k) { return attrs[k] ?? null; },
      addEventListener(ev, fn) { (listeners[ev] = listeners[ev] || []).push(fn); },
      trigger(ev, e = {}) { (listeners[ev] || []).forEach((fn) => fn(e)); },
      ...extra,
    };
  };
  const els = new Map([
    ["chkStealthPackMode", makeEl("chkStealthPackMode")],
    ["btnPrintCssPagedMedia", makeEl("btnPrintCssPagedMedia")],
    ["stationeryCardPanel", makeEl("stationeryCardPanel")],
    ["linkDose2BlockPdf", makeEl("linkDose2BlockPdf")],
    ["linkDose3FullBiblePdf", makeEl("linkDose3FullBiblePdf")],
  ]);
  const state = {
    lang: "es",
    countryIso2: "MX",
    book: "GEN",
    chapter: 1,
    verse: 1,
    stealthMode: true,
    uiLocale: "es",
    lastNavResult: { chapter: { verses: { 1: "En el principio creó Dios." } } },
  };
  renderPrintDrawerPanelsSyncInDrawer({
    state,
    targetDoc: { getElementById: (id) => els.get(id) || null, documentElement: makeEl("html") },
    getEl: (id) => els.get(id) || null,
    hydratePrintDrawerPanels: () => { },
  });
  assert.equal(els.get("stationeryCardPanel").innerHTML, "", "SLICE-EKO-HIG15-17: Imprimir ya no renderiza Postal A6 (movida a Compartir)");
  assert.equal(els.get("linkDose2BlockPdf").getAttribute("download"), "apuntes_lectura_01.pdf");
  assert.equal(effectiveThreatClassWeb("MX", "es"), "CLASS_A_OPEN");
  const idxHtml = fs.readFileSync(path.join(here, "../../web/index.html"), "utf8");
  assert.match(idxHtml, /<input type="checkbox" id="chkStealthPackMode" class="hig-switch"/);
  assert.match(idxHtml, /<input type="checkbox" id="kindleDuplexToggle" class="hig-switch"/);
  const { resolveDefaultTypologyForLang } = await import("../../web/mostrador/print_config_projector.js");
  assert.equal(resolveDefaultTypologyForLang("es").branchId, "G_01_latin_extended");
  assert.equal(resolveDefaultTypologyForLang("es").typologyId, "es_typology");
  const drawerPrintLoc = fs.readFileSync(path.join(here, "../../web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  assert.ok(drawerPrintLoc < 850, `drawer_print.js must be < 850 LOC after R13 LCOM4 split, got ${drawerPrintLoc}`);
});

test("SLICE_R2_A10_stealth_100pct_direct_14plus2_grambank_preset_and_opengraph_graphics_subtab", async () => {
  const { resolveSafeDownloadFilename } = await import("../../web/mostrador/stealth_filename.js");
  const { resolveGrambankTypologyPrintPreset, applyGrambankTypologyToPrint } = await import(
    "../../web/mostrador/print_config_projector.js"
  );
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
  const { createEkovozStore } = await import("../../web/mostrador/state_store.js");

  // 1. Stealth SSOT covers 100% of artifacts
  const stealthState = { stealthMode: true, countryIso2: "MX", lang: "es", book: "GEN", chapter: 1, verse: 1, activeBlockNumber: 4 };
  for (const kind of ["dosis1", "dosis2", "dosis3", "paged_media", "postal_a6", "braille_brf", "quine_html", "opengraph_svg", "opengraph_png", "evangelios_pdf", "felices_pdf"]) {
    const fname = resolveSafeDownloadFilename(stealthState, { kind });
    assert.ok(!/biblia|evangelios|felices|ekovoz|lector/i.test(fname), `Stealth filename for ${kind} must be neutral, got ${fname}`);
  }
  assert.equal(resolveSafeDownloadFilename({ lang: "es", book: "JHN", chapter: 1, verse: 1 }, { kind: "opengraph_png" }), "ekovoz_jhn_1_1_1200x630.png");

  // 2. Grambank preset wires directly into EkovozStore printConfig
  const store = createEkovozStore({ lang: "stp", book: "MAT", chapter: 5, verse: 3 });
  const preset = resolveGrambankTypologyPrintPreset("G_05_uto_aztecan", "es_typology");
  assert.ok(preset.branchId && preset.edition);
  const applied = await applyGrambankTypologyToPrint(
    { state: { lang: "stp", book: "MAT", chapter: 5, verse: 3 }, store },
    preset.branchId,
    preset.typologyId,
    { triggerJob: false },
  );
  assert.equal(store.getState().printConfig.activeBranchId, applied.preset.branchId);
  assert.equal(store.getState().printConfig.columns, applied.preset.columns);
  assert.ok(store.getState().printConfig.edition);

  // 3. OpenGraph card mounts in graphics subtab and remains hidden while mesh is active
  const makeNode = (id) => {
    const attrs = {};
    return {
      id,
      hidden: id === "shareOpenGraphCardPanel",
      innerHTML: "",
      attrs,
      setAttribute(k, v) { attrs[k] = String(v); },
      getAttribute(k) { return attrs[k] ?? null; },
      addEventListener() {},
    };
  };
  const packsPanel = makeNode("offlinePacksCatalogPanel");
  const ogPanel = makeNode("shareOpenGraphCardPanel");
  const nodes = new Map([
    ["offlinePacksCatalogPanel", packsPanel],
    ["shareOpenGraphCardPanel", ogPanel],
  ]);
  hydrateShareAndAuditDrawerPanel({
    state: { lang: "es", uiLocale: "es", stealthMode: true, book: "GEN", chapter: 1, verse: 1, activeSubtabBySheet: { share: "mesh" } },
    targetDoc: { getElementById: (id) => nodes.get(id) || null },
    getEl: (id) => nodes.get(id) || null,
  });
  assert.equal(ogPanel.getAttribute("data-dosis-subtab-panel"), "graphics");
  assert.equal(ogPanel.hidden, true, "OpenGraph panel must stay hidden until graphics subtab is active");
  assert.match(ogPanel.innerHTML, /1200x630/);
  assert.doesNotMatch(ogPanel.innerHTML, /\sstyle="/);
});

test("SLICE_EKO_V2E_09_and_V3UX_03_sauvola_ed13_and_A10_direct_ed15_ed16_controls", async () => {
  const {
    simulateThirdGenPhotocopySauvola, simulateFifthGenPhotocopySauvolaBilateral,
    hydrateEditorialProfiles, CANONICAL_14_PRINT_PROFILES,
    renderCanonical16MacroTandasSelectorHtml, listAll14PrintEditionsForLang,
  } = await import("../../web/mostrador/dosis.js");
  const { ensureDirectEditionsAndGrambankControls } = await import("../../web/mostrador/print_config_projector.js");
  const { createEkovozStore } = await import("../../web/mostrador/state_store.js");
  const dosisSrc = fs.readFileSync(path.join(here, "../../web/mostrador/dosis.js"), "utf8");
  assert.equal(dosisSrc.includes("localMean = 188") || dosisSrc.includes("baseContrast * 0.84"), false);
  const sim3a = simulateThirdGenPhotocopySauvola({ strokePt: 0.85, k: 0.2, R: 128 });
  const sim3b = simulateThirdGenPhotocopySauvola({ strokePt: 0.85, k: 0.34, R: 128 });
  assert.equal(sim3a.survives3rdGen, true);
  assert.notEqual(sim3a.threshold, sim3b.threshold);
  const sim5 = simulateFifthGenPhotocopySauvolaBilateral({ strokePt: 0.85, k: 0.2, R: 128 });
  assert.equal(sim5.stages.length, 5);
  assert.equal(sim5.passesAll5Generations, true);
  const ep = JSON.parse(fs.readFileSync(path.join(here, "../../web/data/editorial_profiles.json"), "utf8"));
  hydrateEditorialProfiles(ep);
  assert.equal(CANONICAL_14_PRINT_PROFILES.find((p) => p.id === "13_contraste_extremo_baja_vision")?.fontPt, 18.0);
  assert.ok(listAll14PrintEditionsForLang("es").find((e) => e.id === "13_contraste_extremo_baja_vision")?.label?.includes("18.0pt"));
  assert.equal(/\bNaN\b/.test(renderCanonical16MacroTandasSelectorHtml({ activeMacroTandaNumber: 1, lang: "es" })), false);

  const created = [];
  const cfgHost = { id: "bibleKindleConfigurator", appendChild(node) { created.push(node); } };
  const fakeDoc = {
    createElement(tag) { return { tagName: tag.toUpperCase(), id: "", className: "", innerHTML: "", addEventListener() {} }; },
    getElementById(id) { return id === "bibleKindleConfigurator" ? cfgHost : null; },
  };
  const bar = ensureDirectEditionsAndGrambankControls({
    state: { lang: "es", uiLocale: "es", activePrintProfileId: "06_bilingue_paralela" },
    store: createEkovozStore({ lang: "es" }),
    targetDoc: fakeDoc,
    getEl: (id) => fakeDoc.getElementById(id),
  });
  assert.ok(bar && created.length === 1);
  assert.match(bar.innerHTML, /id="activeEditionImpositionSummary"/);
  assert.equal(bar.innerHTML.includes('id="btnGoPrintDosesCatalog"'), false);
  assert.match(bar.innerHTML, /62\/38/);
  assert.match(bar.innerHTML, /id="btnApplyGrambankToPrint"/);

  const bar16 = ensureDirectEditionsAndGrambankControls({
    state: { lang: "es", uiLocale: "es", activePrintProfileId: "07_cuaderno_5lineas_apaisado" },
    store: createEkovozStore({ lang: "es" }),
    targetDoc: fakeDoc,
    getEl: (id) => (id === "bibleKindleConfigurator" ? cfgHost : id === "direct14Plus2EditionBar" ? bar : null),
  });
  assert.match(bar16.innerHTML, /45 mm/);

  const { buildOpenGraphSocialCardSvg1200x630, renderOpenGraphSocialCardPng1200x630, buildPhotocopySpecimenSvg } = await import("../../web/mostrador/social_and_photocopy_cards.js");
  const { hydrateShareAndAuditDrawerPanel: hydrateSharePngPanel } = await import("../../web/mostrador/drawer_share.js");
  const ogCard = buildOpenGraphSocialCardSvg1200x630({
    book: "JHN",
    chapter: 3,
    verse: 16,
    text: "Porque de tal manera amó Dios al mundo, que ha dado a su Hijo unigénito, para que todo aquel que en él cree no se pierda.",
    lang: "es",
  });
  assert.ok((ogCard.svgMarkup.match(/<tspan\b/g) || []).length >= 2, "OpenGraph SVG must wrap text across multiple <tspan> lines");
  assert.doesNotMatch(ogCard.svgMarkup, /Sauvola k=/);
  const canvasCalls = [];
  const fakeCanvasDoc = {
    getElementById: () => null,
    createElement: (tag) => {
      if (tag !== "canvas") return null;
      const ctx = {
        fillRect: () => canvasCalls.push("fillRect"),
        beginPath: () => {},
        moveTo: () => {},
        arcTo: () => {},
        closePath: () => {},
        fill: () => {},
        stroke: () => {},
        fillText: (txt) => canvasCalls.push(txt),
      };
      return { width: 0, height: 0, getContext: () => ctx, toDataURL: (m) => `data:${m};base64,iVBORw0KGgo=` };
    },
  };
  const pngCard = renderOpenGraphSocialCardPng1200x630({ book: "JHN", chapter: 1, verse: 1, text: "EN el principio", lang: "es" }, fakeCanvasDoc);
  assert.equal(pngCard.mime, "image/png");
  assert.match(pngCard.pngDataUrl, /^data:image\/png;base64,/);
  assert.ok(canvasCalls.includes("EKOVOZ · JHN 1:1 (ES)"));
  const pngPacksEl = { id: "offlinePacksCatalogPanel", innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, getAttribute(k) { return this.attrs[k] ?? null; }, addEventListener() {} };
  const pngOgEl = { id: "shareOpenGraphCardPanel", innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, getAttribute(k) { return this.attrs[k] ?? null; }, addEventListener() {} };
  hydrateSharePngPanel({
    state: { lang: "es", uiLocale: "es", book: "JHN", chapter: 1, verse: 1, activeSubtabBySheet: { share: "mesh" } },
    targetDoc: { getElementById: (id) => (id === "shareOpenGraphCardPanel" ? pngOgEl : id === "offlinePacksCatalogPanel" ? pngPacksEl : null), createElement: fakeCanvasDoc.createElement },
    getEl: (id) => (id === "shareOpenGraphCardPanel" ? pngOgEl : id === "offlinePacksCatalogPanel" ? pngPacksEl : null),
  });
  assert.match(pngOgEl.innerHTML, /id="btnShareSocialCardImage"/);
  assert.match(pngOgEl.innerHTML, /download="ekovoz_jhn_1_1_1200x630\.png"/);
  assert.match(pngOgEl.innerHTML, /\(PNG\)/);
  assert.doesNotMatch(pngOgEl.innerHTML, /\sstyle="/);
  const specCard = buildPhotocopySpecimenSvg({ book: "GEN", chapter: 1, verse: 1, lang: "es" });
  assert.match(specCard.svgMarkup, /fill="#ffffff"/);
  assert.match(specCard.svgMarkup, /fill="#000000"/);
});

test("SLICE_R12_07: hydratePrintDrawerPanelsInDrawer skips speculative worker and keeps progress hidden on imposition/stationery", async () => {
  const { hydratePrintDrawerPanelsInDrawer } = await import("../../web/mostrador/drawer_print.js");
  let workerFetchCalls = 0;
  const mkNode = (id, hidden = true) => {
    const attrs = {};
    if (hidden) attrs.hidden = "";
    return {
      id,
      hidden,
      value: 35,
      textContent: "Preparando",
      innerHTML: "",
      attrs,
      setAttribute(k, v) { attrs[k] = String(v); if (k === "hidden") this.hidden = true; },
      getAttribute(k) { return attrs[k] ?? null; },
      removeAttribute(k) { delete attrs[k]; if (k === "hidden") this.hidden = false; },
      addEventListener() {},
    };
  };
  const wrap = mkNode("tandaWorkerProgressWrap", false);
  const bar = mkNode("tandaWorkerProgress", false);
  const lbl = mkNode("tandaWorkerProgressLabel", false);
  const reg = new Map([
    ["tandaWorkerProgressWrap", wrap],
    ["tandaWorkerProgress", bar],
    ["tandaWorkerProgressLabel", lbl],
  ]);
  await hydratePrintDrawerPanelsInDrawer({
    state: {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: true,
      editorialProfilesLoaded: true,
      activePrintTtfBytes: new Uint8Array(128),
      _activePrintTtfFontFile: "CharisSIL-Regular.ttf",
      activeSubtabBySheet: { print: "imposition" },
    },
    skipSpeculativeWorker: true,
    targetDoc: { getElementById: (id) => reg.get(id) || null },
    getEl: (id) => reg.get(id) || null,
    dataLayer: {
      async loadBookFromEkpackRange() {
        workerFetchCalls += 1;
        return { status: "ready", data: { chapters: {} } };
      },
    },
  });
  assert.equal(workerFetchCalls, 0);
  assert.equal(wrap.hidden, true);
  assert.equal(bar.getAttribute("data-ergos-active-job"), null);

  const { planBimodalClientPrint } = await import("../../web/mostrador/bimodal_tanda_print.js");
  const p = planBimodalClientPrint({ dose: 2, lang: "es", book: "GEN", chapter: 1, verses: ["En el principio"] });
  assert.ok(["precompiled", "wasm-local", "browser-print"].includes(p.engineMode));
});

test("SLICE_EKO_RC11: Sauvola verdict + G0-G5 slider in Lectura and Vault passive link", async () => {
  const { renderPhotocopyResilienceAndSocialCardHtml } = await import("../../web/mostrador/social_and_photocopy_cards.js");
  const html = renderPhotocopyResilienceAndSocialCardHtml({ book: "GEN", chapter: 1, verse: 1, text: "En el principio", lang: "es", activeGen: 3, sauvolaK: 0.25, uiLocale: "es", showHeaderContrastBadge: false });
  assert.match(html, /id="photocopyLegibilityVerdict"/);
  assert.match(html, /id="inputPhotocopyGenSlider"/);
  assert.match(html, /id="btnTogglePhotocopyLevels"/);
  assert.match(html, /id="photocopyAdvancedDetails" class="photocopy-gen-details[^>]*hidden/);
});
