import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/i18n_ui.js";
import * as _imp6 from "../../web/mostrador/drawer_share.js";
import * as _imp7 from "../../web/mostrador/print_guide_and_imposition.js";
import * as _imp8 from "../../web/mostrador/dosis.js";
import * as _imp9 from "../../web/mostrador/vault_and_offline_library.js";
import * as _imp10 from "../../web/mostrador/dosis_editions_catalog.js";
import * as _imp11 from "../../web/mostrador/dosis_profiles_and_fonts.js";
import * as _imp12 from "../../web/datos/sauvola_oracle.js";
import * as _imp13 from "../../web/datos/typography_lab.js";
import * as _imp14 from "../../web/mostrador/offline_mesh.js";
import * as _imp15 from "../../web/mostrador/ekpack_binary_codec.js";
import * as _imp16 from "../../web/mostrador/drawer_print.js";

// === [print_unified_and_vault_v3.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { setPaperFormat, syncI18nUiFromState } = _imp5;
const { summarizeOfflineFontsVaultCatalog } = _imp6;
const { executeDose2And3WorkerDispatch } = _imp7;
const { bindStealthAndPagedMediaControls, renderAndBindPhotocopyPanel } = _imp8;
const { renderVaultStorageManagerHtml } = _imp9;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_V3HIG_05: drawer_print.js <= 1400 LOC y panel Sigilo/Fotocopia unificado funciona", () => {
  const drawerLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  assert.ok(drawerLoc <= 1400, `Expected drawer_print.js <= 1400 LOC after extraction, got ${drawerLoc}`);

  const chkListeners = {};
  const stealthChk = {
    id: "chkStealthPackMode",
    checked: false,
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    addEventListener(ev, fn) { chkListeners[ev] = fn; },
  };
  const badgeEl = {
    id: "biblePhotocopySimBadge",
    textContent: "",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
  };
  const els = new Map([
    ["chkStealthPackMode", stealthChk],
    ["biblePhotocopySimBadge", badgeEl],
  ]);
  const getEl = (id) => els.get(id) || null;
  const state = { lang: "es", book: "JHN", chapter: 1, verse: 1, paperFormat: "a4", stealthMode: false };
  const ctx = { state, targetDoc: {}, getEl };

  bindStealthAndPagedMediaControls({ ctx, state, targetDoc: {}, getEl, stealthBlkNum: 64 });
  assert.equal(stealthChk.getAttribute("data-action"), "toggle-stealth-mode");

  renderAndBindPhotocopyPanel({ ctx, state, targetDoc: {}, getEl });
  assert.match(badgeEl.getAttribute("data-photocopy-gen") || "", /^\d+$/);
  assert.match(badgeEl.textContent, /Trazo limpio legible para fotocopias/i);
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
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const { renderPhotocopyResilienceAndSocialCardHtml } = await import("../../web/datos/typography_lab.js");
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

  const { renderDuplexAssistantCardHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const duplexHtml = renderDuplexAssistantCardHtml({ slug: "02_2col_pastoral", duplex: true, foliation: {}, flipEdgeInfo: {}, isEn: false });
  assert.match(duplexHtml, /Guía para Papelería o Casa/);
  assert.doesNotMatch(duplexHtml, /chkBrailleNemethToggle|Braille B70/i);
});

test("SLICE_EKO_HIG8_16_17_18: CPL real sin *0.42, stp GEN honesto, 6 previews promovidos y cero circulos ISO crudos", async () => {
  const { computeKindlePrintBudget } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { formatUnifiedDoseLinksCopy } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { renderEditorialPreviewsAndEngineTelemetryHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const budget = computeKindlePrintBudget({ fontPt: 9.5, columns: 2, paper: "A4", uiLocale: "es" });
  assert.ok(budget.cpl >= 48 && budget.cpl <= 58, `Expected ~51 cpl without *0.42 crush, got ${budget.cpl}`);

  const stpGenCopy = formatUnifiedDoseLinksCopy({ lang: "stp", book: "GEN", uiLocale: "es" });
  assert.match(stpGenCopy.dose2Text, /borrador AT/);
  assert.doesNotMatch(stpGenCopy.dose2Text, /\(NT\)/);

  const previewsHtml = renderEditorialPreviewsAndEngineTelemetryHtml({ uiLocale: "es" });
  assert.doesNotMatch(previewsHtml, /<details\b/);
  assert.doesNotMatch(previewsHtml, /printTypesettingTelemetryDetails|raw_preview|core_surface_score|fountain_lt_probe_packets|camouflaged_title_len/);
  assert.equal((previewsHtml.match(/src="preview\/\d+\.png"/g) || []).length, 0, "Zero broken preview/*.png 404 refs (SLICE-EKO-B08)");
  assert.match(previewsHtml, /data-preview-plates="0"/);
  const vaultHtml = renderVaultStorageManagerHtml({ state: { lang: "es", uiLocale: "es" } });
  assert.doesNotMatch(vaultHtml, /sin conexiónCanon:/i);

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
  const { renderImpositionDuplexSvgDiagram, auditFoldedPageOrder } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { buildClassCStealthSpec } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { renderAndBindContextualTypographyAndFontsVault } = await import("../../web/mostrador/dosis.js");
  const { formatVaultEditionMetadata, humanizeUiCopy } = await import("../../web/mostrador/i18n.js");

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

  const { renderUnified13Plus2SelectorHtml } = await import("../../web/mostrador/dosis.js");
  const pastoralHtml = renderUnified13Plus2SelectorHtml({ activeProfileId: "02_2col_pastoral", uiLocale: "es" });
  const highVisHtml = renderUnified13Plus2SelectorHtml({ activeProfileId: "13_contraste_extremo_baja_vision", uiLocale: "es" });
  assert.match(pastoralHtml, /id="printBrailleWebFallbackNote"[^>]*\bhidden>/);
  assert.doesNotMatch(highVisHtml, /id="printBrailleWebFallbackNote"[^>]*\bhidden>/);

  // SLICE-HIG4-B03 & SLICE-HIG17B-07: single unified Archive accordion + Delgado step note + object editions map
  const { listAll14PrintEditionsForLang } = await import("../../web/mostrador/dosis.js");
  const { renderArchiveFullEditionsSummaryHtml } = await import("../../web/mostrador/dosis_editions_catalog.js");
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
}

// === [print_first_stage_r13.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { renderNaturalStagePresetsHtml, renderPhysicalPrintGuideHtml, renderTandaProgressCardHtml } = _imp7;
const { NATURAL_PRINT_STAGE_PRESETS, renderPrintStageRibbonHtml, resolveCorpusPrintTier, resolvePrintStageDescriptorsForTier } = _imp10;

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
  assert.ok(drawerPrintLoc <= 1400, `SLICE-R13-03: drawer_print.js must be <= 1400 LOC, got ${drawerPrintLoc}`);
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

  const { resolvePrintStageDescriptorsForTier } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { resolvePrimaryUiIntent } = await import("../../web/mostrador/boot.js");
  assert.equal(resolvePrimaryUiIntent("print"), "print");
  assert.equal(typeof resolvePrintStageDescriptorsForTier, "function");
});

test("SLICE_R13_07: AbortController cancela dispatchTandaWorkerJob de forma determinista con AbortError", async () => {
  const { dispatchTandaWorkerJob } = await import("../../web/mostrador/dosis.js");
  const ac = new AbortController();
  ac.abort();
  await assert.rejects(
    () => dispatchTandaWorkerJob({ lang: "es", book: "GEN", chapter: 1, verses: ["En el principio"] }, { signal: ac.signal }),
    (err) => err && err.name === "AbortError",
  );
});

test("SLICE_R13_08: renderDuplexAssistantCardHtml muestra guia de 3 pasos arriba del acordeon tecnico", async () => {
  const { renderDuplexAssistantCardHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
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

  const { resolvePrintStageDescriptorsForTier: resolveDesc } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const spec = resolveDesc({ lang: "es", book: "JHN", chapter: 1, uiLocale: "es" });
  assert.equal(spec.tier, 1);
  assert.equal(spec.stages[0].action, "dose1");
  assert.equal(spec.stages[1].action, "dose2");
});

test("S_UI77_10_zero_spanish_fallback_for_non_spanish_locales", async () => {
  const { applyStaticChromeTranslations } = await import("../../web/mostrador/drawer_print.js");
  const { renderFieldRefugeAndChecklistHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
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
  const { renderPhysicalPrintGuideHtml, renderTandaProgressCardHtml, renderNaturalStagePresetsHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { renderProgressiveTwoStrataDiglossicBridge } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");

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
  const { renderArchiveFullEditionsSummaryHtml } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { renderPrintContourPreviewSectionHtml } = await import("../../web/datos/typography_lab.js");
  const archiveHtml = renderArchiveFullEditionsSummaryHtml({ editions: [{ lang: "es", title: "Biblia 2col", url: "pdf/es/" }] }, "es", "es");
  assert.match(archiveHtml, /<div id="printArchiveFullEditionsHost"/);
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
  const { handleExtractGlyphContoursRpc, dispatchGlyphContoursWorkerRpc } = await import("../../web/mostrador/print_guide_and_imposition.js");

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
  const { createLazyPrintContourWorkerBridge } = await import("../../web/datos/typography_lab.js");
  const { handleExtractGlyphContoursRpc } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { resolveEditionSubstrateForProfile } = await import("../../web/mostrador/drawer_print.js");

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
}

// === [vault_idb_v2ld.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { CANONICAL_ECO_PACKS_MANIFEST, STORED_ECO_PACKS, commitVerifiedPackToIndexedDb, ensureVaultHydrated, hydratePacksFromIndexedDb, listPacksFromIndexedDbAsync, sliceVaultEkpackRange, verifyAndStoreEcoPack } = _imp14;
const { computeEcoPackCrc32Hex } = _imp15;
const { listPacksFromIndexedDb } = _imp16;
const { IDB_STORE_BOOKS, IDB_STORE_PACKS, deleteRecordFromIndexedDb, listRecordsFromIndexedDb, readCachedBookFromVault, resetVaultDbCache, sliceBlobRangeBytes, writeCachedBookToVaultWithLru, writeRecordToIndexedDb } = _imp9;

const WEB_DIR = fileURLToPath(new URL("../../web", import.meta.url));

function createStrictAcidMockIndexedDb() {
  const storeMap = new Map();
  let autoCommit = true;
  let pendingComplete = null;
  const mockIdb = {
    storeMap,
    setAutoCommit(flag) {
      autoCommit = Boolean(flag);
    },
    flushPendingCommit() {
      if (pendingComplete) {
        const fn = pendingComplete;
        pendingComplete = null;
        fn();
      }
    },
    open() {
      const req = {};
      queueMicrotask(() => {
        req.result = {
          objectStoreNames: { contains: () => true },
          close() { },
          transaction() {
            const tx = {
              oncomplete: null,
              onerror: null,
              onabort: null,
              objectStore() {
                return {
                  put(rec) {
                    const pReq = {};
                    storeMap.set(rec.lang || rec.fontKey, rec);
                    queueMicrotask(() => {
                      if (pReq.onsuccess) pReq.onsuccess();
                      const finishTx = () => {
                        if (tx.oncomplete) tx.oncomplete();
                      };
                      if (autoCommit) {
                        queueMicrotask(finishTx);
                      } else {
                        pendingComplete = finishTx;
                      }
                    });
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: storeMap.get(k) || null };
                    queueMicrotask(() => gReq.onsuccess && gReq.onsuccess());
                    return gReq;
                  },
                  getAll() {
                    const aReq = { result: Array.from(storeMap.values()) };
                    queueMicrotask(() => aReq.onsuccess && aReq.onsuccess());
                    return aReq;
                  },
                  delete(k) {
                    const dReq = {};
                    storeMap.delete(k);
                    queueMicrotask(() => {
                      if (dReq.onsuccess) dReq.onsuccess();
                      if (autoCommit && tx.oncomplete) queueMicrotask(() => tx.oncomplete());
                    });
                    return dReq;
                  },
                };
              },
            };
            return tx;
          },
        };
        if (req.onsuccess) req.onsuccess();
      });
      return req;
    },
  };
  return mockIdb;
}

test("SLICE_EKO_V2LD_03_vault_acid_tx_oncomplete_reload_matrix_tier0_and_zero_cache_duplication", async () => {
  const mockIdb = createStrictAcidMockIndexedDb();
  const prevIdb = globalThis.indexedDB;
  globalThis.indexedDB = mockIdb;
  resetVaultDbCache();

  try {
    // 1. writeRecordToIndexedDb NO resuelve en putReq.onsuccess; espera tx.oncomplete
    mockIdb.setAutoCommit(false);
    let resolvedEarly = false;
    const pendingWrite = writeRecordToIndexedDb(
      IDB_STORE_PACKS,
      { lang: "probe", byteLen: 4 },
      mockIdb,
    ).then((ok) => {
      resolvedEarly = ok;
      return ok;
    });
    await new Promise((r) => setTimeout(r, 15));
    assert.equal(resolvedEarly, false, "ACID: writeRecordToIndexedDb must NOT resolve before tx.oncomplete");
    mockIdb.flushPendingCommit();
    assert.equal(await pendingWrite, true);

    mockIdb.setAutoCommit(true);
    mockIdb.storeMap.clear();
    STORED_ECO_PACKS.clear();
    resetVaultDbCache();

    // 2. verifyAndStoreEcoPack almacena en IDB sin duplicar .ekpack en CacheStorage
    let cacheOpens = 0;
    const mockCaches = {
      async open() {
        cacheOpens += 1;
        return { async add() { } };
      },
    };
    const esBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
    const esRec = await verifyAndStoreEcoPack({
      lang: "es",
      packBytes: esBytes,
      expectedCrc32: computeEcoPackCrc32Hex(esBytes),
      cachesApi: mockCaches,
    });
    assert.equal(esRec.persistedInIdb, true);
    assert.equal(esRec.storedInCache, false, "DEBRIS-V2LD-03: no duplicate .ekpack copy in CacheStorage");
    assert.equal(cacheOpens, 0);

    // 3. Simular recarga completa (RAM vacía) y verificar hidratación real desde IDB getAll() + single-flight
    assert.ok(
      CANONICAL_ECO_PACKS_MANIFEST.every((p) => p.signatureStatus === "unverified_manifest"),
      "GAP-V2LE-09: initial manifest signatureStatus must be 'unverified_manifest', never 'pending'",
    );
    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    assert.equal(STORED_ECO_PACKS.size, 0);
    const origOpen = mockIdb.open.bind(mockIdb);
    let openCalls = 0;
    let shouldFailOpenOnce = false;
    mockIdb.open = (...args) => {
      openCalls += 1;
      if (shouldFailOpenOnce) {
        shouldFailOpenOnce = false;
        throw new Error("TRANSIENT_IDB_FAIL");
      }
      return origOpen(...args);
    };
    const [h1, h2] = await Promise.all([
      ensureVaultHydrated({ force: true }),
      ensureVaultHydrated(),
    ]);
    assert.equal(h1.length, 1);
    assert.equal(h2.length, 1);
    assert.equal(openCalls, 1, "ensureVaultHydrated must coalesce concurrent boot reads into 1 IDB open");
    const cachedAsync = await listPacksFromIndexedDbAsync();
    assert.equal(cachedAsync.length, 1);
    assert.equal(openCalls, 1, "listPacksFromIndexedDbAsync must reuse hydrated state once settled");
    // Fallo transitorio al abrir IDB falla seguro (sin rechazo no capturado) y permite reintento con force:true
    resetVaultDbCache();
    shouldFailOpenOnce = true;
    const safeFallback = await ensureVaultHydrated({ force: true });
    assert.ok(Array.isArray(safeFallback));
    resetVaultDbCache();
    const recovered = await ensureVaultHydrated({ force: true });
    assert.equal(recovered.length, 1);
    mockIdb.open = origOpen;

    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    const hydrated = await hydratePacksFromIndexedDb({ idbApi: mockIdb });
    assert.equal(hydrated.length, 1);
    assert.equal(listPacksFromIndexedDb().length, 1);
    assert.equal(listPacksFromIndexedDb()[0].lang, "es");

    // 4. Soportar matrix_tier0.ekpack (7.51 MB, EKOVOZ_MATRIX_TIER0_V2) en bóveda + Blob.slice O(1)
    const matrixBytes = new Uint8Array(
      fs.readFileSync(path.join(WEB_DIR, "data", "packs", "matrix_tier0.ekpack")),
    );
    const matrixCommit = await commitVerifiedPackToIndexedDb({
      lang: "matrix_tier0",
      file: "matrix_tier0.ekpack",
      packBytes: matrixBytes,
      expectedCrc32: computeEcoPackCrc32Hex(matrixBytes),
    });
    assert.equal(matrixCommit.persistedInIdb, true);
    assert.equal(matrixCommit.ed25519Verified, true);
    assert.equal(matrixCommit.isMatrixTier0, true);
    assert.ok(matrixCommit.byteLen > 7_000_000);

    const directRows = await listRecordsFromIndexedDb(IDB_STORE_PACKS, mockIdb);
    assert.equal(directRows.length, 2);

    const headSlice = await sliceVaultEkpackRange("data/packs/matrix_tier0.ekpack", 0, 31);
    assert.equal(headSlice?.byteLength, 32);
    assert.equal(new DataView(headSlice.buffer, headSlice.byteOffset, 4).getUint32(0, true) >>> 0, 0x8f92eab1);
    const rawBlobSlice = await sliceBlobRangeBytes(matrixCommit, 0, 15);
    assert.equal(rawBlobSlice?.byteLength, 16);

    // 5. GAP-V2LF-05: renderOfflineMeshEcoCardHtml con vaultPacks explícitos tras await IDB (STORED_ECO_PACKS vacío)
    const { renderOfflineMeshEcoCardHtml } = await import("../../web/mostrador/offline_mesh.js");
    const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
    STORED_ECO_PACKS.clear();
    const explicitHtml = renderOfflineMeshEcoCardHtml({
      activeLang: "es",
      vaultPacks: directRows,
    });
    assert.match(explicitHtml, /data-vault-packs-count="2"/);
    assert.match(explicitHtml, /data-eco-verified="true"/);

    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    await ensureVaultHydrated({ force: true });
    STORED_ECO_PACKS.clear();
    const packsPanelEl = { innerHTML: "", isConnected: true };
    const quineBtnEl = { setAttribute() { } };
    const drawerEls = new Map([
      ["offlinePacksCatalogPanel", packsPanelEl],
      ["btnShareQuine", quineBtnEl],
    ]);
    const mockState = {
      uiLocale: "es",
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      offlinePacksCatalogLoaded: true,
    };
    const renderDrawerOnce = () =>
      hydrateShareAndAuditDrawerPanel({
        state: mockState,
        dataLayer: {},
        targetDoc: { getElementById: (id) => drawerEls.get(id) || null },
        getEl: (id) => drawerEls.get(id) || null,
        hydrateShareAndAuditDrawer: renderDrawerOnce,
      });
    renderDrawerOnce();
    await new Promise((r) => setTimeout(r, 25));
    assert.match(packsPanelEl.innerHTML, /data-vault-packs-count="2"/);
    assert.match(packsPanelEl.innerHTML, /data-eco-verified="true"/);

    // 6. GAP-V2LF-08: Versionado de fuentes en bóveda (fontFile, rawSha256)
    const { storeFontBytesInVault, loadFontBytesFromVault } = await import("../../web/mostrador/offline_mesh.js");
    const dummyFont = new Uint8Array(128).fill(0x41);
    const storedOk = await storeFontBytesInVault("NotoSansDevanagari-Regular.ttf", dummyFont, {
      fontFile: "NotoSansDevanagari-Regular.ttf",
      rawSha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    });
    assert.equal(storedOk, true);
    const matchingFont = await loadFontBytesFromVault("NotoSansDevanagari-Regular.ttf", {
      expectedRawSha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    });
    assert.equal(matchingFont?.byteLength, 128);
    const mismatchedFont = await loadFontBytesFromVault("NotoSansDevanagari-Regular.ttf", {
      expectedRawSha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    });
    assert.equal(mismatchedFont, null, "Vault must invalidate font entry on rawSha256 mismatch");
  } finally {
    STORED_ECO_PACKS.clear();
    resetVaultDbCache();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_R2_B05_B06_B08_vault_delete_quota_chunk_progress_and_24_pack_manager", async () => {
  const prevIdb = globalThis.indexedDB;
  const mockIdb = createStrictAcidMockIndexedDb();
  globalThis.indexedDB = mockIdb;
  resetVaultDbCache();
  try {
    const { IDB_STORE_PACKS, writeRecordToIndexedDb, listRecordsFromIndexedDb, deleteRecordFromIndexedDb, estimateVaultStorageQuota, fetchPackWithChunkProgress } = await import("../../web/mostrador/vault_and_offline_library.js");
    const { renderVaultStorageManagerHtml, hydrateVaultStorageManagerPanel, resolveCanonicalVaultPackUrl } = await import("../../web/mostrador/vault_and_offline_library.js");
    assert.equal(resolveCanonicalVaultPackUrl("es"), "packs/es.ekpack");
    assert.equal(resolveCanonicalVaultPackUrl("matrix_tier0"), "data/packs/matrix_tier0.ekpack");
    assert.equal(resolveCanonicalVaultPackUrl("pt"), "packs/pt.ekpack");
    assert.equal(resolveCanonicalVaultPackUrl("bn"), "packs/bn.ekpack");
    assert.equal(
      resolveCanonicalVaultPackUrl("de", { sameOriginPackUrl: "/custom/de.ekpack" }),
      "/custom/de.ekpack",
    );

    await writeRecordToIndexedDb(IDB_STORE_PACKS, { lang: "de", file: "de.ekpack", byteLen: 4096 }, mockIdb);
    let rows = await listRecordsFromIndexedDb(IDB_STORE_PACKS, mockIdb);
    assert.equal(rows.length, 1);

    const quota = await estimateVaultStorageQuota({
      estimate: async () => ({ usage: 4096, quota: 1024 * 1024 }),
      persisted: async () => true,
    });
    assert.equal(quota.usageBytes, 4096);
    assert.equal(quota.persisted, true);

    const progressEvents = [];
    const downloaded = await fetchPackWithChunkProgress("data/packs/ja.ekpack", {
      fetchImpl: async () => ({
        ok: true,
        status: 200,
        headers: { get: () => "6" },
        body: {
          getReader() {
            let i = 0;
            const chunks = [new Uint8Array([1, 2, 3]), new Uint8Array([4, 5, 6])];
            return { async read() { return i < chunks.length ? { done: false, value: chunks[i++] } : { done: true }; } };
          },
        },
      }),
      onProgress: (p) => progressEvents.push(p.pct),
    });
    assert.equal(downloaded.byteLength, 6);
    assert.deepEqual(progressEvents, [50, 100, 100]);

    const panelHtml = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", uiLocale: "es" });
    assert.match(panelHtml, /data-vault-pack="de"[^>]*data-vault-installed="true"/);
    assert.match(panelHtml, /Biblias completas: 1 · Libros en caché: 0 · En catálogo: 38/);
    assert.doesNotMatch(panelHtml, /Bajar matriz/);
    assert.doesNotMatch(panelHtml, /Canon:\s*Canon/i, "D3-HIG15: cero duplicación Canon: Canon");
    assert.match(panelHtml, /<strong>Español/);
    assert.match(panelHtml, /id="vaultPacksFilterInput"/);
    assert.doesNotMatch(panelHtml, /<strong>[^<]*\.ekpack<\/strong>/);
    for (const langP1 of ["es", "de", "matrix_tier0", "he", "grc"]) {
      assert.match(panelHtml, new RegExp(`data-vault-pack="${langP1}"`));
    }
    const page2Html = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", packPage: 2, uiLocale: "es" });
    assert.match(page2Html, /data-vault-pack="en"/);
    assert.match(page2Html, /data-vault-pack="ar"/);
    const page3Html = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", packPage: 3, uiLocale: "es" });
    assert.match(page3Html, /data-vault-pack="fr"/);
    const page4Html = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", packPage: 4, uiLocale: "es" });
    assert.match(page4Html, /data-vault-pack="ru"/);
    const filteredChaHtml = renderVaultStorageManagerHtml({ storedPacks: rows, quota, activeLang: "es", filterQuery: "cha", uiLocale: "es" });
    assert.match(filteredChaHtml, /data-vault-pack="cha"/);
    assert.doesNotMatch(panelHtml, /\bstyle="/i);

    const hostEl = { innerHTML: "", addEventListener() { }, querySelector() { return null; } };
    await hydrateVaultStorageManagerPanel({ state: { uiLocale: "es" }, getEl: (id) => (id === "vaultStorageManagerHost" ? hostEl : null), idbOverride: mockIdb });
    assert.match(hostEl.innerHTML, /id="vaultStorageManagerPanel"/);

    const syntheticQuotaHtml = renderVaultStorageManagerHtml({
      storedPacks: [],
      quota: { usageBytes: 0, quotaBytes: 10738840371, usagePct: 0, persisted: false },
      activeLang: "es",
      uiLocale: "es",
    });
    assert.doesNotMatch(syntheticQuotaHtml, /10241\.39\s*MB/, "SLICE-R12-13: must suppress synthetic browser GB quota cap");
    assert.match(syntheticQuotaHtml, /<progress class="vault-quota-bar" max="100" value="0" hidden>/, "SLICE-R12-13: idle vault progress bar must stay hidden");

    const deleted = await deleteRecordFromIndexedDb(IDB_STORE_PACKS, "de", mockIdb);
    assert.equal(deleted, true);
    rows = await listRecordsFromIndexedDb(IDB_STORE_PACKS, mockIdb);
    assert.equal(rows.length, 0);
  } finally {
    resetVaultDbCache();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_EKO_HIG3_10: vault_manager_panel highlights active lang and matrix_tier0 priority entries cleanly", async () => {
  const { renderVaultStorageManagerHtml } = await import("../../web/mostrador/vault_and_offline_library.js");
  const html = renderVaultStorageManagerHtml({ storedPacks: [], quota: { usageBytes: 0, quotaBytes: 0 }, activeLang: "stp", uiLocale: "es" });
  assert.match(html, /data-vault-priority="active_lang"/);
  assert.match(html, /data-vault-priority="matrix_tier0"/);
});

test("SLICE_EKO_HIG8_24_25: zero <details> in vault panel, honest /packs/ 404 status, and Rosetta 444,364 parity", async () => {
  const { renderVaultStorageManagerHtml, renderPortabilityResearchCardHtml } = await import("../../web/mostrador/vault_and_offline_library.js");
  const { renderPhilologyRosettaInspectorHtml, renderPhilologyRosettaExplorerHtml } = await import("../../web/mostrador/estudio.js");
  const vaultHtml = renderVaultStorageManagerHtml({
    storedPacks: [],
    quota: { usageBytes: 0, quotaBytes: 0 },
    activeLang: "es",
    errorByLang: { pt: "Paquete (/packs/) no montado en esta vista local." },
    uiLocale: "es",
  });
  const portHtml = renderPortabilityResearchCardHtml({ dlEntries: [], isEn: false });
  assert.doesNotMatch(portHtml, /<details\b/);
  assert.match(vaultHtml, /id="vaultStorageManagerPanel"/);
  assert.doesNotMatch(vaultHtml, /data-technical-plane="true"/);
  assert.match(vaultHtml, /data-vault-error="pt"/);
  const rosettaHtml = renderPhilologyRosettaInspectorHtml([], { book: "EXO", chapter: 1, verse: 1, activeStrongId: "H7225", uiLocale: "es" });
  assert.match(rosettaHtml, /href="datos\/#calibracion"/);
  assert.doesNotMatch(rosettaHtml, /444,364|444\.364|5 Clases/);
  assert.match(rosettaHtml, /H7225/);
  const explorerHtml = renderPhilologyRosettaExplorerHtml({ activeRef: "PSA.23.1", uiLocale: "es" });
  assert.match(explorerHtml, /PSA\.23\.1/);
});

test("SLICE_EV2I_13_idb_v3_cached_books_v1_lru16_and_quota_recovery", async () => {
  const storeMap = new Map();
  let openedVersion = 0;
  let quotaFailOnce = false;
  let indexCreated = false;
  const mockIdb = {
    open(_name, version) {
      openedVersion = version;
      const req = {};
      queueMicrotask(() => {
        const db = {
          objectStoreNames: { contains: (n) => n === "verified_ekpacks" || n === "verified_fonts_zst" },
          createObjectStore(n) {
            return {
              indexNames: { contains: () => false },
              createIndex(idx) {
                if (n === IDB_STORE_BOOKS && idx === "ts") indexCreated = true;
              },
            };
          },
          close() {},
          transaction() {
            const tx = {
              oncomplete: null,
              onerror: null,
              onabort: null,
              objectStore() {
                return {
                  put(rec) {
                    const pReq = {};
                    queueMicrotask(() => {
                      if (quotaFailOnce && rec.bookKey === "l99:JHN") {
                        quotaFailOnce = false;
                        pReq.error = new Error("QuotaExceededError");
                        pReq.onerror?.();
                        tx.onerror?.();
                        return;
                      }
                      storeMap.set(rec.bookKey || rec.lang || rec.fontKey, rec);
                      pReq.onsuccess?.();
                      queueMicrotask(() => tx.oncomplete?.());
                    });
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: storeMap.get(k) || null };
                    queueMicrotask(() => gReq.onsuccess?.());
                    return gReq;
                  },
                  getAll() {
                    const aReq = { result: Array.from(storeMap.values()) };
                    queueMicrotask(() => aReq.onsuccess?.());
                    return aReq;
                  },
                  delete(k) {
                    const dReq = {};
                    storeMap.delete(k);
                    queueMicrotask(() => {
                      dReq.onsuccess?.();
                      queueMicrotask(() => tx.oncomplete?.());
                    });
                    return dReq;
                  },
                };
              },
            };
            return tx;
          },
        };
        req.result = db;
        req.onupgradeneeded?.();
        req.onsuccess?.();
      });
      return req;
    },
  };
  resetVaultDbCache();
  try {
    // 1. Write 18 books -> LRU caps cleanly at 16 entries & v3 store/index created
    for (let i = 1; i <= 18; i += 1) {
      const ok = await writeCachedBookToVaultWithLru(`l${i}`, "MRK", { chapters: [[`v${i}`]] }, {
        maxEntries: 16,
        idbOverride: mockIdb,
      });
      assert.equal(ok, true);
      // Ensure strictly increasing ts order for deterministic LRU
      const row = storeMap.get(`l${i}:MRK`);
      if (row) row.ts = 1000 + i * 10;
    }
    assert.equal(openedVersion, 3);
    assert.equal(indexCreated, true);
    assert.equal(storeMap.size, 16);
    assert.equal(storeMap.has("l1:MRK"), false, "Oldest entry l1:MRK must be evicted");
    assert.equal(storeMap.has("l2:MRK"), false, "2nd oldest l2:MRK must be evicted");
    assert.equal(storeMap.has("l18:MRK"), true);

    // 2. Roundtrip read
    const hit = await readCachedBookFromVault("l18", "MRK", mockIdb);
    assert.deepEqual(hit?.data, { chapters: [["v18"]] });

    // 3. QuotaExceededError recovery evicts half & retries cleanly
    quotaFailOnce = true;
    const recovered = await writeCachedBookToVaultWithLru("l99", "JHN", { chapters: [["j1"]] }, {
      maxEntries: 16,
      idbOverride: mockIdb,
    });
    assert.equal(recovered, true);
    assert.equal(storeMap.has("l99:JHN"), true);
    assert.ok(storeMap.size <= 9, `Expected half eviction on QuotaExceededError, got size=${storeMap.size}`);

    // 4. D-L12 SIEVE cap 24 + Gospel pinning: writing 24 echo OT books preserves pinned MAT Gospel
    storeMap.clear();
    await writeCachedBookToVaultWithLru("es", "MAT", { chapters: [["mat"]] }, { idbOverride: mockIdb });
    for (let ei = 1; ei <= 24; ei += 1) {
      await writeCachedBookToVaultWithLru("es", `P${ei}`, { chapters: [[`e${ei}`]] }, { idbOverride: mockIdb });
      const erow = storeMap.get(`es:P${ei}`);
      if (erow) erow.ts = 2000 + ei * 10;
    }
    assert.equal(storeMap.size, 24, "Default SIEVE cap must be 24");
    assert.equal(storeMap.has("es:MAT"), true, "SIEVE must evict echo books before primary Gospel MAT");

    // 5. D-M03: vault_manager_panel exposes cached_books_v1 count & clear action
    const { hydrateVaultStorageManagerPanel } = await import("../../web/mostrador/vault_and_offline_library.js");
    const hostListeners = new Map();
    const host = {
      innerHTML: "",
      addEventListener(type, fn) { hostListeners.set(type, fn); },
    };
    await hydrateVaultStorageManagerPanel({
      state: { uiLocale: "es" },
      targetDoc: { getElementById: (id) => (id === "vaultStorageManagerHost" ? host : null) },
      getEl: (id) => (id === "vaultStorageManagerHost" ? host : null),
      idbOverride: mockIdb,
      storageOverride: { estimate: async () => ({ usage: 1024, quota: 102400 }) },
    });
    assert.match(host.innerHTML, /data-offline-cards="2"/);
    assert.match(host.innerHTML, /data-cached-books="24"/);
    assert.match(host.innerHTML, /data-vault-clear-cached-books="true"/);
    await hostListeners.get("click")({ target: { closest: () => null, getAttribute: () => null } });
    assert.equal(storeMap.size, 24, "Unrelated click keeps store intact");
    await hostListeners.get("click")({
      target: { closest: (s) => (s === "[data-vault-clear-cached-books]" ? { getAttribute: () => "true" } : null), getAttribute: () => null },
    });
    assert.equal(storeMap.size, 24, "First tap arms confirmation without wiping IDB_STORE_BOOKS (Norman 1983)");
    assert.match(host.innerHTML, /data-vault-clear-confirm="true"/);
    await hostListeners.get("click")({
      target: { closest: (s) => (s === "[data-vault-clear-confirm]" ? { getAttribute: () => "true" } : null), getAttribute: () => null },
    });
    assert.equal(storeMap.size, 0, "Confirming clear cached books empties IDB_STORE_BOOKS");
    assert.match(host.innerHTML, /data-cached-books="0"/);

    // SLICE-HIG17B-08: 0 automatic OONI/network fetches when opening offline drawer in R3-R5
    const { mountOfflineFontVaultSubpanel } = await import("../../web/mostrador/vault_and_offline_library.js");
    let fetchCalls = 0;
    const origFetch = globalThis.fetch;
    globalThis.fetch = async () => { fetchCalls += 1; return { ok: true, json: async () => ({}) }; };
    try {
      const dummyFontHost = { innerHTML: "" };
      mountOfflineFontVaultSubpanel({
        ensureShareChildHost: (id) => (id === "editorialFontPackVaultPanel" ? dummyFontHost : null),
        state: { lang: "es", uiLocale: "es", empiricalRegime: "R4" },
        packsPanel: { isConnected: true },
        targetDoc: { getElementById: () => null },
        getEl: () => null,
        isEn: false,
      });
      await hydrateVaultStorageManagerPanel({
        state: { uiLocale: "es", empiricalRegime: "R4" },
        targetDoc: { getElementById: (id) => (id === "vaultStorageManagerHost" ? host : null) },
        getEl: (id) => (id === "vaultStorageManagerHost" ? host : null),
        idbOverride: mockIdb,
        storageOverride: { estimate: async () => ({ usage: 1024, quota: 102400 }) },
        fetchImpl: async () => { fetchCalls += 1; return { ok: true, json: async () => ({}) }; },
      });
      assert.equal(fetchCalls, 0, "R3-R5 offline drawer open must trigger 0 automatic network/OONI probes");
      assert.match(dummyFontHost.innerHTML, /id="btnCheckMirrorAvailability"/);
    } finally {
      globalThis.fetch = origFetch;
    }

    // D-N14: filter input preserves focus across re-render
    let filterFocused = false;
    host.querySelector = (s) => (s === "#vaultPacksFilterInput" ? { focus: () => { filterFocused = true; }, setSelectionRange() {} } : null);
    await hostListeners.get("input")({ target: { id: "vaultPacksFilterInput", value: "pt", selectionStart: 2 } });
    assert.equal(filterFocused, true);
  } finally {
    resetVaultDbCache();
  }
});

test("SLICE_AHIG26B_B3_print_linear_flow_vault_bottom_clear_and_0_probes_in_r3_r5", async () => {
  const indexHtml = fs.readFileSync(new URL("../../web/index.html", import.meta.url), "utf8");
  assert.match(indexHtml, /<details id="printAdvancedOptionsDetails"[^>]*>/);
  assert.doesNotMatch(indexHtml, /34 fuentes/);

  const { renderPrintActiveWorkBannerHtml, renderCompactPdfPortalsSelectHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const banner = renderPrintActiveWorkBannerHtml({ activeWork: "felices", paperFormat: "a4", uiLocale: "es" });
  assert.doesNotMatch(banner, /data-work-print-paper=|data-work-print-action="felices-/, "Felices banner avoids duplicate paper/PDF controls");
  const portals = renderCompactPdfPortalsSelectHtml('<a class="btn-modal-action" href="pdf/es/">ES PDF</a>', "es");
  assert.match(portals, /href="datos\/#tipografia"/);

  const drawerShareSrc = fs.readFileSync(new URL("../../web/mostrador/drawer_share.js", import.meta.url), "utf8");
  assert.match(drawerShareSrc, /!?\["R3", "R4", "R5"\]\.includes/);
  const drawerPrintSrc = fs.readFileSync(new URL("../../web/mostrador/drawer_print.js", import.meta.url), "utf8");
  assert.match(drawerPrintSrc, /!?\["R3", "R4", "R5"\]\.includes/);
});

test("H06: bindImpositionAndLayoutButtons actualiza SVG vivo y páginas al cambiar doseScopeSelect y papel", async () => {
  const { bindImpositionAndLayoutButtons } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const listeners = new Map();
  const scopeCtrl = {
    id: "doseScopeSelect",
    value: "1",
    addEventListener(ev, fn) { listeners.set(`doseScopeSelect:${ev}`, fn); },
  };
  const paperCtrl = {
    id: "kindlePaperFormatSelector",
    addEventListener(ev, fn) { listeners.set(`kindlePaperFormatSelector:${ev}`, fn); },
  };
  const host = { innerHTML: "", setAttribute() {} };
  const els = new Map([
    ["impositionBookletPreviewHost", host],
    ["doseScopeSelect", scopeCtrl],
    ["kindlePaperFormatSelector", paperCtrl],
  ]);
  const state = { paperFormat: "a4", columns: 2, fontSizePt: 9.5, orientation: "portrait", foliationMode: "saddle_stitch", duplex: true, lang: "es", uiLocale: "es" };
  bindImpositionAndLayoutButtons({ state, targetDoc: {}, getEl: (id) => els.get(id) || null });
  assert.match(host.innerHTML, /class="imposition-duplex-svg"/);
  assert.match(host.innerHTML, /A4/);
  assert.match(host.innerHTML, /data-estimated-pages="4"/);
  assert.match(host.innerHTML, /1 pliegos doblados · 4 págs\./);
  assert.ok(listeners.has("doseScopeSelect:change"), "doseScopeSelect debe enlazar listener change");

  state.paperFormat = "letter";
  scopeCtrl.value = "2";
  listeners.get("doseScopeSelect:change")();
  assert.match(host.innerHTML, /Carta/);
  assert.match(host.innerHTML, /data-estimated-pages="16"/);
  assert.match(host.innerHTML, /4 pliegos doblados · 16 págs\./);

  scopeCtrl.value = "preset:evangelios4";
  listeners.get("doseScopeSelect:change")();
  assert.match(host.innerHTML, /data-estimated-pages="80"/);
  assert.match(host.innerHTML, /20 pliegos doblados · 80 págs\./);

  const drawerPrintSrc = fs.readFileSync(new URL("../../web/mostrador/drawer_print.js", import.meta.url), "utf8");
  const drawerPrintLoc = drawerPrintSrc.split(/\r?\n/).length;
  assert.ok(drawerPrintLoc <= 1400, `drawer_print.js=${drawerPrintLoc} > 1400 LOC`);
  assert.doesNotMatch(drawerPrintSrc, /~4 hojas/);
});

test("UNIVERSAL_262_01: planSequential16MacroTandasGeneration includes booksIncluded covering all 66 unique books", async () => {
  const { planSequential16MacroTandasGeneration } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const plan = planSequential16MacroTandasGeneration({ lang: "zh-Hans", columns: 2, fontPt: 9.5, paper: "a4" });
  assert.equal(plan.length, 16);
  const allBooks = new Set();
  for (const step of plan) {
    assert.ok(Array.isArray(step.booksIncluded) && step.booksIncluded.length > 0, `MT-${step.macroTandaNumber} must expose booksIncluded`);
    assert.ok(step.startBook && step.endBook);
    for (const bk of step.booksIncluded) allBooks.add(bk);
  }
  assert.equal(allBooks.size, 66, "All 16 macro-tandas must cover all 66 canonical books");
});

test("UNIVERSAL_262_02: collectBlockAndTandaVerses compiles all 66 books, presets, and NT/portion packs missing activeBook", async () => {
  const { planSequential16MacroTandasGeneration, resolveNaturalStagePresetBooks, resolveMacroTandaForBlock } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { collectBlockAndTandaVerses } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { filterBookEntriesRange } = await import("../../web/mostrador/drawer_print.js");
  const all66 = resolveNaturalStagePresetBooks("biblia66");
  const fakeFetchAll = async (b) => [{ ref: `${b} 1:1`, text: `text ${b}` }];

  const fullRes = await collectBlockAndTandaVerses({
    activeBook: "JHN",
    targetMacroPlans: planSequential16MacroTandasGeneration({ lang: "zh-Hans" }),
    fullBookVerses: [{ ref: "JHN 1:1", text: "text JHN" }],
    fetchBookEntries: fakeFetchAll,
    filterBookEntriesRange,
    resolveMacroTandaForBlock,
  });
  assert.equal(fullRes.tandaVerses.length, 66, "Full Bible must collect 66 books, not just activeBook JHN");

  for (const [presetId, expected] of [["evangelios4", 4], ["nt27", 27], ["salmosProverbios", 2]]) {
    const pRes = await collectBlockAndTandaVerses({
      activeBook: "GEN",
      presetBooks: resolveNaturalStagePresetBooks(presetId),
      fetchBookEntries: fakeFetchAll,
      filterBookEntriesRange,
      resolveMacroTandaForBlock,
    });
    assert.equal(pRes.tandaVerses.length, expected, `Preset ${presetId} must collect exactly ${expected} books`);
  }

  const nt27Set = new Set(all66.slice(39));
  const ntRes = await collectBlockAndTandaVerses({
    activeBook: "GEN",
    targetMacroPlans: planSequential16MacroTandasGeneration({ lang: "stp" }),
    fullBookVerses: [],
    fetchBookEntries: async (b) => (nt27Set.has(b) ? [{ ref: `${b} 1:1`, text: `nt ${b}` }] : []),
    filterBookEntriesRange,
    resolveMacroTandaForBlock,
  });
  assert.equal(ntRes.tandaVerses.length, 27, "NT pack missing activeBook GEN must still compile all 27 available NT books");
});

test("UNIVERSAL_262_03: resolveFontFileForLangOrScript infers script from sampleText for CLDR-ambiguous languages", async () => {
  const { resolveFontFileForLangOrScript } = await import("../../web/mostrador/dosis.js");
  assert.equal(resolveFontFileForLangOrScript("mey", "", "في البدء خلق الله السماوات والأرض"), "NotoSansArabic-Regular.ttf");
  assert.equal(resolveFontFileForLangOrScript("wbq", "", "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की"), "NotoSansDevanagari-Regular.ttf");
  assert.equal(resolveFontFileForLangOrScript("unx", "", "ଆଦିରେ ଈଶ୍ୱର ଆକାଶ ଓ ପୃଥିବୀ ସୃଷ୍ଟି କଲେ"), "NotoSansOriya-Regular.ttf");
  assert.equal(resolveFontFileForLangOrScript("zh-Hans", "", "太初上帝创造了天地"), "NotoSansSC-Regular.ttf");
  assert.equal(resolveFontFileForLangOrScript("zh-Hant", "", "起初神創造天地"), "NotoSansTC-Regular.ttf");
});

test("UNIVERSAL_262_04: renderArchiveFullEditionsSummaryHtml preserves mixed-case portal URLs and resolveCorpusPrintTier uses packMeta", async () => {
  const { renderArchiveFullEditionsSummaryHtml, resolveCorpusPrintTier } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const mockArchive = {
    total_editions: 262,
    editions: {
      "zh-Hans": { lang: "zh-Hans", bytes: 6328113, total_pages: 322, autonym: "简体中文", archive_pdf_url: "https://archive.org/download/ekovoz-bible-zh-Hans/ekovoz-bible-zh-Hans.pdf" },
      "zh-Hant": { lang: "zh-Hant", bytes: 6830196, total_pages: 322, autonym: "繁體中文", archive_pdf_url: "https://archive.org/download/ekovoz-bible-zh-Hant/ekovoz-bible-zh-Hant.pdf" },
    },
  };
  const hansHtml = renderArchiveFullEditionsSummaryHtml(mockArchive, "zh-Hans", "es");
  const hantHtml = renderArchiveFullEditionsSummaryHtml(mockArchive, "zh-Hant", "es");
  assert.match(hansHtml, /href="pdf\/zh-Hans\/"/);
  assert.match(hansHtml, /322 pp\./);
  assert.match(hantHtml, /href="pdf\/zh-Hant\/"/);
  assert.equal(resolveCorpusPrintTier("zh-Hant", null, { booksCount: 66 }), 1);
  assert.equal(resolveCorpusPrintTier("zin", null, { booksCount: 27 }), 2);
  assert.equal(resolveCorpusPrintTier("bou", null, { booksCount: 4 }), 3);
});
}

