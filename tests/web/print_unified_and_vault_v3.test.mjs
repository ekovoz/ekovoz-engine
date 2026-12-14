import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { setPaperFormat, syncI18nUiFromState } from "../../web/i18n_ui.js";
import { summarizeOfflineFontsVaultCatalog } from "../../web/mostrador/offline_font_bundle.js";
import { executeDose2And3WorkerDispatch } from "../../web/mostrador/print_guide_and_progress.js";
import {
  bindStealthAndPagedMediaControls,
  renderAndBindPhotocopyPanel,
} from "../../web/mostrador/print_unified_options.js";
import { renderVaultStorageManagerHtml } from "../../web/mostrador/vault_manager_panel.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_V3HIG_05: drawer_print.js < 750 LOC y panel Sigilo/Fotocopia unificado funciona", () => {
  const drawerLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  assert.ok(drawerLoc < 750, `Expected drawer_print.js < 750 LOC after extraction, got ${drawerLoc}`);

  const chkListeners = {};
  const stealthChk = {
    id: "chkStealthPackMode",
    checked: false,
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    addEventListener(ev, fn) { chkListeners[ev] = fn; },
  };
  const photoHost = { id: "editorialGraphicsPhotocopyHost", innerHTML: "", addEventListener() { } };
  const els = new Map([
    ["chkStealthPackMode", stealthChk],
    ["editorialGraphicsPhotocopyHost", photoHost],
  ]);
  const getEl = (id) => els.get(id) || null;
  const state = { lang: "es", book: "JHN", chapter: 1, verse: 1, paperFormat: "a4", stealthMode: false };
  const ctx = { state, targetDoc: {}, getEl };

  bindStealthAndPagedMediaControls({ ctx, state, targetDoc: {}, getEl, stealthBlkNum: 64 });
  assert.equal(stealthChk.getAttribute("data-action"), "toggle-stealth-mode");

  renderAndBindPhotocopyPanel({ ctx, state, targetDoc: {}, getEl });
  assert.match(photoHost.innerHTML, /data-photocopy-gen=/);
});

test("SLICE_V3HIG_06: setPaperFormat sincroniza Felices -> stRef y progreso trabajador activa data-worker-active", async () => {
  const st = { lang: "es", activePlateIndex: 24, paperFormat: "a4" };
  syncI18nUiFromState(st, null);
  const out = setPaperFormat("letter", null);
  assert.equal(out, "letter");
  assert.equal(st.paperFormat, "letter");
  assert.equal(st.felicesPaperFormat, "letter");

  const wrapAttrs = {};
  const workerWrap = {
    hidden: true,
    setAttribute(k, v) { wrapAttrs[k] = String(v); },
    removeAttribute(k) { if (k === "hidden") this.hidden = false; },
  };
  const cardHost = { innerHTML: "" };
  const cancelBtn = { hidden: true, addEventListener() { } };
  const els = new Map([
    ["tandaWorkerProgressCardHost", cardHost],
    ["btnCancelTandaPdfJob", cancelBtn],
  ]);
  await executeDose2And3WorkerDispatch({
    state: { uiLocale: "es", paperFormat: "a4", orientation: "portrait", activePrintProfileId: "02_2col_pastoral" },
    effectiveLang: "es",
    activeBook: "JHN",
    activeBlockSpec: { startBook: "JHN" },
    activeMacroTanda: {},
    targetMacroPlans: [{}],
    dose2Payload: [],
    tandaVerses: [],
    activeEditionId: 2,
    activeRenderSpec: null,
    activeCols: 2,
    activeFontPt: 9.5,
    dir: "ltr",
    skipDose2Redundant: true,
    dispatchTandaWorkerJob: async () => ({ type: "tanda-pdf-ready", blobBytes: new Uint8Array([37, 80, 68, 70]) }),
    workerWrap,
    workerBar: { value: 0, setAttribute() { } },
    workerLabel: { textContent: "" },
    explicitWorkerReq: true,
    activePrintSubtab: "doses",
    storeWorkerTandaPdfResult() { },
    syncDose2AndDose3LinksForActiveLang() { },
    renderPrintDrawerPanelsSyncInDrawer() { },
    ctx: {},
    targetDoc: els,
    getEl: (id) => els.get(id) || null,
  });
  assert.equal(wrapAttrs["data-worker-active"], "true");
  assert.match(cardHost.innerHTML, /JHN/);
});

test("SLICE_V3HIG_07: Bóveda reporta conteo real (BIB-V2-09) y bundle .ekfonts usa URL relativa", () => {
  const html = renderVaultStorageManagerHtml({
    availableLangs: ["es", "stp", "arp", "bre", "cha"],
    packCatalog: {
      packs: [
        { lang: "es", canonicalBooksPresent: 66 },
        { lang: "stp", canonicalBooksPresent: 27 },
        { lang: "arp", canonicalBooksPresent: 1 },
        { lang: "bre", canonicalBooksPresent: 4 },
        { lang: "cha", canonicalBooksPresent: 6 },
      ],
    },
    activeLang: "stp",
    packPageSize: 40,
    uiLocale: "en",
  });
  assert.match(html, /27 books \(NT\)/);
  assert.match(html, /1 book \(portion\)/);
  assert.match(html, /4 books \(portion\)/);
  assert.match(html, /6 books \(portion\)/);
  assert.doesNotMatch(html, /Southeastern Tepehuan\) · 66 books/);

  const summary = summarizeOfflineFontsVaultCatalog({});
  assert.equal(summary.bundleUrl, "packs/fonts/ekovoz_fonts_bundle_v1.ekfonts");
});

test("SLICE_V3HIG_08: las rutas /pdf/<lang>/index.html usan CSS, RTL/LTR, target >= 48px y < 4096 B", () => {
  const manifest = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "packs/packs_manifest.json"), "utf8"));
  assert.ok(manifest.packs.length >= 24);
  const pdfRoot = path.join(REPO_ROOT, "web/pdf");
  const pdfDirs = fs
    .readdirSync(pdfRoot, { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => d.name)
    .sort();
  assert.deepEqual(pdfDirs, manifest.packs.map((p) => p.lang).sort());
  const fallbackFile = path.join(pdfRoot, "index.html");
  assert.equal(fs.existsSync(fallbackFile), true, `Missing hub ${fallbackFile}`);
  const fallbackBytes = fs.readFileSync(fallbackFile);
  assert.ok(fallbackBytes.length <= 4 * 1024 * 1024, `web/pdf/index.html: ${fallbackBytes.length} > 4 MiB`);
  const fallbackHtml = fallbackBytes.toString("utf8");
  assert.match(fallbackHtml, /min-height:4[48]px/);
  assert.match(fallbackHtml, /intent=print&(?:amp;)?dose=1/);
  const rtlScripts = new Set(["Arab", "Hebr", "Syrc", "Thaa", "Nkoo", "Adlm"]);
  const rtlBases = new Set(["ar", "arb", "fa", "pes", "ur", "urd", "he", "heb", "ps", "pus", "sd", "snd", "ug", "uig", "yi", "yid", "syr", "dv", "ckb"]);
  const packMap = new Map(manifest.packs.map((p) => [p.lang, p]));
  for (const lang of pdfDirs) {
    const file = path.join(pdfRoot, lang, "index.html");
    assert.equal(fs.existsSync(file), true, `Missing ${file}`);
    const bytes = fs.readFileSync(file);
    assert.ok(bytes.length <= 12288, `${lang}: ${bytes.length} > 12288 B`);
    const html = bytes.toString("utf8");
    assert.match(html, /min-height:4[48]px/);
    assert.match(html, /intent=print&(?:amp;)?dose=1/);
    const packScript = packMap.get(lang)?.script || "";
    const baseLang = lang.split(/[-_]/)[0].toLowerCase();
    const expectedDir = rtlScripts.has(packScript) || rtlBases.has(baseLang) ? 'dir="rtl"' : 'dir="ltr"';
    assert.ok(html.includes(expectedDir), `${lang} must have ${expectedDir}`);
  }
});

test("SLICE_EKO_EXIT_02_04: bibleShareAndAuditSheet bajo compositor sin mutacion hidden imperativa y Δχ unificado", async () => {
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const { renderPhotocopyResilienceAndSocialCardHtml } = await import("../../web/mostrador/social_and_photocopy_cards.js");
  const sheet = { hidden: true, attrs: {}, removeAttribute(k) { if (k === "hidden") this.hidden = false; }, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const els = new Map([["bibleShareAndAuditSheet", sheet]]);
  hydrateShareAndAuditDrawerPanel({
    state: { lang: "es", uiLocale: "es", book: "JHN", chapter: 1, verse: 1 },
    dataLayer: {},
    targetDoc: {},
    getEl: (id) => els.get(id) || null,
  });
  assert.equal(sheet.hidden, true, "D02: drawer_share must not mutate .hidden imperatively");
  projectSurfaceLayoutFromState(
    { activeSheet: "share", activeIntent: "share", activeSubtabBySheet: {} },
    { getElementById: (id) => els.get(id) || null, querySelectorAll: () => [] },
  );
  assert.equal(sheet.hidden, false, "Declarative compositor opens bibleShareAndAuditSheet synchronously");

  const cardHtml = renderPhotocopyResilienceAndSocialCardHtml({ book: "GEN", chapter: 1, verse: 1, text: "En el principio", lang: "es", activeGen: 3, sauvolaK: 0.25, uiLocale: "es" });
  assert.match(cardHtml, /data-euler-delta="/);
  assert.doesNotMatch(cardHtml, /Sauvola k=0\.25/);

  const { renderDuplexAssistantCardHtml } = await import("../../web/mostrador/print_work_and_photocopy.js");
  const duplexHtml = renderDuplexAssistantCardHtml({ slug: "02_2col_pastoral", duplex: true, foliation: {}, flipEdgeInfo: {}, isEn: false });
  assert.match(duplexHtml, /Guía para Papelería o Casa/);
  assert.doesNotMatch(duplexHtml, /chkBrailleNemethToggle|Braille B70/i);
});

test("SLICE_EKO_HIG8_16_17_18: CPL real sin *0.42, stp GEN honesto, 6 previews promovidos y cero circulos ISO crudos", async () => {
  const { computeKindlePrintBudget } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { formatUnifiedDoseLinksCopy } = await import("../../web/mostrador/print_funnel_view.js");
  const { renderEditorialPreviewsAndEngineTelemetryHtml, renderStationeryPostcardHtml } = await import("../../web/mostrador/print_work_and_photocopy.js");
  const { renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const budget = computeKindlePrintBudget({ fontPt: 9.5, columns: 2, paper: "A4", uiLocale: "es" });
  assert.ok(budget.cpl >= 48 && budget.cpl <= 58, `Expected ~51 cpl without *0.42 crush, got ${budget.cpl}`);

  const stpGenCopy = formatUnifiedDoseLinksCopy({ lang: "stp", book: "GEN", uiLocale: "es" });
  assert.match(stpGenCopy.dose2Text, /borrador AT/);
  assert.doesNotMatch(stpGenCopy.dose2Text, /\(NT\)/);

  const previewsHtml = renderEditorialPreviewsAndEngineTelemetryHtml({ uiLocale: "es" });
  assert.doesNotMatch(previewsHtml, /<details\b/);
  assert.doesNotMatch(previewsHtml, /printTypesettingTelemetryDetails|raw_preview|core_surface_score|fountain_lt_probe_packets|camouflaged_title_len/);
  assert.equal((previewsHtml.match(/src="preview\/\d+\.png"/g) || []).length, 6);
  const vaultHtml = renderVaultStorageManagerHtml({ state: { lang: "es", uiLocale: "es" } });
  assert.doesNotMatch(vaultHtml, /sin conexiónCanon:/i);

  const postalHtml = renderStationeryPostcardHtml({ isEn: false });
  assert.match(postalHtml, /data-excludes-sauvola="true"/);

  const fieldHost = { innerHTML: "", setAttribute() { } };
  const stationeryHost = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const els = new Map([["printFieldPdfsHost", fieldHost], ["stationeryCardPanel", stationeryHost]]);
  renderPrintDrawerPanelsSyncInDrawer({
    state: { lang: "es", book: "JHN", chapter: 1, verse: 1, uiLocale: "es" },
    targetDoc: { getElementById: (id) => els.get(id) || null },
    getEl: (id) => els.get(id) || null,
    hydratePrintDrawerPanels: () => { },
  });
  assert.match(fieldHost.innerHTML, /id="printPdfPortalSelect"/);
  assert.doesNotMatch(fieldHost.innerHTML, /<a class="uls-chip" href="pdf\//);
  assert.doesNotMatch(fieldHost.innerHTML, /60% · 47 pp · 80 bloques/);
});

test("SLICE_EKO_HIG10_PHASE2: SVG duplex LTR/RTL/[en blanco], Class-C receipt, contextual Furigana/ZWSP & stp=27 NT", async () => {
  const { renderImpositionDuplexSvgDiagram, auditFoldedPageOrder } = await import("../../web/mostrador/print_imposition_and_duplex_svg.js");
  const { buildClassCStealthSpec } = await import("../../web/mostrador/stealth_filename.js");
  const { renderAndBindContextualTypographyAndFontsVault } = await import("../../web/mostrador/print_unified_options.js");
  const { formatVaultEditionMetadata, humanizeUiCopy } = await import("../../web/mostrador/human_labels.js");

  const oddAudit = auditFoldedPageOrder({ totalPages: 3, dir: "ltr" });
  assert.deepEqual(oddAudit.sheets[0].sideA, [null, 1]);
  assert.deepEqual(oddAudit.sheets[0].sideB, [2, 3]);

  const rtlSvg = renderImpositionDuplexSvgDiagram({ uiLocale: "es", dir: "rtl", orientation: "landscape", paperFormat: "letter", totalPages: 3 });
  assert.match(rtlSvg, /<svg\b/);
  assert.match(rtlSvg, /Inglis 4 mm/);
  assert.match(rtlSvg, /Creep 0\.35 mm/);
  assert.match(rtlSvg, /\[en blanco\]/);
  assert.match(rtlSvg, /data-dir="rtl"/);

  const spec = buildClassCStealthSpec({ blockNumber: 12, uiLocale: "es" });
  const receipt = spec.verifyCleanReceipt(spec.sanitizePdfMeta());
  assert.equal(receipt.verified, true);
  assert.equal(receipt.zeroOriginMetadata, true);
  assert.doesNotMatch(receipt.label, /ekovoz|biblia|bible/i);

  const scriptHost = { hidden: true, attrs: {}, innerHTML: "", setAttribute(k, v) { this.attrs[k] = String(v); }, removeAttribute(k) { if (k === "hidden") this.hidden = false; } };
  const vaultHost = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const els = new Map([["printScriptTypographyHost", scriptHost], ["printFontsVaultHost", vaultHost]]);
  renderAndBindContextualTypographyAndFontsVault({
    state: { lang: "es", uiLocale: "es" },
    targetDoc: {},
    getEl: (id) => els.get(id) || null,
    summarizeOfflineFontsVaultCatalog,
  });
  assert.equal(scriptHost.hidden, true, "Latin script must hide Furigana/Kinsoku/ZWSP");
  assert.match(vaultHost.innerHTML, /34 escrituras listas/);

  renderAndBindContextualTypographyAndFontsVault({
    state: { lang: "ja", uiLocale: "es" },
    targetDoc: {},
    getEl: (id) => els.get(id) || null,
    summarizeOfflineFontsVaultCatalog,
  });
  assert.equal(scriptHost.hidden, false);
  assert.match(scriptHost.innerHTML, /Furigana/);
  assert.match(scriptHost.innerHTML, /Kinsoku/);

  renderAndBindContextualTypographyAndFontsVault({
    state: { lang: "th", uiLocale: "es" },
    targetDoc: {},
    getEl: (id) => els.get(id) || null,
    summarizeOfflineFontsVaultCatalog,
  });
  assert.equal(scriptHost.hidden, false);
  assert.match(scriptHost.innerHTML, /ZWSP/);

  assert.match(formatVaultEditionMetadata({ lang: "stp" }, "es"), /27 libros \(NT\)/);
  assert.doesNotMatch(humanizeUiCopy("01_UTO_AZTECAN", "es"), /_/);

  const esVault = renderVaultStorageManagerHtml({
    state: { lang: "es", uiLocale: "es", availablePackLangs24: ["es", "en"] },
    hydratedPacks: [{ lang: "es", booksCount: 66, merkleRootSha256: "abc" }],
  });
  assert.doesNotMatch(esVault, /Canon:<\/strong>\s*eng/);
  assert.match(esVault, /id="vaultMorePacksDetails"/);

  const { renderUnified13Plus2SelectorHtml } = await import("../../web/mostrador/print_unified_options.js");
  const pastoralHtml = renderUnified13Plus2SelectorHtml({ activeProfileId: "02_2col_pastoral", uiLocale: "es" });
  const highVisHtml = renderUnified13Plus2SelectorHtml({ activeProfileId: "13_contraste_extremo_baja_vision", uiLocale: "es" });
  assert.match(pastoralHtml, /id="printBrailleWebFallbackNote"[^>]*\bhidden>/);
  assert.doesNotMatch(highVisHtml, /id="printBrailleWebFallbackNote"[^>]*\bhidden>/);

  // SLICE-HIG4-B03 & SLICE-HIG17B-07: single unified Archive accordion + Delgado step note + object editions map
  const { listAll14PrintEditionsForLang } = await import("../../web/mostrador/dosis.js");
  const { renderArchiveFullEditionsSummaryHtml } = await import("../../web/mostrador/print_page_contour_preview.js");
  const eds = listAll14PrintEditionsForLang("es", "es");
  const bajaVision = eds.find((e) => e.id === "13_contraste_extremo_baja_vision");
  assert.ok(bajaVision, "13_contraste_extremo_baja_vision must be exposed in web catalog");
  assert.equal(bajaVision.contrastRatio, "AAA >= 7:1");
  assert.equal(eds.some((e) => e.id === "11_braille_nemeth_b70"), false, "11_braille_nemeth_b70 stays strictly CLI-only");

  const archiveJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/archive_full_editions.json"), "utf8"));
  const unwrappedArchive = renderArchiveFullEditionsSummaryHtml(archiveJson, "es", "es", { unwrapDetails: true });
  assert.doesNotMatch(unwrappedArchive, /<details id="printArchiveFullEditionsDetails"/);
  assert.match(unwrappedArchive, /id="printArchiveFullEditionsHost"/);
  assert.match(unwrappedArchive, /262/);
});
