import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  renderNaturalStagePresetsHtml,
  renderPhysicalPrintGuideHtml,
  renderTandaProgressCardHtml,
} from "../../web/mostrador/print_guide_and_progress.js";
import {
  NATURAL_PRINT_STAGE_PRESETS,
  renderPrintStageRibbonHtml,
  resolveCorpusPrintTier,
  resolvePrintStageDescriptorsForTier,
} from "../../web/mostrador/print_stage_ribbon.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE_R13_02: print_stage_ribbon projects honest PDF stages for Tiers 0..4 without style= or jargon", () => {
  assert.equal(resolveCorpusPrintTier("he"), 0);
  assert.equal(resolveCorpusPrintTier("grc"), 0);
  assert.equal(resolveCorpusPrintTier("es"), 1);
  assert.equal(resolveCorpusPrintTier("en"), 1);
  assert.equal(resolveCorpusPrintTier("sw"), 1);
  assert.equal(resolveCorpusPrintTier("stp"), 2);
  assert.equal(resolveCorpusPrintTier("arp"), 3);
  assert.equal(resolveCorpusPrintTier("tzm"), 4);

  const esT1 = resolvePrintStageDescriptorsForTier({
    lang: "es",
    book: "JHN",
    chapter: 3,
    canonicalBlock: { code: "B64", blockNumber: 64 },
    uiLocale: "es",
  });
  assert.equal(esT1.tier, 1);
  assert.equal(esT1.stages.length, 3);
  assert.match(esT1.stages[0].label, /capítulo/i);
  assert.match(esT1.stages[2].label, /Biblia Completa/i);

  const stpT2 = resolvePrintStageDescriptorsForTier({ lang: "stp", book: "MAT", chapter: 5, uiLocale: "es" });
  assert.equal(stpT2.tier, 2);
  assert.match(stpT2.stages[1].label, /Nuevo Testamento Completo/i);
  assert.match(stpT2.stages[2].label, /Cuaderno Bilingüe/i);

  const arpT3 = resolvePrintStageDescriptorsForTier({ lang: "arp", book: "LUK", chapter: 1, uiLocale: "en" });
  assert.equal(arpT3.tier, 3);
  assert.match(arpT3.stages[0].label, /Portion PDF/i);

  const tzmT4 = resolvePrintStageDescriptorsForTier({ lang: "tzm", book: "GEN", chapter: 1, uiLocale: "es" });
  assert.equal(tzmT4.tier, 4);
  assert.match(tzmT4.subline, /Cero Escritura inventada/i);
  assert.match(tzmT4.stages[2].label, /Ed\. 16/);
  assert.equal(tzmT4.stages[0].action, "dose1");
  assert.equal(tzmT4.stages[1].action, "open-print");

  const ribbonHtml = renderPrintStageRibbonHtml(esT1, "es");
  assert.match(ribbonHtml, /class="subtabs-bar print-stage-ribbon-row"/);
  assert.match(ribbonHtml, /role="tab"/);
  assert.match(ribbonHtml, /1\. PDF de este capítulo/);
});

test("SLICE_R13_03: print_guide_and_progress renders k/66 progress, cancel button, natural stages, and 3-step guide", () => {
  const progEs = renderTandaProgressCardHtml({
    active: true,
    completedBooks: 14,
    totalBooks: 66,
    currentBookCode: "PSA",
    editionLabel: "Pastoral 2col",
    estimatedMb: 4.2,
    cancellable: true,
    uiLocale: "es",
  });
  assert.match(progEs, /Libro 14\/66 \(PSA\)/);
  assert.match(progEs, /4\.2 MB/);
  assert.match(progEs, /id="btnCancelTandaPdfJob"/);
  assert.doesNotMatch(progEs, /\bstyle=/i);

  const cancelledEn = renderTandaProgressCardHtml({ active: false, cancelled: true, uiLocale: "en" });
  assert.match(cancelledEn, /data-progress-cancelled="true"/);
  assert.doesNotMatch(cancelledEn, /btnCancelTandaPdfJob/);

  const guideEs = renderPhysicalPrintGuideHtml("letter", "es");
  assert.match(guideEs, /Carta/);
  assert.match(guideEs, /voltear por borde corto/i);
  assert.doesNotMatch(guideEs, /Imposición 4N|Sauvola|creep|MTF/i);

  assert.equal(NATURAL_PRINT_STAGE_PRESETS.length, 4);
  const presetsT1 = renderNaturalStagePresetsHtml({ tier: 1, activePresetId: "nt27", uiLocale: "en" });
  assert.match(presetsT1, /4 Gospels/);
  assert.match(presetsT1, /New Testament \(27\)/);
  assert.match(presetsT1, /aria-pressed="true"/);

  const drawerPrintLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  assert.ok(drawerPrintLoc < 850, `SLICE-R13-03: drawer_print.js must be < 850 LOC, got ${drawerPrintLoc}`);
});

test("SLICE_R13_04_05: web/index.html retira #printFirstStageRibbon y consolida impresion 1-toque en dueno unico", async () => {
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const css = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");
  assert.match(indexHtml, /<h1[^>]*id="bibleMainHeading"[^>]*>Sagradas Escrituras<\/h1>/);
  assert.match(indexHtml, /id="bibleLivePreviewHint"/);
  assert.doesNotMatch(indexHtml, /id="printFirstStageRibbon"/, "#printFirstStageRibbon debe quedar retirado para mantener cromo movil <= 25%");
  assert.doesNotMatch(indexHtml, /id="btnQuickPrintStage"/, "#btnQuickPrintStage duplicado retirado en favor de #btnOpenPrintEditionsSheet");
  assert.match(indexHtml, /id="btnOpenPrintEditionsSheet"/);
  assert.match(indexHtml, /id="btnDose1Sheets"/);
  assert.ok(Buffer.byteLength(css, "utf8") < 60500, `mostrador.css must stay < 60.5 KB (got ${Buffer.byteLength(css, "utf8")})`);

  const { resolvePrintStageDescriptorsForTier } = await import("../../web/mostrador/print_stage_ribbon.js");
  const { resolvePrimaryUiIntent } = await import("../../web/mostrador/url_route_lens.js");
  assert.equal(resolvePrimaryUiIntent("print"), "print");
  assert.equal(typeof resolvePrintStageDescriptorsForTier, "function");
});

test("SLICE_R13_07: AbortController cancela dispatchTandaWorkerJob de forma determinista con AbortError", async () => {
  const { dispatchTandaWorkerJob } = await import("../../web/mostrador/bimodal_tanda_print.js");
  const ac = new AbortController();
  ac.abort();
  await assert.rejects(
    () => dispatchTandaWorkerJob({ lang: "es", book: "GEN", chapter: 1, verses: ["En el principio"] }, { signal: ac.signal }),
    (err) => err && err.name === "AbortError",
  );
});

test("SLICE_R13_08: renderDuplexAssistantCardHtml muestra guia de 3 pasos arriba del acordeon tecnico", async () => {
  const { renderDuplexAssistantCardHtml } = await import("../../web/mostrador/print_work_and_photocopy.js");
  const html = renderDuplexAssistantCardHtml({
    slug: "02_2col_pastoral",
    duplex: true,
    foliation: { paper: "letter", mode: "saddle_stitch", bindingEdge: "left", summary: "Cuadernillo 4N creep +0.35mm" },
    flipEdgeInfo: { edge: "short", labelEs: "borde corto", step2Text: "Sauvola k=0.25" },
    budgetSummary: "16 págs",
    isEn: false,
  });
  const guideIdx = html.indexOf('id="physicalPrintGuideCard"');
  const detailsIdx = html.indexOf('<details ');
  assert.ok(guideIdx >= 0 && detailsIdx > guideIdx, "La guía física de 3 pasos debe aparecer antes del acordeón de detalle");
  const visiblePrefix = html.slice(0, detailsIdx);
  assert.doesNotMatch(visiblePrefix, /Imposición 4N|Sauvola|creep/i);
  assert.match(html.slice(detailsIdx), /Sauvola|creep/i);
});

test("SLICE_EKO_EXIT_07: unified single-owner print CTA without redundant above-the-fold ribbon", async () => {
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /id="printFirstStageRibbon"/);
  assert.doesNotMatch(indexHtml, /id="btnStageRibbonShareOffline"/);
  assert.doesNotMatch(indexHtml, /class="print-stage-sub"/);
  assert.match(indexHtml, /id="btnOpenPrintEditionsSheet"/);

  const { resolvePrintStageDescriptorsForTier: resolveDesc } = await import("../../web/mostrador/print_stage_ribbon.js");
  const spec = resolveDesc({ lang: "es", book: "JHN", chapter: 1, uiLocale: "es" });
  assert.equal(spec.tier, 1);
  assert.equal(spec.stages[0].action, "dose1");
  assert.equal(spec.stages[1].action, "dose2");
});

test("S_UI77_10_zero_spanish_fallback_for_non_spanish_locales", async () => {
  const { applyStaticChromeTranslations } = await import("../../web/mostrador/chrome_static_i18n.js");
  const { renderFieldRefugeAndChecklistHtml } = await import("../../web/mostrador/print_work_and_photocopy.js");
  const { computeKindlePrintBudget } = await import("../../web/mostrador/dosis_editions_catalog.js");

  for (const loc of ["ar", "mya", "vie", "sw", "hau", "fa", "ko", "zh-Hans"]) {
    const desc = resolvePrintStageDescriptorsForTier({ lang: loc, book: "JHN", chapter: 1, uiLocale: loc });
    assert.doesNotMatch(desc.stages[0].label, /capítulo|porción|pasaje/i, `${loc} stage 1 leaked Spanish`);
    assert.doesNotMatch(desc.stages[2].label, /Biblia Completa|Cuaderno/i, `${loc} stage 3 leaked Spanish`);
    const ribbon = renderPrintStageRibbonHtml(desc, loc);
    assert.doesNotMatch(ribbon, /Etapas de impresión/i, `${loc} ribbon leaked Spanish`);
    const fieldHtml = renderFieldRefugeAndChecklistHtml(null, loc);
    assert.doesNotMatch(fieldHtml, /Refugio de Bolsillo|Anclas de las 4 hojas/i, `${loc} fieldHtml leaked Spanish`);
    const budget = computeKindlePrintBudget({ uiLocale: loc });
    assert.match(budget.summaryText, /\bpp\)/, `${loc} budget leaked págs`);

    const attrs = {};
    let ariaLabel = "";
    const fakeBtn = { textContent: "" };
    const fakeDoc = {
      documentElement: { setAttribute() {} },
      getElementById(id) {
        if (id === "sovereignWorkTabs") return { setAttribute(_k, v) { ariaLabel = v; } };
        if (id === "btnFelicesOpenInBible") return fakeBtn;
        return null;
      },
    };
    applyStaticChromeTranslations(fakeDoc, loc);
    assert.match(ariaLabel, /Three Works/, `${loc} chrome aria leaked Spanish`);
    assert.match(fakeBtn.textContent, /Open passage in The Bible/, `${loc} chrome button leaked Spanish`);
  }

  for (const esLoc of ["es", "es-MX"]) {
    const descEs = resolvePrintStageDescriptorsForTier({ lang: "es", book: "JHN", chapter: 1, uiLocale: esLoc });
    assert.match(descEs.stages[0].label, /PDF de este capítulo/);
  }
});

test("S_C77_09_11_print_shop_guide_progress_and_diglossic_stacked_mobile", async () => {
  const { renderPhysicalPrintGuideHtml, renderTandaProgressCardHtml, renderNaturalStagePresetsHtml } = await import("../../web/mostrador/print_guide_and_progress.js");
  const { renderProgressiveTwoStrataDiglossicBridge } = await import("../../web/mostrador/diglossic_chapter_renderer.js");

  for (const loc of ["ar", "mya", "sw", "hau", "fr", "en"]) {
    const g = renderPhysicalPrintGuideHtml("a4", loc);
    assert.doesNotMatch(g, /Guía para Papelería|elige/i, `${loc} guide leaked Spanish`);
    assert.match(g, /data-print-guide-mode="simplex-first"/);
    assert.match(g, /1-sided/i);
    const p = renderTandaProgressCardHtml({ active: true, completedBooks: 3, totalBooks: 66, uiLocale: loc });
    assert.doesNotMatch(p, /Armando PDF|Cancelar/i, `${loc} progress leaked Spanish`);
    const s = renderNaturalStagePresetsHtml({ tier: 1, uiLocale: loc });
    assert.doesNotMatch(s, /Etapas listas para imprimir/i, `${loc} presets leaked Spanish`);
  }
  const gEs = renderPhysicalPrintGuideHtml("letter", "es");
  assert.match(gEs, /1\. Elige papel: Carta/);
  assert.match(gEs, /2\. Modo papelería directo: imprime a 1 cara/);

  const bridgeHtml = renderProgressiveTwoStrataDiglossicBridge({
    lang: "stp",
    book: "JHN",
    chapter: 1,
    bridgeLang: "es",
    uiLocale: "en",
    maternalVerses: { "1": "Text stp" },
    bridgeVerses: { "1": "Text es" },
  });
  assert.match(bridgeHtml, /data-mobile-layout="stacked-verse-pair"/);
  assert.match(bridgeHtml, /data-min-cpl="38"/);
  assert.match(bridgeHtml, /Reading edition/);
  assert.doesNotMatch(bridgeHtml, /Edición de lectura|Referencia/);
});

test("S_C77B_04_bridge_uiLocale_propagation_and_mobile_stacked_css", async () => {
  const { renderChapterPreviewHtml } = await import("../../web/mostrador/bridge_and_chapter.js");
  const fs = await import("node:fs");
  const html = renderChapterPreviewHtml(
    "JHN",
    1,
    "stp",
    { verses: { "1": "Text stp" } },
    { locale: "en" },
    {
      uiLocale: "en",
      diglossicBridge: {
        bridgeLang: "es",
        maternalVerses: { "1": "Text stp" },
        bridgeVerses: { "1": "Text es" },
      },
    },
  );
  assert.match(html, /data-mobile-layout="stacked-verse-pair"/);
  assert.match(html, /Reading edition/);
  assert.doesNotMatch(html, /Edición de lectura/);
  const css = fs.readFileSync(new URL("../../styles/chrome_and_reading.src.css", import.meta.url), "utf8");
  assert.match(css, /\[data-mobile-layout="stacked-verse-pair"\]/);
  assert.match(css, /flex-direction:\s*column/);
});

test("SLICE_H17B_02: archive_full_editions y contorno vectorial se exponen limpiamente en Impresion", async () => {
  const { renderArchiveFullEditionsSummaryHtml, renderPrintContourPreviewSectionHtml } = await import("../../web/mostrador/print_page_contour_preview.js");
  const archiveHtml = renderArchiveFullEditionsSummaryHtml({ editions: [{ lang: "es", title: "Biblia 2col", url: "pdf/es/" }] }, "es", "es");
  assert.match(archiveHtml, /<details id="printArchiveFullEditionsDetails"/);
  assert.match(archiveHtml, /262 catálogo/);
  assert.match(archiveHtml, /Biblia 2col/);
  assert.doesNotMatch(archiveHtml, /\bstyle="/i);
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const drawerPrintSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8");
  assert.doesNotMatch(indexHtml, /id="bibleEditionsCatalogGrid"/);
  assert.match(drawerPrintSrc, /editionObjectUrls/);
  const contourHtml = renderPrintContourPreviewSectionHtml({ uiLocale: "es" });
  assert.match(contourHtml, /id="printContourPreviewSection"/);
  assert.doesNotMatch(contourHtml, /\bstyle="/i);
});

test("SLICE_HIG4_B05: Worker RPC EXTRACT_GLYPH_CONTOURS transfiere f32Buffer y terminate() rechaza sin fugas", async () => {
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { handleExtractGlyphContoursRpc, dispatchGlyphContoursWorkerRpc } = await import("../../web/mostrador/tanda_print_worker.js");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "web/assets/fonts/CharisSIL-Regular.ttf")));
  const resRpc = await handleExtractGlyphContoursRpc({ reqId: "req-1", codepoint: 65, fontBytes, wasmBytes });
  assert.equal(resRpc.type, "glyph-contours-ready");
  assert.equal(resRpc.mode, "wasm-contours");
  assert.ok(resRpc.f32Buffer instanceof ArrayBuffer);
  assert.ok(resRpc.byteLength >= 32);

  // Round-trip mock worker with transferable
  const listeners = new Map();
  const mockWorker = {
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    removeEventListener(type, fn) {
      const list = listeners.get(type) || [];
      const idx = list.indexOf(fn);
      if (idx >= 0) list.splice(idx, 1);
    },
    async postMessage(msg) {
      const reply = await handleExtractGlyphContoursRpc({ ...msg, wasmBytes });
      for (const fn of [...(listeners.get("message") || [])]) fn({ data: reply });
    },
    terminate() {},
  };
  const roundTrip = await dispatchGlyphContoursWorkerRpc(mockWorker, { fontBytes, wasmBytes, codepoint: 66 });
  assert.equal(roundTrip.mode, "wasm-contours");
  assert.ok(roundTrip.contourBytes instanceof Uint8Array && roundTrip.contourBytes.byteLength >= 32);

  // Terminate mid-flight must deterministically reject with AbortError
  const hangWorker = {
    addEventListener(type, fn) {
      if (!listeners.has(`h_${type}`)) listeners.set(`h_${type}`, []);
      listeners.get(`h_${type}`).push(fn);
    },
    removeEventListener() {},
    postMessage() {},
    terminate() {},
  };
  const pending = dispatchGlyphContoursWorkerRpc(hangWorker, { fontBytes, wasmBytes, codepoint: 67, timeoutMs: 5000 });
  hangWorker.terminate();
  await assert.rejects(() => pending, (err) => err && err.name === "AbortError");
});

test("SLICE_MA_A04_A05: createLazyPrintContourWorkerBridge precarga TTF + Worker vivo y 05_interlineal_estudio es fail-closed sin cargándose", async () => {
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { createLazyPrintContourWorkerBridge } = await import("../../web/mostrador/print_contour_worker_bridge.js");
  const { handleExtractGlyphContoursRpc } = await import("../../web/mostrador/tanda_print_worker.js");
  const { resolveEditionSubstrateForProfile } = await import("../../web/mostrador/print_config_projector.js");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/ekovoz_typeset_worker.wasm")));
  const fontDisk = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "web/assets/fonts/CharisSIL-Regular.ttf")));
  const state = {};
  class LiveTestWorker {
    constructor() { this.listeners = new Map(); }
    addEventListener(type, fn) {
      if (!this.listeners.has(type)) this.listeners.set(type, []);
      this.listeners.get(type).push(fn);
    }
    removeEventListener(type, fn) {
      const arr = this.listeners.get(type) || [];
      const i = arr.indexOf(fn);
      if (i >= 0) arr.splice(i, 1);
    }
    async postMessage(msg) {
      const reply = await handleExtractGlyphContoursRpc({ ...msg, wasmBytes });
      for (const fn of [...(this.listeners.get("message") || [])]) fn({ data: reply });
    }
    terminate() {}
  }
  const bridge = createLazyPrintContourWorkerBridge({
    state,
    WorkerCtor: LiveTestWorker,
    fetchImpl: async () => ({ ok: true, async arrayBuffer() { return fontDisk.buffer; } }),
  });
  const out = await bridge({ codepoint: 65, wasmBytes });
  assert.equal(out.mode, "wasm-contours");
  assert.ok(state.activePrintTtfBytes instanceof Uint8Array && state.activePrintTtfBytes.byteLength >= 64);

  await assert.rejects(
    () => resolveEditionSubstrateForProfile("05_interlineal_estudio", {
      state: { lastNavResult: { chapter: { verses: { "1": "En el principio" } } } },
      dataLayer: { loadChapterMatrix: async () => ({ rows: [] }) },
      activeBook: "GEN",
      activeChapter: 1,
    }),
    /TIER0_MATRIX_UNAVAILABLE/,
  );
});
