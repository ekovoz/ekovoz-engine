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

// === [pdf_pages.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { extractPdfPages, parsePdf, pageRefs, countPdfPages, PdfRef } = _imp11;

// Pruebas de extracción de páginas reales (SLICE-EKO-V2LB-14). Usan los PDFs canónicos reales en
// `web/obras/biblia/campo/` (`refugio_4_hojas.pdf`, `checklist_80_bloques.pdf`) sin depender de `dist_federation/editions-01`.

const here = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const webDir = path.resolve(here, "..");
const repoRoot = path.resolve(webDir, "..");

function repoPdf(relPath) {
  return new Uint8Array(fs.readFileSync(path.join(repoRoot, relPath)));
}

const samples = [
  "web/obras/biblia/campo/refugio_4_hojas.pdf",
  "obras/biblia/campo/refugio_4_hojas.pdf",
  "web/obras/biblia/campo/checklist_80_bloques.pdf",
  ...(fs.existsSync(path.join(repoRoot, "dist/stp/v1/campo/biblia-stp-v1-booklet.pdf"))
    ? ["dist/stp/v1/campo/biblia-stp-v1-booklet.pdf"]
    : []),
];

test("pdf_hub_flex_gap_prevents_bdi_glued_parentheses", () => {
  const pdfHub = fs.readFileSync(path.join(webDir, "pdf/index.html"), "utf8");
  assert.match(pdfHub, /a\{[^}]*display:flex;align-items:center;gap:\.3rem/);
});

test("extract_returns_requested_page_count", () => {
  for (const relPath of samples) {
    const src = repoPdf(relPath);
    const total = countPdfPages(src);
    const wanted = [1, Math.min(2, total)].filter((v, i, a) => a.indexOf(v) === i);
    const out = extractPdfPages(src, wanted);
    assert.equal(countPdfPages(out), wanted.length, relPath);
  }
});

test("extract_output_reparses_and_keeps_page_content", () => {
  const src = repoPdf(samples[0]);
  const srcPdf = parsePdf(src);
  const total = pageRefs(srcPdf).length;
  const last = total;
  const out = extractPdfPages(src, [last]);
  const outPdf = parsePdf(out);
  const [outPage] = pageRefs(outPdf);
  const srcPage = pageRefs(srcPdf)[last - 1];
  assert.equal(outPage.num, srcPage.num, "la página conserva su objeto");
  const contentsOf = (pdf, ref) => {
    const c = pdf.objects.get(ref.num).value.get("Contents");
    return Array.isArray(c) ? c.map((r) => r.num) : [c.num];
  };
  for (const num of contentsOf(srcPdf, srcPage)) {
    const a = srcPdf.objects.get(num);
    const b = outPdf.objects.get(num);
    assert.equal(
      outPdf.text.slice(b.stream.start, b.stream.end),
      srcPdf.text.slice(a.stream.start, a.stream.end),
      "el flujo de contenido es idéntico"
    );
  }
  for (const key of ["MediaBox", "Resources"]) {
    assert.ok(outPdf.objects.get(outPage.num).value.has(key), `la página trae ${key} (heredado o propio)`);
  }
});

test("extract_output_smaller_than_input", () => {
  let verifiedMulti = 0;
  for (const relPath of samples) {
    const src = repoPdf(relPath);
    if (countPdfPages(src) < 3) continue;
    verifiedMulti += 1;
    const out = extractPdfPages(src, [1]);
    assert.ok(out.length < src.length, `${relPath}: ${out.length} >= ${src.length}`);
  }
  assert.ok(verifiedMulti >= 1, "Debe existir al menos un PDF multipágina (>= 3 págs) real");
});

test("xref_offsets_point_to_objects", () => {
  const src = repoPdf(samples[0]);
  const out = extractPdfPages(src, [1, Math.min(2, countPdfPages(src))]);
  const text = Buffer.from(out).toString("latin1");
  const xrefAt = Number(/startxref\s+(\d+)/.exec(text.slice(text.lastIndexOf("startxref")))[1]);
  const lines = text.slice(xrefAt).split("\n");
  const [, count] = lines[1].split(" ").map(Number);
  for (let n = 1; n < count; n++) {
    const [off, , kind] = lines[2 + n].trim().split(" ");
    if (kind !== "n") continue;
    assert.ok(text.startsWith(`${n} `, Number(off)), `objeto ${n} no está en ${off}`);
  }
});

test("all_references_resolve", () => {
  const out = extractPdfPages(repoPdf(samples[0]), [1]);
  const pdf = parsePdf(out);
  const visit = (value) => {
    if (value instanceof PdfRef) assert.ok(pdf.objects.has(value.num), `referencia colgante ${value.num}`);
    else if (Array.isArray(value)) value.forEach(visit);
    else if (value instanceof Map) for (const v of value.values()) visit(v);
  };
  for (const entry of pdf.objects.values()) visit(entry.value);
  const catalog = pdf.objects.get(pdf.trailer.get("Root").num).value;
  for (const dropped of ["Outlines", "Names", "StructTreeRoot", "Metadata"]) {
    assert.ok(!catalog.has(dropped), `el catálogo no debe traer /${dropped}`);
  }
  assert.ok(!pdf.trailer.has("Info"), "sin /Info (Clase C)");
});

test("rejects_object_streams", () => {
  const file = path.join(
    repoRoot,
    "contexto_felices",
    "ideas_felices",
    "Los Felices del Señor Jesús",
    "2021-08-08 Los Felices del Señor Jesús.pdf"
  );
  const bytes = new Uint8Array(fs.readFileSync(file));
  assert.throws(() => extractPdfPages(bytes, [1]), /ObjStm/);
});

test("rejects_pages_out_of_range", () => {
  const src = repoPdf(samples[0]);
  const total = countPdfPages(src);
  assert.throws(() => extractPdfPages(src, [total + 1]), /fuera de rango/);
  assert.throws(() => extractPdfPages(src, []), /Sin páginas/);
});

test("R45_SLICE_184_pdf_internal_token_classes_demoted", async () => {
  const ns = await import("../../web/mostrador/dosis_profiles_and_fonts.js");
  assert.equal(ns.PdfName, undefined, "DEB-R45-10: PdfName must be module-private");
  assert.equal(ns.PdfRawString, undefined, "DEB-R45-10: PdfRawString must be module-private");
  const arHtml = fs.readFileSync(path.join(webDir, "pdf/ar/index.html"), "utf8");
  assert.equal(arHtml.includes(".ekpack للعمل"), false, "SLICE-EKO-HIG2-08: zero BiDi .ekpack in /pdf/ar/");
  assert.match(arHtml, /\.grid\{display:grid;grid-template-columns:repeat\(auto-fit,minmax\(12rem,1fr\)\)/);
});

test("SLICE_EKO_HIG5_16_lector_offline_and_pdf_landing_apple_papyrus_parity", () => {
  for (const lang of ["en", "es", "grc", "he", "stp"]) {
    const p = path.join(webDir, "obras", "biblia", "packs", lang, `lector_offline_${lang}.html`);
    assert.equal(fs.existsSync(p), true, `Missing ${p}`);
    const html = fs.readFileSync(p, "utf8");
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/index\\.html\\?lang=${lang}"`));
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/\\?work=biblia&ui=${lang}&lang=${lang}&intent=(?:vault|offline)"`));
    assert.match(html, new RegExp(`href="\\.\\.\\/\\.\\.\\/\\.\\.\\/\\.\\.\\/packs\\/${lang}\\.ekpack"`));
    if (lang === "stp") {
      assert.doesNotMatch(html, /66 libros|Pakete|Copia sin conexi/i);
      assert.match(html, /O'dam \(27 · CC0 1\.0\)/);
    }
    if (lang === "grc") {
      assert.doesNotMatch(html, /Paquete bíblico verificado sin conexión/);
      assert.match(html, /Γέφυρα Πακέτου Ἐκτὸς Δικτύου|Βιβλίον ἐκτὸς δικτύου/);
    }
    if (lang === "he") {
      assert.match(html, /<html lang="he" dir="rtl">/);
      assert.doesNotMatch(html, /Paquete bíblico verificado sin conexión/);
      assert.match(html, /התקנה וגשר לחבילת אופליין|מאגר מקרא לא־מקוון/);
    }
    assert.match(html, /#f8f5f0/);
    assert.doesNotMatch(html, /#0d1117|Ã|ðŸ/);
    assert.match(html, /min-height:48px/);
  }
  const pdfRoot = path.join(webDir, "pdf");
  const dirs = fs.readdirSync(pdfRoot).filter((d) => fs.statSync(path.join(pdfRoot, d)).isDirectory());
  assert.ok(dirs.length >= 24, `Se esperaban >= 24 portadas web/pdf/<lang>, encontradas: ${dirs.length}`);
  for (const d of dirs) {
    const f = path.join(pdfRoot, d, "index.html");
    const raw = fs.readFileSync(f, "utf8");
    assert.ok(Buffer.byteLength(raw, "utf8") <= 12288, `${d}/index.html <= 12288 B`);
    assert.match(raw, /← (?:Ekovoz|\d+ Biblias)/);
    assert.match(raw, /min-height:4[48]px/);
  }
});

test("S_UI77_07_pdf_portals_zero_spanish_leak_and_exact_ui_hint", () => {
  const expectedUiByLang = {
    ar: "ar",
    fa: "fa",
    ur: "ur",
    hi: "hi",
    bn: "bn",
    id: "id",
    tr: "tr",
    ru: "ru",
    "zh-Hans": "zh-Hans",
    ko: "ko",
    pt: "pt",
    fr: "fr",
    vie: "vie",
    mya: "mya",
    npi: "npi",
    lao: "lao",
    sw: "sw",
    hau: "hau",
    mey: "ar",
    lin: "fr",
  };
  for (const [lang, expectedUi] of Object.entries(expectedUiByLang)) {
    const html = fs.readFileSync(path.join(webDir, "pdf", lang, "index.html"), "utf8");
    assert.equal(html.includes("Cuadernillo Dúplex"), false, `/pdf/${lang}/ leaked Spanish Cuadernillo Dúplex`);
    assert.equal(html.includes("Biblia PDF Escalonada"), false, `/pdf/${lang}/ leaked Spanish Biblia PDF Escalonada`);
    assert.equal(html.includes("Libros incluidos"), false, `/pdf/${lang}/ leaked Spanish Libros incluidos`);
    assert.match(html, new RegExp(`(?:[?&]|&amp;)ui=${expectedUi}(?:&|&amp;)lang=${lang.replace("-", "\\-")}`), `/pdf/${lang}/ must pass ui=${expectedUi}`);
  }
  const esHtml = fs.readFileSync(path.join(webDir, "pdf", "es", "index.html"), "utf8");
  assert.match(esHtml, /Cuadernillo Dúplex/);
  assert.match(esHtml, /(?:[?&]|&amp;)ui=es(?:&|&amp;)lang=es/);
});

test("S_C77_08_clir_seo_jsonld_graph_and_diglossic_bridges", () => {
  const nyaHtml = fs.readFileSync(path.join(webDir, "pdf", "nya", "index.html"), "utf8");
  const lugHtml = fs.readFileSync(path.join(webDir, "pdf", "lug", "index.html"), "utf8");
  const stpHtml = fs.readFileSync(path.join(webDir, "pdf", "stp", "index.html"), "utf8");
  const linHtml = fs.readFileSync(path.join(webDir, "pdf", "lin", "index.html"), "utf8");

  assert.match(nyaHtml, /(?:[?&]|&amp;)ui=en(?:&|&amp;)lang=nya/, "/pdf/nya/ (MW) must resolve ui=en");
  assert.match(lugHtml, /(?:[?&]|&amp;)ui=en(?:&|&amp;)lang=lug/, "/pdf/lug/ (UG) must resolve ui=en");
  assert.match(stpHtml, /(?:[?&]|&amp;)bridge=es/, "/pdf/stp/ must expose 1-tap bridge=es");
  assert.match(linHtml, /(?:[?&]|&amp;)bridge=fr/, "/pdf/lin/ must expose 1-tap bridge=fr");
  assert.match(nyaHtml, /(?:[?&]|&amp;)edition=01_1col_lectura/, "Print-shop Simplex edition must be linked");

  const nonEnSamples = ["es", "ar", "fa", "ur", "hi", "bn", "id", "tr", "ru", "zh-Hans", "ko", "pt", "fr", "it", "ja", "vie", "mya", "npi", "lao", "sw", "hau", "stp", "lin"];
  for (const lang of nonEnSamples) {
    const html = fs.readFileSync(path.join(webDir, "pdf", lang, "index.html"), "utf8");
    assert.ok(Buffer.byteLength(html, "utf8") <= 12288, `/pdf/${lang}/ exceeds 12,288 B`);
    assert.equal(html.includes("Read and print PDF stages offline at zero cost"), false, `/pdf/${lang}/ leaked English boilerplate`);
    const ldMatch = html.match(/<script type="application\/ld\+json">([^<]+)<\/script>/);
    assert.ok(ldMatch, `/pdf/${lang}/ missing JSON-LD`);
    const ld = JSON.parse(ldMatch[1]);
    assert.equal(ld["@graph"].length, 3, `/pdf/${lang}/ JSON-LD graph must have 3 typed nodes`);
    assert.ok(ld["@graph"][0]["@id"].endsWith(`#doc`));
  }
});

test("S_C77B_08_zero_spanish_exonyms_zero_4n_8_og_cards_41_bridges_and_24_direct_pdfs", () => {
  const pdfRoot = path.join(webDir, "pdf");
  const slugDirs = fs.readdirSync(pdfRoot).filter((d) => fs.statSync(path.join(pdfRoot, d)).isDirectory());
  let bridgePortalCount = 0;
  for (const slug of slugDirs) {
    const html = fs.readFileSync(path.join(pdfRoot, slug, "index.html"), "utf8");
    assert.ok(Buffer.byteLength(html, "utf8") <= 12288, `/pdf/${slug}/ exceeds 12,288 B`);
    assert.equal(html.includes("(4N"), false, `/pdf/${slug}/ leaked (4N jargon`);
    if (/(?:[?&]|&amp;)bridge=[a-zA-Z-]+/.test(html)) {
      bridgePortalCount += 1;
    }
  }
  assert.ok(bridgePortalCount >= 41, `Expected >= 41 portals with &bridge=, got ${bridgePortalCount}`);

  const arHtml = fs.readFileSync(path.join(pdfRoot, "ar", "index.html"), "utf8");
  assert.equal(arHtml.includes("Árabe"), false, "/pdf/ar/ leaked Spanish exonym Árabe");
  assert.match(arHtml, /Arabic \(ar\)/);
  assert.match(arHtml, /og\/og_arab_fa_ur\.png/);
  assert.match(arHtml, /<link rel="alternate" hreflang="x-default"/);
  assert.match(arHtml, /"@type":"DataDownload"/);

  const myaHtml = fs.readFileSync(path.join(pdfRoot, "mya", "index.html"), "utf8");
  assert.match(myaHtml, /og\/og_mya_lao\.png/);
  assert.match(myaHtml, /ekovoz_jhn_mya_simplex\.pdf/);

  const ogDir = path.join(webDir, "og");
  const ogSlugs = ["latn_en", "latn_es", "latn_fr_pt", "arab_fa_ur", "hans_hant", "deva_beng", "mya_lao", "cyrl"];
  let ogTotalBytes = 0;
  for (const s of ogSlugs) {
    const p = path.join(ogDir, `og_${s}.png`);
    assert.equal(fs.existsSync(p), true, `Missing OG card ${p}`);
    const raw = fs.readFileSync(p);
    assert.equal(raw[0] === 0x89 && raw[1] === 0x50 && raw[2] === 0x4e && raw[3] === 0x47, true, `og_${s}.png not PNG`);
    assert.ok(raw.length <= 25600, `og_${s}.png (${raw.length} B) > 25,600 B`);
    ogTotalBytes += raw.length;
  }
  assert.ok(ogTotalBytes <= 204800, `Total OG cards ${ogTotalBytes} > 204,800 B`);

  const manifest = JSON.parse(fs.readFileSync(path.join(repoRoot, "obras/biblia/campo/direct_pdfs_manifest.json"), "utf8"));
  assert.equal(manifest.entries.length, 24);
  for (const e of manifest.entries) {
    assert.match(e.sha256, /^[0-9a-f]{64}$/);
    assert.ok(e.bytes > 5000);
  }

  const robots = fs.readFileSync(path.join(webDir, "robots.txt"), "utf8");
  assert.match(robots, /Sitemap:\s*https:\/\/ekovoz\.github\.io\/sitemap\.xml/);
  const sitemap = fs.readFileSync(path.join(webDir, "sitemap.xml"), "utf8");
  assert.match(sitemap, /xhtml:link rel="alternate" hreflang="ar"/);
});

test("S_C77C_01_02_archive_mirror_link_native_enrichment_and_hub_diaspora_zips", () => {
  const pdfRoot = path.join(webDir, "pdf");
  const arHtml = fs.readFileSync(path.join(pdfRoot, "ar", "index.html"), "utf8");
  const myaHtml = fs.readFileSync(path.join(pdfRoot, "mya", "index.html"), "utf8");
  assert.match(arHtml, /href="https:\/\/archive\.org\/download\/ekovoz-open-bible-john-simplex-24\/ekovoz_jhn_ar_simplex\.pdf"/);
  assert.match(myaHtml, /href="https:\/\/archive\.org\/download\/ekovoz-open-bible-john-simplex-24\/ekovoz_jhn_mya_simplex\.pdf"/);
  assert.ok(Buffer.byteLength(arHtml, "utf8") <= 12288, "ar/index.html <= 12,288 B");
  assert.ok(Buffer.byteLength(myaHtml, "utf8") <= 12288, "mya/index.html <= 12,288 B");
  const hubHtml = fs.readFileSync(path.join(pdfRoot, "index.html"), "utf8");
  assert.match(hubHtml, /Paquetes Portátiles para Compartir Offline \/ Diáspora/);
  assert.match(hubHtml, /ekovoz_jhn_mena_arab_fa_ur\.zip/);
});

test("S_HIG17_A10_A11_3nf_hub_search_regions_and_bidi_isolated", () => {
  const pdfRoot = path.join(webDir, "pdf");
  const hubHtml = fs.readFileSync(path.join(pdfRoot, "index.html"), "utf8");
  assert.match(hubHtml, /id="pdfIndexSearchInput"/);
  assert.match(hubHtml, /id="pdfFeaturedAccess"/);
  assert.match(hubHtml, /id="pdfAllRegionsDirectory"/);
  const regMatches = [...hubHtml.matchAll(/<details class="reg-group" data-region-id="(\d+)"/g)].map((m) => Number(m[1]));
  assert.ok(regMatches.length >= 11 && regMatches.includes(1) && regMatches.includes(12), `Expected populated region groups 1..12 in /pdf/index.html, got ${regMatches.join(",")}`);
  const oceaniaMatch = hubHtml.match(/<details class="reg-group" data-region-id="12"[\s\S]*?<\/details>/);
  assert.ok(oceaniaMatch, "Oceania region block (data-region-id=12) must exist");
  for (const nonOceania of ["pol", "hun", "ukr", "tel", "tam"]) {
    assert.equal(oceaniaMatch[0].includes(`./${nonOceania}/`), false, `Non-Oceania ${nonOceania} leaked into region 12`);
  }
  const specLinks = hubHtml.match(/href="\.\/[^/]+\/"/g) || [];
  assert.ok(specLinks.length >= 260, `Expected >= 260 SEO language links in /pdf/index.html, got ${specLinks.length}`);
  assert.doesNotMatch(hubHtml, /242 Editions/);

  const arHtml = fs.readFileSync(path.join(pdfRoot, "ar", "index.html"), "utf8");
  assert.match(arHtml, /<bdi dir="ltr">/);
  assert.doesNotMatch(arHtml, /[\u202A-\u202E\u2066-\u2069]/);
  assert.match(arHtml, /\.tags a,\.tags span\{min-height:48px;min-width:48px;display:inline-flex/);
  for (const movedSlug of ["pol", "hun", "ukr", "tel", "tam"]) {
    const html = fs.readFileSync(path.join(pdfRoot, movedSlug, "index.html"), "utf8");
    assert.match(html, /min-height:48px/);
  }
});

test("S_SEO2_hub_hreflang_clean_sitemap_hat_vehicular_and_uncut_verses", () => {
  const hubHtml = fs.readFileSync(path.join(webDir, "pdf", "index.html"), "utf8");
  assert.match(hubHtml, /<link rel="alternate" hreflang="x-default" href="https:\/\/ekovoz\.github\.io\/pdf\/">/);
  assert.match(hubHtml, /<link rel="alternate" hreflang="es" href="https:\/\/ekovoz\.github\.io\/pdf\/es\/">/);
  assert.match(hubHtml, /<section id="pdfFeaturedAccess"/);
  assert.match(hubHtml, /href="\.\.\/evangelios\/es\/"/);
  assert.match(hubHtml, /href="\.\.\/felices\/es\/"/);

  const sitemap = fs.readFileSync(path.join(webDir, "sitemap.xml"), "utf8");
  assert.equal(sitemap.includes("/llms.txt"), false, "sitemap.xml must not include /llms.txt");
  assert.equal(sitemap.includes("/llms/biblia.md"), false, "sitemap.xml must not include /llms/biblia.md");
  assert.equal(sitemap.includes("?lang="), false, "sitemap.xml must not contain ?lang= URLs");

  const hatHtml = fs.readFileSync(path.join(webDir, "pdf", "hat", "index.html"), "utf8");
  assert.match(hatHtml, /Haitian Creole/);
  assert.match(hatHtml, /(?:[?&]|&amp;)ui=fr(?:&|&amp;)lang=hat/);
  assert.match(hatHtml, /(?:[?&]|&amp;)bridge=fr/);

  const esHtml = fs.readFileSync(path.join(webDir, "pdf", "es", "index.html"), "utf8");
  assert.match(esHtml, /no se pierda, pero tenga vida eterna/);

  for (const workPath of [
    "evangelios/index.html",
    "evangelios/es/index.html",
    "evangelios/en/index.html",
    "felices/index.html",
    "felices/es/index.html",
    "felices/en/index.html",
  ]) {
    const raw = fs.readFileSync(path.join(webDir, workPath), "utf8");
    const plain = raw.replace(/<style[\s\S]*?<\/style>/g, " ").replace(/<script[\s\S]*?<\/script>/g, " ").replace(/<[^>]+>/g, " ");
    const words = plain.trim().split(/\s+/).filter(Boolean);
    assert.ok(words.length >= 200, `${workPath} must have >= 200 words of crawlable prose, got ${words.length}`);
    assert.match(raw, /\/(?:pdf|evangelios)\//);
  }
});

test("S_CLIR_BCP47_01_diglossic_bcp47_star_bridge_hub_spokes_and_decimal_budget", () => {
  const hatHtml = fs.readFileSync(path.join(webDir, "pdf", "hat", "index.html"), "utf8");
  assert.match(hatHtml, /^<!DOCTYPE html>\s*<html lang="ht" dir="ltr">/);
  assert.match(hatHtml, /<h1>Kreyòl ayisyen · Créole haïtien · Haitian Creole \(ht\/hat\)<\/h1>/);
  assert.match(hatHtml, /Bib la/);
  assert.match(hatHtml, /Jean 3:16/);
  assert.equal(hatHtml.includes(">JHN.3.16<"), false);

  const polHtml = fs.readFileSync(path.join(webDir, "pdf", "pol", "index.html"), "utf8");
  assert.match(polHtml, /^<!DOCTYPE html>\s*<html lang="pl" dir="ltr">/);
  assert.match(polHtml, /<h1>Polski · Polish \(pl\/pol\)<\/h1>/);
  assert.match(polHtml, /data-osis="JHN\.3\.16"/);

  const stpHtml = fs.readFileSync(path.join(webDir, "pdf", "stp", "index.html"), "utf8");
  assert.match(stpHtml, /^<!DOCTYPE html>\s*<html lang="es" dir="ltr">/);
  assert.match(stpHtml, /<blockquote class="qt" lang="stp" dir="ltr" data-osis="JHN\.3\.16">/);
  assert.match(stpHtml, /Juan 3:16/);
  assert.match(stpHtml, /"inLanguage":\["stp","es"\]/);
  assert.match(stpHtml, /"Tepehuano del Sur"/);
  assert.match(stpHtml, /"isRelatedTo":\{"@id":"https:\/\/ekovoz\.github\.io\/pdf\/es\/#doc"\}/);
  assert.match(stpHtml, /"translationOfWork":\{"@id":"https:\/\/ekovoz\.github\.io\/pdf\/es\/#book"\}/);

  const esHtml = fs.readFileSync(path.join(webDir, "pdf", "es", "index.html"), "utf8");
  const esTitle = (esHtml.match(/<title>([\s\S]*?)<\/title>/) || ["", ""])[1];
  assert.equal(esTitle.includes("Estados Unidos"), false, "/pdf/es/ <title> must not force Estados Unidos");
  assert.equal(esHtml.includes("(Dual-Anchor)"), false, "/pdf/es/ must not leak (Dual-Anchor)");
  assert.match(esHtml, /<details class="reg-group" id="hubSpokes" open>/);

  const arHtml = fs.readFileSync(path.join(webDir, "pdf", "ar", "index.html"), "utf8");
  const arTitle = (arHtml.match(/<title>([\s\S]*?)<\/title>/) || ["", ""])[1];
  assert.equal(arTitle.includes("Sudan"), false, "/pdf/ar/ <title> must not force Sudan");
  assert.match(arHtml, /Arabic \(ar\)/);

  for (const hub of ["es", "fr"]) {
    const hubHtml = fs.readFileSync(path.join(webDir, "pdf", hub, "index.html"), "utf8");
    assert.match(hubHtml, /<details class="reg-group" id="hubSpokes" open>/, `/pdf/${hub}/ must embed open Hub->Spokes nav`);
  }

  for (const rtlSlug of ["ar", "uig", "ckb", "mey"]) {
    const rtlHtml = fs.readFileSync(path.join(webDir, "pdf", rtlSlug, "index.html"), "utf8");
    assert.match(rtlHtml, /dir="rtl"/, `${rtlSlug} must preserve dir="rtl"`);
  }

  const sitemap = fs.readFileSync(path.join(webDir, "sitemap.xml"), "utf8");
  assert.equal(sitemap.includes("<changefreq>"), false);
  assert.equal(sitemap.includes("<priority>"), false);
  assert.match(sitemap, /<xhtml:link rel="alternate" hreflang="ht" href="https:\/\/ekovoz\.github\.io\/pdf\/hat\/" \/>/);
  const stpUrlBlock = sitemap.split("<url>").find((b) => b.includes("/pdf/stp/</loc>")) || "";
  assert.equal(stpUrlBlock.includes("xhtml:link"), false, "Class C stp must not receive hreflang alternates");

  const robots = fs.readFileSync(path.join(webDir, "robots.txt"), "utf8");
  assert.match(robots, /Sitemap:\s*https:\/\/ekovoz\.github\.io\/sitemap\.xml/);

  let totalWebBytes = 0;
  const walkBytes = (dir) => {
    for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, ent.name);
      if (ent.isDirectory()) walkBytes(full);
      else totalWebBytes += fs.statSync(full).size;
    }
  };
  walkBytes(webDir);
  assert.ok(totalWebBytes <= 30_000_000, `web/ (${totalWebBytes} B) exceeds 30,000,000 B decimal ceiling`);
  assert.equal(fs.existsSync(path.join(webDir, ".ortho")), false, "web/.ortho orphan cache must not exist");
});
}

// === [sauvola_canvas_oracle.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { binarizeSauvolaShafaitIntegral, computeEulerCharacteristic8GrayLut, convolveXerographicMtfGaussian, evaluateOpticalSauvolaPhotocopyOracle, filterEphemeralSubpixelIslands1px, rasterizeTypographicSpecimenGrayscale } = _imp12;
const { renderEditorialGraphicsAndPrintSpecsCard, simulateKanungoSauvolaGeneration } = _imp13;

// ============================================================================
// tests/web/sauvola_canvas_oracle.test.mjs — Suite determinista de SLICE-V2C-14 (D9B+ / DEB-V2C-09)
// Paridad bit a bit Shafait Float64Array O(1)/px vs Sauvola O(W^2), topología de Euler por bit-quads 2×2 de Gray,
// degradación de Kanungo, presupuesto < 1.5 ms y purga total de la fórmula lineal en drawer_print.js.
// ============================================================================



function binarizeSauvolaDirectReferenceO_W2(
  grayPixels,
  width,
  height,
  { windowSize = 15, k = 0.2, R = 128 } = {},
) {
  const w = width | 0;
  const h = height | 0;
  const radius = Math.max(1, (windowSize - 1) >> 1);
  const outMask = new Uint8Array(w * h);
  const invR = 1.0 / (R || 128.0);
  for (let y = 0; y < h; y += 1) {
    const y0 = Math.max(0, y - radius);
    const y1 = Math.min(h, y + radius + 1);
    for (let x = 0; x < w; x += 1) {
      const x0 = Math.max(0, x - radius);
      const x1 = Math.min(w, x + radius + 1);
      let s1 = 0.0;
      let s2 = 0.0;
      let area = 0;
      for (let yy = y0; yy < y1; yy += 1) {
        for (let xx = x0; xx < x1; xx += 1) {
          const val = grayPixels[yy * w + xx];
          s1 += val;
          s2 += val * val;
          area += 1;
        }
      }
      const mean = s1 / area;
      const variance = Math.max(0.0, s2 / area - mean * mean);
      const stdDev = Math.sqrt(variance);
      const threshold = mean * (1.0 + k * (stdDev * invR - 1.0));
      outMask[y * w + x] = grayPixels[y * w + x] <= threshold ? 1 : 0;
    }
  }
  return outMask;
}

const here = path.dirname(fileURLToPath(import.meta.url));
const webDir = path.resolve(here, "../../web");

test("SLICE_V2C_14_shafait_float64_integral_matches_direct_O_W2_sauvola_bit_for_bit", () => {
  const specimen = rasterizeTypographicSpecimenGrayscale({
    width: 88,
    height: 28,
    dpi: 300,
    strokePt: 0.85,
    lang: "stp",
    text: "guꞌ xoiꞌkam",
  });
  for (const k of [0.15, 0.2, 0.32, 0.4]) {
    const fastMask = binarizeSauvolaShafaitIntegral(specimen.grayPixels, specimen.width, specimen.height, {
      windowSize: 15,
      k,
      R: 128,
    });
    const refMask = binarizeSauvolaDirectReferenceO_W2(specimen.grayPixels, specimen.width, specimen.height, {
      windowSize: 15,
      k,
      R: 128,
    });
    assert.deepEqual(
      fastMask,
      refMask,
      `Shafait Float64Array O(1)/px mask must match direct O(W^2) Sauvola bit-for-bit for k=${k}`,
    );
  }
});

test("SLICE_V2C_14_gray_2x2_bit_quad_lut_computes_exact_8_connected_euler_topology", () => {
  const w = 16;
  const h = 16;

  // 1) Disco sólido 5×5 -> C_8 = 1, H_4 = 0 => chi_8 = 1
  const solidDisk = new Uint8Array(w * h);
  for (let y = 5; y <= 9; y += 1) {
    for (let x = 5; x <= 9; x += 1) solidDisk[y * w + x] = 1;
  }
  assert.equal(computeEulerCharacteristic8GrayLut(solidDisk, w, h), 1);

  // 2) Anillo cerrado 5×5 con agujero interior 3×3 -> C_8 = 1, H_4 = 1 => chi_8 = 0
  const singleRing = new Uint8Array(solidDisk);
  for (let y = 6; y <= 8; y += 1) {
    for (let x = 6; x <= 8; x += 1) singleRing[y * w + x] = 0;
  }
  assert.equal(computeEulerCharacteristic8GrayLut(singleRing, w, h), 0);

  // 3) Figura en '8' (1 componente conexa con 2 agujeros interiores) -> C_8 = 1, H_4 = 2 => chi_8 = -1
  const figureEight = new Uint8Array(w * h);
  for (let y = 2; y <= 12; y += 1) {
    for (let x = 4; x <= 10; x += 1) {
      const border = y === 2 || y === 7 || y === 12 || x === 4 || x === 10;
      if (border) figureEight[y * w + x] = 1;
    }
  }
  assert.equal(computeEulerCharacteristic8GrayLut(figureEight, w, h), -1);

  // 4) Tres puntos diacríticos disjuntos -> C_8 = 3, H_4 = 0 => chi_8 = 3
  const threeDots = new Uint8Array(w * h);
  threeDots[2 * w + 2] = 1;
  threeDots[2 * w + 12] = 1;
  threeDots[12 * w + 7] = 1;
  assert.equal(computeEulerCharacteristic8GrayLut(threeDots, w, h), 3);
});

test("SLICE_V2C_14_kanungo_sauvola_oracle_preserves_topology_deterministically_and_purges_DEB_V2C_09", () => {
  const iterations = 20;
  let firstReport = null;
  let lastReport = null;
  for (let i = 0; i < iterations; i += 1) {
    const rep = evaluateOpticalSauvolaPhotocopyOracle({
      genIndex: 2,
      sauvolaK: 0.22,
      dpi: 300,
      lang: "stp",
      text: "Ꞌeoꞌa",
    });
    if (i === 0) firstReport = rep;
    lastReport = rep;
    assert.equal(
      rep.eulerCharacteristicDelta,
      0,
      `Iteration ${i}: Generations 0..2 at 300 DPI must preserve exact Euler topology (Delta chi = 0)`,
    );
    assert.equal(rep.wcagPassAaa, true);
  }
  const stripVolatile = ({ elapsedMs: _elapsedMs, cacheHit: _cacheHit, ...deterministic }) => deterministic;
  assert.deepEqual(
    stripVolatile(firstReport),
    stripVolatile(lastReport),
    "Shafait-Sauvola + Gray Euler oracle must be deterministic across repeated runs without wall-clock flakiness",
  );
  assert.equal(lastReport.cacheHit, true, "Repeated oracle runs must hit deterministic LRU memoization cache");
  assert.equal(lastReport.eulerCharacteristicDelta, 0, "Generations 0..2 at 300 DPI must preserve exact Euler topology (Delta chi = 0)");
  assert.equal(lastReport.wcagPassAaa, true);

  // Derivadas jacobianas no nulas en drawer_print.js (conectado al oráculo real)
  const simGen0 = simulateKanungoSauvolaGeneration(0, 0.25, 300);
  const simGen5 = simulateKanungoSauvolaGeneration(5, 0.25, 300);
  const simKLow = simulateKanungoSauvolaGeneration(3, 0.16, 300);
  const simKHigh = simulateKanungoSauvolaGeneration(3, 0.38, 300);
  assert.ok(simGen0.contrastRatio > simGen5.contrastRatio, "Contrast must decrease across photocopy generations");
  assert.notEqual(simKLow.contrastRatio, simKHigh.contrastRatio, "Contrast must respond to Sauvola parameter k");
  assert.equal(simGen5.eulerCharacteristicDelta, 0);

  // Verificación de purga física de DEB-V2C-09
  const drawerPrintSrc = fs.readFileSync(path.join(webDir, "mostrador", "drawer_print.js"), "utf8");
  assert.equal(
    drawerPrintSrc.includes("14.8 - gen * 1.38"),
    false,
    "DEB-V2C-09: Linear mock formula '14.8 - gen * 1.38' must be completely purged from drawer_print.js",
  );
  assert.equal(
    drawerPrintSrc.includes("Δχ=0</text>"),
    false,
    "DEB-V2D-08: Hardcoded 'Δχ=0</text>' must be purged from SVG 1200x630 in drawer_print.js",
  );
});

test("SLICE_V2D_08_html5_canvas_2d_default_subpixel_persistence_filter_and_dynamic_svg_delta_chi", () => {
  // 1) Persistencia morfológica 1px: elimina polvo anti-aliasing aislado y cierra micro-poro 1px sin tocar ojales 3x3
  const w = 16;
  const h = 16;
  const noisyRing = new Uint8Array(w * h);
  for (let y = 4; y <= 10; y += 1) {
    for (let x = 4; x <= 10; x += 1) {
      noisyRing[y * w + x] = 1;
    }
  }
  for (let y = 6; y <= 8; y += 1) {
    for (let x = 6; x <= 8; x += 1) {
      noisyRing[y * w + x] = 0;
    }
  }
  // Polvo sub-píxel aislado de 1px + micro-poro cardinal de 1px dentro del trazo
  noisyRing[1 * w + 1] = 1;
  noisyRing[14 * w + 14] = 1;
  noisyRing[5 * w + 5] = 0; // rodeado por (4,5)=1, (6,5)=1, (5,4)=1, (5,6)=1
  assert.notEqual(computeEulerCharacteristic8GrayLut(noisyRing, w, h), 0);
  const cleanedRing = filterEphemeralSubpixelIslands1px(noisyRing, w, h);
  assert.equal(
    computeEulerCharacteristic8GrayLut(cleanedRing, w, h),
    0,
    "1px persistence filter must stabilize ring topology (chi_8 = 0) against subpixel dust and 1px pinholes",
  );

  // 2) Rasterización real HTML5 <canvas> 2D activa por defecto + invariancia DirectWrite vs FreeType (±16 niveles gris)
  const baseSdf = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    useBrowserCanvasIfAvailable: false,
  });
  const origDocument = globalThis.document;
  const makeMockCanvasDoc = (fringeBias) => ({
    createElement(tag) {
      if (String(tag).toLowerCase() !== "canvas") return {};
      let cw = 220;
      let ch = 64;
      return {
        get width() {
          return cw;
        },
        set width(v) {
          cw = v;
        },
        get height() {
          return ch;
        },
        set height(v) {
          ch = v;
        },
        getContext(kind) {
          if (kind !== "2d") return null;
          return {
            fillStyle: "#fff",
            font: "14px serif",
            textBaseline: "middle",
            fillRect() {},
            fillText() {},
            getImageData(_x, _y, reqW, reqH) {
              const rgba = new Uint8ClampedArray(reqW * reqH * 4);
              for (let p = 0; p < reqW * reqH; p += 1) {
                let g = baseSdf.grayPixels[p] ?? 247;
                if (g > 24 && g < 235) {
                  g = Math.max(0, Math.min(255, g + fringeBias));
                }
                rgba[p * 4] = g;
                rgba[p * 4 + 1] = g;
                rgba[p * 4 + 2] = g;
                rgba[p * 4 + 3] = 255;
              }
              return { data: rgba };
            },
          };
        },
      };
    },
  });

  try {
    globalThis.document = makeMockCanvasDoc(-16); // Subpixel DirectWrite
    const repDirectWrite = evaluateOpticalSauvolaPhotocopyOracle({
      genIndex: 2,
      sauvolaK: 0.24,
      dpi: 300,
      lang: "stp",
      text: "DirectWr",
    });
    globalThis.document = makeMockCanvasDoc(+16); // Subpixel FreeType
    const repFreeType = evaluateOpticalSauvolaPhotocopyOracle({
      genIndex: 2,
      sauvolaK: 0.24,
      dpi: 300,
      lang: "stp",
      text: "FreeType",
    });
    assert.equal(repDirectWrite.rasterSource, "html5_canvas");
    assert.equal(repFreeType.rasterSource, "html5_canvas");
    assert.equal(repDirectWrite.eulerCharacteristicDelta, 0);
    assert.equal(repFreeType.eulerCharacteristicDelta, 0);

    const cardHtml = renderEditorialGraphicsAndPrintSpecsCard({
      book: "JHN",
      chapter: 1,
      verse: 1,
      lang: "stp",
      activeGen: 2,
      sauvolaK: 0.24,
    });
    assert.match(cardHtml, /data-euler-delta="0"/);
    const decodedSvg = decodeURIComponent(cardHtml);
    assert.match(decodedSvg, /Contraste\s+\d+\.\d+:1\s+≥\s+7\.0:1\s+AAA<\/text>/);
    assert.match(cardHtml, /5_EULER_TOPOLOGY_GUARD/);
  } finally {
    if (origDocument === undefined) {
      delete globalThis.document;
    } else {
      globalThis.document = origDocument;
    }
  }
});

test("SLICE_EKO_V2E_09_lru32_memoization_and_mean_threshold_parity", () => {
  const r1 = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.27,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "LRU32Test",
    useBrowserCanvasIfAvailable: false,
  });
  const r2 = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.27,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "LRU32Test",
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(r1.cacheHit, false);
  assert.equal(r2.cacheHit, true);
  assert.equal(r1.meanThreshold, r2.meanThreshold);
  assert.ok(r1.meanThreshold > 100 && r1.meanThreshold < 250);
  assert.equal(r1.contrastRatio, r2.contrastRatio);
});

test("SLICE_EKO_V2G_19_separable_mtf3_gaussian_convolution_and_zero_synthetic_toner_gain", () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/datos/sauvola_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("strokeTonerGain"),
    false,
    "DEBRIS-V2G-15: synthetic strokeTonerGain = gen * 4.4 must be physically purged",
  );

  const specimen = rasterizeTypographicSpecimenGrayscale({
    width: 88,
    height: 28,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "MTF3",
    useBrowserCanvasIfAvailable: false,
  });
  const mtf3 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, {
    genIndex: 3,
    dpi: 300,
    strokePt: 0.85,
  });
  assert.ok(Math.abs(mtf3.sigmaMm - 0.26) < 0.005, `Expected sigma_3 ≈ 0.26 mm, got ${mtf3.sigmaMm}`);
  assert.ok(mtf3.blurredPixels instanceof Uint8Array && mtf3.blurredPixels.length === 88 * 28);
});

test("SLICE_EKO_V2H_19_real_sfnt_ttf_300dpi_glyph_contours_and_21x21_gaussian_zero_magic_018", () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/datos/sauvola_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("0.18"),
    false,
    "DEBRIS-V2H-16: magic 0.18 attenuation factor must be physically purged from sauvola_canvas_oracle.js",
  );

  const charisBytes = new Uint8Array(
    fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")),
  );
  const sfntSpecimen = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "guꞌ",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(sfntSpecimen.source, "sfnt_ttf_300dpi");
  assert.equal(sfntSpecimen.width, 220);
  assert.equal(sfntSpecimen.height, 64);

  const mtf3 = convolveXerographicMtfGaussian(sfntSpecimen.grayPixels, 220, 64, {
    genIndex: 3,
    dpi: 300,
    strokePt: 0.85,
  });
  assert.equal(mtf3.kernelRadiusPx, 10, "300 DPI Gen 3 Gaussian radius ceil(3 * 3.0709) must be 10 px (21x21)");
  assert.ok(Math.abs(mtf3.sigmaPx - (0.26 * 300) / 25.4) < 0.01);

  const oracleRep = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.24,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "guꞌ xoiꞌkam",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(oracleRep.rasterSource, "sfnt_ttf_300dpi");
  assert.equal(oracleRep.eulerCharacteristicDelta, 0);
  assert.equal(oracleRep.wcagPassAaa, true);
});

test("SLICE_EKO_V2I_13_composite_glyph_diacritics_in_charissil_and_zero_meanThresholdApprox_tautology", () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/datos/sauvola_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("meanThresholdApprox"),
    false,
    "DEBRIS-V2I-06: Tautological px <= px + 64 (meanThresholdApprox) must be physically purged",
  );

  const charisBytes = new Uint8Array(
    fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")),
  );
  const baseA = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "a",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  const compositeAcuteA = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "á",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  const compositeTildeN = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "ñ",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(compositeAcuteA.source, "sfnt_ttf_300dpi");
  assert.equal(compositeTildeN.source, "sfnt_ttf_300dpi");

  const countDarkPixels = (buf) => buf.reduce((acc, v) => acc + (v < 100 ? 1 : 0), 0);
  const inkBaseA = countDarkPixels(baseA.grayPixels);
  const inkAcuteA = countDarkPixels(compositeAcuteA.grayPixels);
  const inkTildeN = countDarkPixels(compositeTildeN.grayPixels);
  assert.ok(
    inkAcuteA > inkBaseA,
    `Composite glyph á (${inkAcuteA} ink px) must include acute diacritic above base a (${inkBaseA} ink px)`,
  );
  assert.ok(inkTildeN > 20, `Composite glyph ñ must rasterize real contours (${inkTildeN} ink px)`);

  const cardWithTtf = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    text: "áéíóúñ",
    lang: "es",
    activeGen: 3,
    sauvolaK: 0.24,
    ttfBytes: charisBytes,
  });
  assert.match(cardWithTtf, /data-sauvola-pass="true"/);
});

test("SLICE_EKO_V2K_23_smooth_opc_bias_un_fudged_local_sauvola_and_script_fonts", async () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/datos/sauvola_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("selectivityRatio"),
    false,
    "DEBRIS-V2K-11: Artificial selectivityRatio contrast fudge factor must be physically purged",
  );
  assert.equal(
    oracleSrc.includes('text = "eo"'),
    false,
    "DEBRIS-V2K-11: Synthetic default text 'eo' must be replaced by script-aware defaults",
  );
  const drawerPrintSrc = fs.readFileSync(
    path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador/drawer_print.js"),
    "utf8",
  );
  const dosisSrc = fs.readFileSync(
    path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador/dosis.js"),
    "utf8",
  );
  assert.equal(
    drawerPrintSrc.includes('"eo"') || dosisSrc.includes('"eo"'),
    false,
    "DEBRIS-V2LB-05 / V2LB-11: Synthetic sample text 'eo' must be purged from drawer_print.js and dosis.js",
  );

  const { resolveOracleSpecimenDefaults } = await import("../../web/datos/sauvola_oracle.js");
  const { simulateThirdGenPhotocopySauvola } = await import("../../web/datos/typography_lab.js");
  const heSim3 = simulateThirdGenPhotocopySauvola({ lang: "he", strokePt: 0.85, k: 0.24, R: 128 });
  assert.equal(heSim3.lang, "he");
  assert.ok(heSim3.text && !/^\s*eo\s*$/i.test(heSim3.text));
  const heDef = resolveOracleSpecimenDefaults("he", "");
  assert.ok(heDef.cssFontStack.includes("Cardo") && !heDef.cssFontStack.includes("Charis SIL"));
  const grcDef = resolveOracleSpecimenDefaults("grc", "");
  assert.ok(grcDef.cssFontStack.includes("Garamond") && !grcDef.cssFontStack.includes("Charis SIL"));
  const zhDef = resolveOracleSpecimenDefaults("zh-Hans", "");
  assert.ok(zhDef.cssFontStack.includes("Noto Sans SC"));

  const specimen = rasterizeTypographicSpecimenGrayscale({
    width: 88,
    height: 28,
    dpi: 300,
    lang: "es",
    text: "guꞌ",
    useBrowserCanvasIfAvailable: false,
  });
  const t74 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, { genIndex: 3, dpi: 300, strokePt: 0.74 }).opcBiasThreshold;
  const t75 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, { genIndex: 3, dpi: 300, strokePt: 0.75 }).opcBiasThreshold;
  const t76 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, { genIndex: 3, dpi: 300, strokePt: 0.76 }).opcBiasThreshold;
  assert.ok(t74 < t75 && t75 < t76, `opcBiasThreshold must increase monotonically: ${t74} < ${t75} < ${t76}`);
  assert.ok(t75 - t74 < 5.0 && t76 - t75 < 5.0, `opcBiasThreshold must be C1 smooth across 0.75 (got deltas ${t75 - t74}, ${t76 - t75})`);

  const charisBytes = new Uint8Array(
    fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")),
  );
  const rep = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.24,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "En el principio",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(rep.wcagPassAaa, true);
  assert.ok(rep.meanThreshold > 100 && rep.meanThreshold < 250);

  const cardHtml = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    text: "En el principio",
    lang: "es",
    activeGen: 3,
    sauvolaK: 0.25,
    uiLocale: "es",
  });
  assert.match(cardHtml, /class="photocopy-badges-row photocopy-segmented-bar"/);
  assert.match(cardHtml, /class="photocopy-preview-img"/);
  assert.match(cardHtml, /data-euler-delta="0"/);

  const g0 = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 0, sauvolaK: 0.20, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  const g1 = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 1, sauvolaK: 0.22, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  const g3 = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 3, sauvolaK: 0.27, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  assert.ok(g0.contrastRatio >= g1.contrastRatio, `Orig contrast (${g0.contrastRatio}) must be >= G1 (${g1.contrastRatio})`);
  assert.ok(g1.contrastRatio >= g3.contrastRatio, `G1 contrast (${g1.contrastRatio}) must be >= G3 (${g3.contrastRatio})`);
  assert.equal(Array.isArray(rep.stages5Labels) && rep.stages5Labels.length === 5, true);
  assert.equal(rep.stages5Labels.some((lbl) => /_/.test(lbl)), false, "Sauvola labels must not leak UPPER_SNAKE_CASE");
});

test("SLICE_HIG4_B06: renderGlyphContourSampleToCanvas rechaza fallback silencioso y consume f32Stream WASM", async () => {
  const { renderGlyphContourSampleToCanvas } = await import("../../web/datos/typography_lab.js");
  const { extractGlyphContoursFromWasmF32 } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const previewSrc = fs.readFileSync(path.join(webDir, "datos", "typography_lab.js"), "utf8");
  assert.equal(previewSrc.includes("typesetWorkerWasmExports"), false, "Dead state.typesetWorkerWasmExports read must stay purged");
  assert.equal(previewSrc.includes("layout-wireframe"), false, "Silent wireframe fallback must stay purged");

  const mockCanvas = { attrs: {}, width: 240, height: 140, setAttribute(k, v) { this.attrs[k] = v; } };
  assert.throws(
    () => renderGlyphContourSampleToCanvas(mockCanvas, { sampleText: "A" }),
    /WASM_CONTOUR_EXTRACTION_REQUIRED/,
  );

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const f32Bytes = extractGlyphContoursFromWasmF32({ fontBytes, wasmBytes, codepoint: 65 });
  const okRes = renderGlyphContourSampleToCanvas(mockCanvas, { sampleText: "A", f32Stream: f32Bytes, outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(okRes.mode, "wasm-contours");
  assert.equal(okRes.extFlags, 3);
  assert.ok(okRes.contourOpsCount > 5);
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
    assert.match(panelHtml, /Biblias completas: 1 · Capítulos en caché: 0 · En catálogo: 38/);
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
}
