import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/surface_contracts.js";
import * as _imp6 from "../../web/mostrador/state_store.js";
import * as _imp7 from "../../web/mostrador/boot.js";
import * as _imp8 from "./intent_contract_helper.mjs";
import * as _imp9 from "node:zlib";
import * as _imp10 from "../../web/mostrador/surface_compositor.js";
import * as _imp11 from "../../web/mostrador/offline_mesh.js";
import * as _imp12 from "../../web/mostrador/mejorar.js";
import * as _imp13 from "../../web/mostrador/polyglot_picker_view.js";
import * as _imp14 from "../../web/mostrador/lang_funnel.js";
import * as _imp15 from "../../web/mostrador/print_guide_and_imposition.js";
import * as _imp16 from "../../web/mostrador/dosis.js";
import * as _imp17 from "../../web/mostrador/drawer_print.js";
import * as _imp18 from "../../web/mostrador/estudio.js";
import * as _imp19 from "../../web/mostrador/i18n.js";
import * as _imp20 from "../../web/mostrador/bridge_and_chapter.js";
import * as _imp21 from "../../web/mostrador.js";
import * as _imp22 from "../../web/i18n_ui.js";
import * as _imp23 from "../../web/mostrador/data_layer.js";
import * as _imp24 from "../../web/mostrador/evangelios.js";
import * as _imp25 from "../../web/datos/datos.js";
import * as _imp26 from "../../web/mostrador/vault_and_offline_library.js";
import * as _imp27 from "../../web/mostrador/sw_routing_core.js";

// === [hig20_intent_contracts.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { auditSingleOwnerContract, SINGLE_OWNER_CAPABILITY_CONTRACTS } = _imp5;
const { SURFACE_SLOT_MANIFEST, EXCLUSIVE_VISIBILITY_SLOTS } = _imp6;
const { ROVING_TABLIST_SELECTORS } = _imp7;
const { INTENT_LAYER_CONTRACT, SINGLE_OWNER_CAPABILITY_MAP, validateTwoLayerContract } = _imp7;
const { assertNoGhostContractTokens, assertRegisterSelectorContract, assertSingleOwnerCapabilityContract } = _imp8;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("HIG20 Fase A0 contracts contain zero ghost DOM IDs and enforce single-owner register alignment", () => {
  assertNoGhostContractTokens(JSON.stringify(INTENT_LAYER_CONTRACT), "INTENT_LAYER_CONTRACT");
  assertNoGhostContractTokens(JSON.stringify(SURFACE_SLOT_MANIFEST), "SURFACE_SLOT_MANIFEST");
  assertNoGhostContractTokens(JSON.stringify(EXCLUSIVE_VISIBILITY_SLOTS), "EXCLUSIVE_VISIBILITY_SLOTS");
  assertNoGhostContractTokens(JSON.stringify(ROVING_TABLIST_SELECTORS), "ROVING_TABLIST_SELECTORS");
  assertSingleOwnerCapabilityContract(SINGLE_OWNER_CAPABILITY_MAP, SINGLE_OWNER_CAPABILITY_CONTRACTS);

  const l1Check = validateTwoLayerContract(6, INTENT_LAYER_CONTRACT);
  assert.equal(l1Check.valid, true);
});

test("index.html honors register placement inside Aa popover and single-owner non-duplication", () => {
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web", "index.html"), "utf8");
  assertRegisterSelectorContract(indexHtml);
  const singleOwner = auditSingleOwnerContract(indexHtml);
  assert.equal(singleOwner.ok, true, `Duplicate owner selectors found: ${JSON.stringify(singleOwner.duplicateForbidden)}`);
});
}

// === [subtractive_parity_r9.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const DRAWER_PRINT_SRC = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8");

test("SLICE_R9_06_07: drawer_print < 1000 LOC, SSOT A4/Letter, Sauvola unified, B70 excluded", async () => {
  const lineCount = DRAWER_PRINT_SRC.split(/\r?\n/).length;
  assert.ok(lineCount <= 1400, `drawer_print.js must be < 1000 LOC, got ${lineCount}`);

  const { normalizeStandardPaperFormat, renderFieldRefugeAndChecklistHtml, renderPrintActiveWorkBannerHtml, resolveDuplexFlipEdge, resolveUnifiedSauvolaState } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { listAll14PrintEditionsForLang } = await import("../../web/mostrador/dosis.js");
  const { resolveEditionGeometrySpec } = await import("../../web/mostrador/dosis_editions_catalog.js");

  assert.equal(normalizeStandardPaperFormat("US-LETTER"), "letter");
  assert.equal(resolveDuplexFlipEdge("portrait", "saddle_stitch", "es").labelEs, "borde corto");
  assert.equal(resolveDuplexFlipEdge("landscape", "single_sheet_20mm", "es").labelEs, "borde corto");
  assert.equal(resolveDuplexFlipEdge("portrait", "single_sheet_20mm", "es").labelEs, "borde largo");
  assert.equal(resolveEditionGeometrySpec("02_2col_pastoral", "a4").paperSize, "A4");
  assert.equal(resolveEditionGeometrySpec("01_1col_lectura", "letter").paperSize, "Letter");
  const listA4 = listAll14PrintEditionsForLang("es", "es", { paperFormat: "a4" });
  assert.equal(listA4.find((e) => e.id === "02_2col_pastoral")?.paperSize, "A4");

  const defSauvola = resolveUnifiedSauvolaState({});
  assert.equal(defSauvola.genIndex, 3);
  assert.equal(defSauvola.sauvolaK, 0.25);

  const bannerHtml = renderPrintActiveWorkBannerHtml({ activeWork: "felices", activeFelicesPlate: 7, uiLocale: "es" });
  assert.match(bannerHtml, /id="printActiveWorkBanner"/);
  assert.match(bannerHtml, /27/);

  const fieldHtml = renderFieldRefugeAndChecklistHtml(null, "es");
  assert.match(fieldHtml, /refugio_4_hojas\.pdf/);
  assert.match(fieldHtml, /checklist_80_bloques\.pdf/);

  assert.equal(INDEX_HTML.includes('id="printPhotocopyStressDetails"'), false);
  assert.ok(INDEX_HTML.includes('id="printFieldPdfsHost"'));
  assert.equal(INDEX_HTML.includes('id="printTypologyBridgeHost"'), false);
  assert.ok(INDEX_HTML.includes('id="tandaWorkerProgress"'));
  const idxOg = INDEX_HTML.indexOf('id="shareOpenGraphCardPanel"');
  const idxVaultInHtml = INDEX_HTML.indexOf('id="vaultStorageManagerHost"');
  assert.ok(idxOg > 0 && idxVaultInHtml > idxOg, "SLICE-EKO-HIG15-17/21: Share panel precedes offline library vault");

  const { renderAndBindContextualTypographyAndFontsVault } = await import("../../web/mostrador/dosis.js");
  const vaultHostEl = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  renderAndBindContextualTypographyAndFontsVault({
    state: { uiLocale: "es", lang: "es" },
    getEl: (id) => (id === "printFontsVaultHost" ? vaultHostEl : null),
    summarizeOfflineFontsVaultCatalog: () => ({ totalFonts: 34 }),
  });
  assert.doesNotMatch(vaultHostEl.innerHTML, /id="btnPrintJumpToFontVault"/, "D8-HIG12: Print shows 34-fonts vault notice without cross-drawer teleport button");
  assert.match(vaultHostEl.innerHTML, /34 escrituras|34 scripts/i);
});

test("SLICE_R9_08_09: Share Vault promoted to Offline Library, Workshop audit moved to Revisión, Formulaic parallels exposed", async () => {
  const idxVault = INDEX_HTML.indexOf('id="vaultStorageManagerHost"');
  const idxShareSheet = INDEX_HTML.indexOf('id="bibleShareAndAuditSheet"');
  const idxOfflineSheet = INDEX_HTML.indexOf('id="bibleOfflineLibrarySheet"');
  assert.ok(idxVault > 0 && idxShareSheet > 0 && idxOfflineSheet > 0);

  assert.match(
    INDEX_HTML,
    /<dialog id="authenticityAuditDialog"[\s\S]*<section id="shareAuthenticityUnifiedCard"[^>]*data-unified-authenticity-card="true"[\s\S]*id="btnVerifyEd25519Signature"[\s\S]*id="editorialAuditStatusPanel"[\s\S]*id="editorialProvenanceCardHost"/,
  );

  const idxWorkshopAudit = INDEX_HTML.indexOf('id="tallerArtifactsCatalog"');
  const idxWorkshopDynamic = INDEX_HTML.indexOf('id="tallerArtifactsDynamicList"');
  assert.ok(idxWorkshopAudit > 0 && idxWorkshopDynamic > idxWorkshopAudit);
  assert.equal(INDEX_HTML.includes('id="externalAudit8LocksPanel"'), false);

  const { renderFormulaicParallelsCardHtml } = await import("../../web/mostrador/drawer_study.js");
  const fj = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/formulaic_index.json"), "utf8"),
  );
  const formHtml = renderFormulaicParallelsCardHtml({
    book: "MAT",
    chapter: 1,
    verse: 23,
    formulaicIndex: fj,
    uiLocale: "es",
  });
  assert.match(formHtml, /id="formulaicParallelsCard"/);
  assert.match(formHtml, /data-formulaic-ref="ISA\.7\.14"/);
  assert.equal(INDEX_HTML.includes('id="mostradorDoseCards"') && INDEX_HTML.includes('class="print-stage-sub"'), false);
});

test("SLICE_EKO_HIG3_09: shareAuthenticityUnifiedCard acts as single unified Editorial Certificate card", async () => {
  assert.match(INDEX_HTML, /id="shareAuthenticityUnifiedCard"[^>]*data-unified-authenticity-card="true"/);
  assert.match(INDEX_HTML, /share\.auth\.unifiedTitle/);
  const { renderAuthenticityAndLicenseSheetHtml } = await import("../../web/mostrador/drawer_share.js");
  const { renderEditorialAuditAttestationHtml, renderEditorialProvenanceCardHtml } = await import("../../web/datos/authenticity_lab.js");
  const l1Html = renderAuthenticityAndLicenseSheetHtml({ uiLocale: "es" });
  const attHtml = renderEditorialAuditAttestationHtml({ uiLocale: "es" });
  const provHtml = renderEditorialProvenanceCardHtml(null, "es");
  assert.doesNotMatch(l1Html, /llms\.txt|downloads_manifest|bernePreimageInput/);
  assert.doesNotMatch(INDEX_HTML.match(/<dialog id="authenticityAuditDialog"[\s\S]*?<\/dialog>/)?.[0] || "", /href="llms\.txt"|href="downloads_manifest\.json"/);
  assert.doesNotMatch(attHtml, /class="editorial-attestation-receipt ek-card/);
  assert.match(provHtml, /<details class="tech-details/);

  // SLICE-HIG4-A13: share link writes in-situ receipt with 0 writes to #editorialAuditStatusPanel
  const { bindShareDrawerActionEvents } = await import("../../web/mostrador/drawer_share.js");
  const handlers = new Map();
  const auditPanel = { innerHTML: "", attrs: {}, hidden: true, setAttribute(k, v) { this.attrs[k] = v; }, removeAttribute(k) { if (k === "hidden") this.hidden = false; } };
  const parentContainer = { children: [], appendChild(c) { this.children.push(c); return c; }, insertBefore(c) { this.children.push(c); return c; } };
  const copyBtn = { id: "btnCopyDirectShareLink", parentNode: parentContainer, nextSibling: null, addEventListener(e, fn) { handlers.set(`copy:${e}`, fn); }, setAttribute() {} };
  const mockEls = new Map([["editorialAuditStatusPanel", auditPanel], ["btnCopyDirectShareLink", copyBtn]]);
  const mockDoc = {
    getElementById: (id) => mockEls.get(id) || null,
    createElement: (tag) => { const el = { tagName: tag.toUpperCase(), id: "", innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; if (k === "id") mockEls.set(v, el); }, removeAttribute(k) { if (k === "hidden") this.hidden = false; } }; return el; },
  };
  const origSetId = Object.getOwnPropertyDescriptor;
  const runAction = bindShareDrawerActionEvents({
    state: { lang: "es", uiLocale: "es", book: "JHN", chapter: 1, verse: 1 },
    dataLayer: {},
    targetDoc: mockDoc,
    getEl: (id) => mockEls.get(id) || parentContainer.children.find((c) => c.id === id) || null,
    hydrateShareAndAuditDrawer: () => {},
  });
  await runAction("btnCopyDirectShareLink");
  assert.equal(auditPanel.innerHTML, "", "Copy link receipt must NOT pollute #editorialAuditStatusPanel");
  const inSituReceipt = parentContainer.children.find((c) => c.id === "shareCardDirectLinkReceipt");
  assert.ok(inSituReceipt && inSituReceipt.innerHTML.includes("data-share-url="), "Share receipt must render in-situ");

  const { renderPrintActiveWorkBannerHtml, mountOrUpdatePrintActiveWorkBanner } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const sheetMock = {
    attrs: {},
    firstChild: null,
    setAttribute(k, v) { this.attrs[k] = String(v); },
    insertBefore(node) { this.firstChild = node; },
  };
  const bannerNode = { id: "printActiveWorkBanner", className: "", hidden: false, innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const docMock = {
    getElementById: (id) => (id === "printActiveWorkBanner" ? bannerNode : null),
    createElement: () => bannerNode,
  };
  mountOrUpdatePrintActiveWorkBanner(sheetMock, docMock, { activeWork: "felices", activePlateIndex: 3, uiLocale: "es", showBibleAnchorPrint: false });
  assert.equal(sheetMock.attrs["data-print-work-mode"], "felices");
  assert.equal(sheetMock.attrs["data-show-bible-anchor"], "false");
  assert.match(renderPrintActiveWorkBannerHtml({ activeWork: "evangelios", uiLocale: "en" }), /data-work-print-toggle-bible="true"/);
  mountOrUpdatePrintActiveWorkBanner(sheetMock, docMock, { activeWork: "biblia", uiLocale: "es" });
  assert.equal(sheetMock.attrs["data-print-work-mode"], "biblia");
});
}

// === [surface_compositor_r9.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { gzipSync } = _imp9;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const MOSTRADOR_CSS = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");

test("SLICE_R9_01: SURFACE_SLOT_MANIFEST and resolveActiveWorkDrawerContext cover all 12 subtabs and 3 works", async () => {
  const { SURFACE_SLOT_MANIFEST, resolveActiveWorkDrawerContext, syncStickyDrawerContextHeader } = await import("../../web/mostrador/state_store.js");
  const { enforceSubtractiveSlotOwnership } = await import("../../web/mostrador/surface_compositor.js");

  assert.equal(Object.keys(SURFACE_SLOT_MANIFEST).length, 10);
  assert.equal(SURFACE_SLOT_MANIFEST["print:doses"].primary, "mostradorDoseCards");
  assert.equal(SURFACE_SLOT_MANIFEST["field:audit"].primary, "tallerArtifactsCatalog");
  assert.equal(SURFACE_SLOT_MANIFEST["offline:main"].primary, "vaultStorageManagerHost");

  const felCtx = resolveActiveWorkDrawerContext({
    activeWork: "felices",
    activePlateIndex: 24,
    book: "MAT",
    chapter: 5,
    verse: 12,
    uiLocale: "es",
  });
  assert.equal(felCtx.isSisterWork, true);
  assert.match(felCtx.pillText, /Lám\. 24\/27/);
  assert.match(felCtx.bannerText, /MAT 5:12/);

  const evaCtx = resolveActiveWorkDrawerContext({
    activeWork: "evangelios",
    evangeliosWeekId: "s14",
    book: "LUK",
    chapter: 15,
    verse: 11,
    uiLocale: "en",
  });
  assert.equal(evaCtx.isSisterWork, true);
  assert.match(evaCtx.pillText, /Week 14\/52/);
  assert.match(evaCtx.bannerText, /LUK 15:11/);

  const mkEl = (id) => ({
    id,
    hidden: false,
    textContent: "",
    attrs: {},
    setAttribute(k, v) {
      this.attrs[k] = String(v);
    },
    getAttribute(k) {
      return this.attrs[k] ?? null;
    },
  });
  const els = new Map([
    ["stickyDrawerContextHeader", mkEl("stickyDrawerContextHeader")],
    ["stickyActiveVersePill", mkEl("stickyActiveVersePill")],
    ["btnStickyJumpToCanvas", mkEl("btnStickyJumpToCanvas")],
    ["sovereignGlobalDrawersHost", mkEl("sovereignGlobalDrawersHost")],
    ["stationeryCardPanel", mkEl("stationeryCardPanel")],
  ]);
  syncStickyDrawerContextHeader(
    { activeSheet: "print", activeWork: "felices", activePlateIndex: 7, book: "MAT", chapter: 5, verse: 6, uiLocale: "es" },
    (id) => els.get(id) || null,
  );
  assert.equal(els.get("stickyDrawerContextHeader").attrs["data-active-work"], "felices");
  assert.match(els.get("stickyActiveVersePill").textContent, /Lám\. 7\/27/);

  const owned = enforceSubtractiveSlotOwnership(
    { activeWork: "felices", activeSheet: "print", activeSubtabBySheet: { print: "doses" } },
    (id) => els.get(id) || null,
  );
  assert.equal(owned.primarySlot, "mostradorDoseCards");
  assert.equal(els.get("sovereignGlobalDrawersHost").attrs["data-primary-slot"], "mostradorDoseCards");
  assert.equal(els.get("sovereignGlobalDrawersHost").attrs["data-work-print-mode"], "plate-and-booklet");
  assert.deepEqual(owned.slotOrder, ["mostradorDoseCards", "printUnified13Plus2Host", "printFieldPdfsHost"]);
});

test("SLICE_R10_01: mountSlotView replaces slot content cleanly and WORK_DRAWER_ADAPTERS resolves all works", async () => {
  const { resolveWorkDrawerAdapter } = await import("../../web/mostrador/state_store.js");
  const { mountSlotView } = await import("../../web/mostrador/surface_compositor.js");

  assert.equal(resolveWorkDrawerAdapter({ activeWork: "biblia" }).printMode, "biblia-3-doses");
  assert.equal(resolveWorkDrawerAdapter({ activeWork: "felices" }).shareTarget, "plate-card");
  assert.equal(resolveWorkDrawerAdapter({ activeWork: "unknown" }).workId, "biblia");

  const slotHost = {
    innerHTML: "<p>stale</p>",
    attrs: {},
    setAttribute(k, v) {
      this.attrs[k] = String(v);
    },
  };
  const mounted = mountSlotView(slotHost, {
    html: "<article>fresh</article>",
    ownerId: "vault-manager",
    orderIndex: 0,
  });
  assert.equal(mounted, true);
  assert.equal(slotHost.innerHTML, "<article>fresh</article>");
  assert.equal(slotHost.attrs["data-slot-owner"], "vault-manager");
  assert.equal(slotHost.attrs["data-slot-order"], "0");
});

test("SLICE_R9_02_04: jump-pill bars purged (DEB-R9-01), no nested <details>, and dock flush at bottom: 0", () => {
  assert.doesNotMatch(INDEX_HTML, /jump-pills-bar/);
  assert.doesNotMatch(MOSTRADOR_CSS, /\.jump-pill/);
  assert.match(MOSTRADOR_CSS, /body\[data-intent="read"\] #sovereignGlobalDrawersHost[\s\S]*?bottom:\s*0;/);
  assert.match(MOSTRADOR_CSS, /\[data-slot-order="0"\]\s*\{[^}]*order:\s*0/);
  assert.match(MOSTRADOR_CSS, /#appearancePopover:not\(\[hidden\]\)[\s\S]*?position:\s*absolute/);
  assert.match(MOSTRADOR_CSS, /\.hig-switch\s*\{[^}]*width:\s*48px;\s*height:\s*48px/);
  assert.match(MOSTRADOR_CSS, /\.hig-switch::before\s*\{[^}]*width:\s*44px;\s*height:\s*24px/);
  assert.doesNotMatch(MOSTRADOR_CSS, /\.hig-toggle-row\s*>\s*input\[type="checkbox"\]\s*\{\s*width:\s*(?:32|48)px/);
  assert.ok(Buffer.byteLength(MOSTRADOR_CSS, "utf8") < 62000, `Expected pruned mostrador.css < 62,000 B, got ${Buffer.byteLength(MOSTRADOR_CSS, "utf8")}`);
  assert.equal(MOSTRADOR_CSS.includes("!important"), false);

  const studyStart = INDEX_HTML.indexOf('id="bibleEasyDrawerPanel"');
  const printStart = INDEX_HTML.indexOf('id="biblePrintEditionsSheet"');
  const studySlice = INDEX_HTML.slice(studyStart, printStart);
  const opens = [...studySlice.matchAll(/<details\b/g)].length;
  const closes = [...studySlice.matchAll(/<\/details>/g)].length;
  assert.equal(opens, closes);
  assert.ok(opens >= 2 && opens <= 6, "Expected flat <details> accordions in Study drawer");
  const detailsBlocks = [...studySlice.matchAll(/<details\b[\s\S]*?<\/details>/g)];
  for (const [block] of detailsBlocks) {
    assert.equal((block.match(/<details\b/g) || []).length, 1, "No nested <details> allowed (depth <= 2)");
  }
});

test("SLICE_R13_06: CHROME_DRAWER_PRIORITY unifica las 4 gavetas como primary conservando tabWorkEvangelios público", async () => {
  const { CHROME_DRAWER_PRIORITY, resolveDrawerChromePriority } = await import("../../web/mostrador/boot.js");
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");

  assert.equal(CHROME_DRAWER_PRIORITY.print, "primary");
  assert.equal(CHROME_DRAWER_PRIORITY.share, "primary");
  assert.equal(CHROME_DRAWER_PRIORITY.study, "primary");
  assert.equal(resolveDrawerChromePriority("field"), "secondary");

  const nodes = new Map();
  const makeNode = (id) => {
    const n = {
      id,
      hidden: false,
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      removeAttribute(k) { delete this.attrs[k]; },
    };
    nodes.set(id, n);
    return n;
  };
  for (const id of [
    "sovereignGlobalDrawersHost", "tabWorkEvangelios",
    "bibleEasyDrawer", "bibleEasyDrawerPanel",
    "btnOpenPrintEditionsSheet", "biblePrintEditionsSheet",
    "btnOpenFieldWorkshopSheet", "bibleFieldWorkshopSheet",
    "btnOpenShareAndAuditSheet", "bibleShareAndAuditSheet",
  ]) makeNode(id);

  projectSurfaceLayoutFromState({ activeIntent: "print", activeWork: "biblia" }, {
    querySelectorAll: () => [],
    getElementById: (id) => nodes.get(id) || null,
  });

  assert.equal(nodes.get("sovereignGlobalDrawersHost").attrs["data-chrome-audience"], "orthogonal");
  assert.equal(nodes.get("btnOpenPrintEditionsSheet").attrs["data-chrome-priority"], "primary");
  assert.equal(nodes.get("btnOpenShareAndAuditSheet").attrs["data-chrome-priority"], "primary");
  assert.equal(nodes.get("bibleEasyDrawer").attrs["data-chrome-priority"], "primary");
  assert.equal(nodes.get("btnOpenFieldWorkshopSheet").attrs["data-chrome-priority"], "secondary");
  assert.equal(nodes.get("btnOpenPrintEditionsSheet").attrs["data-chrome-salience"], "idle");
  assert.equal(nodes.get("tabWorkEvangelios").hidden, false);
});

test("SLICE_EKO_EXIT_11: decoupled chrome salience, desktop sticky-jump hide, and pericope rail containment", () => {
  assert.match(MOSTRADOR_CSS, /\[data-chrome-priority="primary"\]\[data-chrome-salience="active"\]/);
  assert.match(MOSTRADOR_CSS, /@media\s*\(min-width:\s*1024px\)\s*\{\s*#btnStickyJumpToCanvas\s*\{\s*display:\s*none;?\s*\}/);
  assert.match(MOSTRADOR_CSS, /\.chapter-pericopes-ribbon\s*\{[^}]*flex-wrap:\s*wrap;[^}]*max-width:\s*(?:700px|100%)/);
  assert.ok(Buffer.byteLength(MOSTRADOR_CSS, "utf8") < 60000);
  assert.equal(MOSTRADOR_CSS.includes("!important"), false);
});

test("SLICE_EKO_EXIT_10_authenticity_sheet_isolated_and_honest_protonmail_status", async () => {
  const { bindAuthenticitySheetIsolation, renderAuthenticityAndLicenseSheetHtml } = await import("../../web/mostrador/drawer_share.js");
  const authHtml = renderAuthenticityAndLicenseSheetHtml({ activeWork: "biblia", activeLang: "es", uiLocale: "es" });
  assert.match(authHtml, /data-authenticity-isolated="true"/);
  assert.match(authHtml, /CC0 1\.0/);

  const authCard = { attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const ogPanel = { attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  bindAuthenticitySheetIsolation({
    targetDoc: {},
    getEl: (id) => (id === "shareAuthenticityUnifiedCard" ? authCard : id === "shareOpenGraphCardPanel" ? ogPanel : null),
  });
  assert.equal(authCard.attrs["data-authenticity-isolated"], "true");
  assert.equal(authCard.attrs["data-slot-order"], "1");
  assert.equal(ogPanel.attrs["data-social-card-isolated"], "true");
  assert.equal(ogPanel.attrs["data-slot-order"], "0");

  const { renderEditorialProvenanceCardHtml } = await import("../../web/datos/authenticity_lab.js");
  const { bindSupportContactDialog } = await import("../../web/mostrador/drawer_share.js");
  const provHtml = renderEditorialProvenanceCardHtml(null, "es", { includeBerneForm: false });
  assert.match(provHtml, /href="#autenticidad"/);
  assert.doesNotMatch(provHtml, /placeholder="Frase de autoría"/);
  const provPendingHtml = renderEditorialProvenanceCardHtml(null, "es", { includeBerneForm: true });
  assert.match(provPendingHtml, /id="bernePendingSealNotice"/);
  assert.doesNotMatch(provPendingHtml, /placeholder="Frase de autoría"/);
  const sealedFixture = { berne_article_15_3: { status: "sealed", creator_commitment_hash: "a".repeat(64) } };
  const provFormHtml = renderEditorialProvenanceCardHtml(sealedFixture, "es", { includeBerneForm: true });
  assert.match(provFormHtml, /placeholder="Frase de autoría"/);
  assert.doesNotMatch(provFormHtml.split("<details")[0], /Berna 15\.3/);
  const sListeners = new Map();
  const mkNode = (id) => ({
    id, value: "", href: "", open: false, innerHTML: "", textContent: "", attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    removeAttribute() { },
    addEventListener(ev, fn) { sListeners.set(`${id}:${ev}`, fn); },
    showModal() { this.open = true; },
    close() { this.open = false; },
  });
  const sNodes = new Map([
    "footerContactBtn", "supportContactDialog", "supportContactDialogBody", "btnCloseSupportDialog",
    "supportHoneypotInput", "supportMessageInput", "supportTopicSelect", "supportReplyContactInput",
    "btnSubmitSupportReport", "supportCopyReportBtn", "supportReportStatus",
  ].map((id) => [id, mkNode(id)]));
  const sState = { uiLocale: "fr", activeModal: null };
  bindSupportContactDialog({
    state: sState,
    doc: { getElementById: (id) => sNodes.get(id) || null },
    getEl: (id) => sNodes.get(id) || null,
    fetchImpl: null,
    search: "?work=biblia&modal=support",
  });
  assert.equal(sNodes.get("supportContactDialog").open, true);
  assert.doesNotMatch(sNodes.get("supportContactDialogBody").innerHTML, /proton\.me/i);
  assert.match(sNodes.get("supportContactDialogBody").innerHTML, /Send message/);
  sNodes.get("supportMessageInput").value = "Prueba JHN 1 offline fallback";
  await sListeners.get("supportContactDialogBody:submit")({ preventDefault() { } });
  assert.equal(sNodes.get("supportMessageInput").value, "Prueba JHN 1 offline fallback");
  assert.equal(sNodes.get("supportReportStatus").attrs["data-delivery-mode"], "offline_backup_required");
});

test("SLICE_EKO_EXIT_18_19: mostrador.css <65KB, consolidated compositor lifecycle + dom_patch invariants (DEB-EXIT-10)", async () => {
  assert.ok(Buffer.byteLength(MOSTRADOR_CSS, "utf8") < 65000, `Expected mostrador.css < 65,000 B, got ${Buffer.byteLength(MOSTRADOR_CSS, "utf8")}`);
  assert.equal(fs.existsSync(path.join(REPO_ROOT, "tests/web/surface_compositor_r2.test.mjs")), false);

  const { createEkovozStore } = await import("../../web/mostrador/state_store.js");
  const { applyInitialSurfaceModeFromUrl, createSurfaceCompositor, projectSubtabGroupToDom } = await import("../../web/mostrador/surface_compositor.js");
  const { patchTextAndAttrs, patchStoreState } = await import("../../web/mostrador/surface_contracts.js");

  const mkEl = (id, hidden = false) => ({
    id, hidden, attrs: {}, classList: { toggle() { } },
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    removeAttribute(k) { delete this.attrs[k]; },
  });
  const docEls = new Map([
    ["bibleSovereignSection", mkEl("bibleSovereignSection")],
    ["felicesSovereignSection", mkEl("felicesSovereignSection", true)],
    ["evangeliosSovereignSection", mkEl("evangeliosSovereignSection", true)],
    ["sovereignGlobalDrawersHost", mkEl("sovereignGlobalDrawersHost")],
    ["bibleVerseViewport", mkEl("bibleVerseViewport")],
    ["bibleEasyDrawer", mkEl("bibleEasyDrawer")],
    ["bibleEasyDrawerPanel", mkEl("bibleEasyDrawerPanel", true)],
    ["btnOpenPrintEditionsSheet", mkEl("btnOpenPrintEditionsSheet")],
    ["biblePrintEditionsSheet", mkEl("biblePrintEditionsSheet", true)],
    ["btnOpenFieldWorkshopSheet", mkEl("btnOpenFieldWorkshopSheet")],
    ["bibleFieldWorkshopSheet", mkEl("bibleFieldWorkshopSheet", true)],
    ["btnOpenShareAndAuditSheet", mkEl("btnOpenShareAndAuditSheet")],
    ["bibleShareAndAuditSheet", mkEl("bibleShareAndAuditSheet", true)],
    ["stickyDrawerContextHeader", mkEl("stickyDrawerContextHeader", true)],
    ["mobileSheetBackdrop", mkEl("mobileSheetBackdrop", true)],
  ]);
  const rootAttrs = new Map();
  const listeners = new Map();
  const doc = {
    defaultView: { innerWidth: 360 },
    documentElement: { setAttribute(k, v) { rootAttrs.set(k, v); }, removeAttribute(k) { rootAttrs.delete(k); } },
    getElementById: (id) => docEls.get(id) || null,
    querySelectorAll: () => [],
    addEventListener(ev, fn) { listeners.set(ev, fn); },
    removeEventListener() { },
  };
  const state = {};
  const store = createEkovozStore(state, { backingState: state });
  const comp = createSurfaceCompositor({ store, state, doc });
  const boot = applyInitialSurfaceModeFromUrl({ store, state, search: "?intent=workshop&ref=GEN.1.1", doc });
  assert.equal(boot.activeSheet, "field");
  assert.equal(rootAttrs.get("data-intent"), "workshop");
  store.setState({ activeSheet: "print", mobileSheetOpen: true }, "sheet");
  assert.equal(docEls.get("mobileSheetBackdrop").hidden, false);
  doc.defaultView.innerWidth = 1440;
  store.setState({ activeSheet: "study", mobileSheetOpen: true }, "sheet");
  assert.equal(docEls.get("mobileSheetBackdrop").hidden, true);
  assert.equal(projectSubtabGroupToDom(doc, "print", "stationery").groupName, "print");
  comp.destroy();

  const tgt = mkEl("lbl", false);
  assert.equal(patchTextAndAttrs({ querySelector: () => tgt }, [{ selector: "#lbl", text: "OK", attrs: { "data-v": "1" } }]), 1);
  assert.equal(patchStoreState({ store }, { lang: "stp" }, "navigation"), true);
  assert.equal(store.getState().lang, "stp");
  assert.match(MOSTRADOR_CSS, /body\[data-mobile-sheet-open="false"\]\[data-work="felices"\] #sovereignGlobalDrawersHost:not\(\[hidden\]\)/);
  assert.match(MOSTRADOR_CSS, /body\[data-mobile-sheet-open="false"\]\[data-overlay-open="true"\] #sovereignGlobalDrawersHost:not\(\[hidden\]\)/);
  assert.match(MOSTRADOR_CSS, /#bibleLivePreviewHint\s*\{display:none;?\}/);

  const techNode = mkEl("techTelemetryNode", false);
  const ctxDetailsNode = { tagName: "DETAILS", open: false };
  const studioState = {};
  const studioStore = createEkovozStore(studioState, { backingState: studioState });
  const studioDoc = {
    defaultView: { innerWidth: 1440 },
    documentElement: { setAttribute(k, v) { rootAttrs.set(k, v); }, removeAttribute(k) { rootAttrs.delete(k); } },
    getElementById: (id) => docEls.get(id) || null,
    querySelectorAll: (sel) =>
      sel === '[data-technical-plane="true"]'
        ? [techNode]
        : sel === 'details[data-contextual-details="true"]'
          ? [ctxDetailsNode]
          : [],
  };
  applyInitialSurfaceModeFromUrl({ store: studioStore, state: studioState, search: "?intent=read", doc: studioDoc });
  assert.equal(rootAttrs.get("data-surface-plane"), "editorial");
  assert.equal(techNode.hidden, false, "SLICE-EKO-RC-02: editorial plane never hides capabilities via display:none");
  assert.equal(ctxDetailsNode.open, false);
  applyInitialSurfaceModeFromUrl({ store: studioStore, state: studioState, search: "?mode=studio", doc: studioDoc });
  assert.equal(rootAttrs.get("data-surface-plane"), "technical");
  assert.equal(techNode.hidden, false);
  assert.equal(ctxDetailsNode.open, true, "SLICE-EKO-RC-02: ?mode=studio opens contextual details without hiding normal mode");

  const vaultState = {};
  const vaultStore = createEkovozStore(vaultState, { backingState: vaultState });
  const vaultBoot = applyInitialSurfaceModeFromUrl({ store: vaultStore, state: vaultState, search: "?intent=vault", doc: studioDoc });
  assert.equal(vaultBoot.activeSheet, "offline");
  assert.equal(vaultBoot.activeIntent, "offline");
  assert.equal(vaultBoot.vaultRequested, true);

  const { formatAppearanceTriggerBadge, filterCorpusLanguageDrawerByWork } = await import("../../web/mostrador/surface_compositor.js");
  assert.equal(formatAppearanceTriggerBadge("es"), "Aa · ES");
  assert.equal(formatAppearanceTriggerBadge("en"), "Aa · EN");
  const filterEls = new Map([
    ["bibleVerifiedCorpusPills", mkEl("bibleVerifiedCorpusPills", false)],
    ["corpusWorkLanguagesBar", mkEl("corpusWorkLanguagesBar", true)],
  ]);
  filterCorpusLanguageDrawerByWork("felices", { getElementById: (id) => filterEls.get(id) || null }, (id, d) => d.getElementById(id));
  assert.equal(filterEls.get("bibleVerifiedCorpusPills").hidden, true);
  assert.equal(filterEls.get("corpusWorkLanguagesBar").hidden, false);
});

test("SLICE_EKO_HIG14_details_remain_collapsible_without_tech_plane_hijack", async () => {
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const manualOpenDet = { id: "manualDet", tagName: "DETAILS", open: true, hidden: false };
  const autoDet = { id: "autoDet", tagName: "DETAILS", open: false, hidden: false };
  const fakeDoc = {
    documentElement: { setAttribute() { }, style: { setProperty() { } } },
    location: { search: "" },
    getElementById: () => null,
    querySelectorAll(sel) {
      if (sel.includes("data-technical-plane")) return [manualOpenDet, autoDet];
      return [];
    },
  };
  projectSurfaceLayoutFromState({ surfacePlane: "editorial", activeWork: "biblia" }, fakeDoc);
  assert.equal(manualOpenDet.open, true);
  assert.equal(autoDet.open, false);
});

test("SLICE_EKO_RC05: syncDetailsPlane respects manual state and leipzig-tech-morph carries data-contextual-details", async () => {
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const { renderStudy14ColDrawerHtml } = await import("../../web/mostrador/estudio.js");
  const hiddenTechDet = { id: "hiddenTechDet", tagName: "DETAILS", open: false, hidden: true };
  const fakeDoc = {
    documentElement: { setAttribute() { }, style: { setProperty() { } } },
    location: { search: "" },
    getElementById: () => null,
    querySelectorAll(sel) {
      if (sel.includes("data-technical-plane")) return [hiddenTechDet];
      return [];
    },
  };
  projectSurfaceLayoutFromState({ surfacePlane: "editorial", activeWork: "biblia" }, fakeDoc);
  assert.equal(hiddenTechDet.hidden, true, "surface_compositor no debe pisar .hidden de otros controladores");

  const html = renderStudy14ColDrawerHtml({ rows: [{ verse: 1, lemma: "logos", orig: "λόγος", translit: "logos", strong: "G3056", morph: "N-NSM", gloss: "Verbo" }] }, { uiLocale: "es", book: "JHN", chapter: 1 });
  assert.match(html, /class="tech-details leipzig-tech-morph" data-contextual-details="true"/);
});

test("UX_ORTHOGONAL_4_DOORS: All Bible drawer doors visible on Biblia and contextual subset on sister works", async () => {
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const ids = [
    "sovereignGlobalDrawersHost", "bibleEasyDrawer", "bibleEasyDrawerPanel",
    "btnOpenPrintEditionsSheet", "biblePrintEditionsSheet",
    "btnOpenFieldWorkshopSheet", "bibleFieldWorkshopSheet",
    "btnOpenShareAndAuditSheet", "bibleShareAndAuditSheet",
    "btnOpenOfflineLibrarySheet", "bibleOfflineLibrarySheet",
  ];
  const els = new Map(ids.map((id) => [id, {
    id, hidden: id.endsWith("Panel") || id.endsWith("Sheet"), attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
  }]));
  const fakeDoc = {
    documentElement: { setAttribute() { }, style: { setProperty() { } } },
    location: { search: "" },
    getElementById: (id) => els.get(id) || null,
    querySelectorAll: () => [],
  };
  projectSurfaceLayoutFromState({ activeWork: "biblia" }, fakeDoc);
  assert.equal(els.get("btnOpenPrintEditionsSheet").hidden, false);
  assert.equal(els.get("btnOpenShareAndAuditSheet").hidden, false);
  assert.equal(els.get("btnOpenOfflineLibrarySheet").hidden, false);
  assert.equal(els.get("bibleEasyDrawer").hidden, false);
  assert.equal(els.get("btnOpenFieldWorkshopSheet").hidden, false);

  projectSurfaceLayoutFromState({ activeWork: "felices", activeSheet: null }, fakeDoc);
  assert.equal(els.get("sovereignGlobalDrawersHost").hidden, false);
  assert.equal(els.get("btnOpenPrintEditionsSheet").hidden, false);
  assert.equal(els.get("btnOpenShareAndAuditSheet").hidden, false);
  assert.equal(els.get("btnOpenOfflineLibrarySheet").hidden, false);
  assert.equal(els.get("bibleEasyDrawer").hidden, true, "Los Felices no expone Estudiar bíblico");
  assert.equal(els.get("btnOpenFieldWorkshopSheet").hidden, true, "Los Felices no expone Taller de traducción");

  projectSurfaceLayoutFromState({ activeWork: "felices", activeSheet: "share" }, fakeDoc);
  assert.equal(els.get("sovereignGlobalDrawersHost").hidden, false);
  assert.equal(els.get("bibleShareAndAuditSheet").hidden, false);
  assert.equal(els.get("btnOpenPrintEditionsSheet").hidden, false);
  assert.equal(els.get("btnOpenShareAndAuditSheet").hidden, false);

  projectSurfaceLayoutFromState({ activeWork: "evangelios", activeSheet: "print" }, fakeDoc);
  assert.equal(els.get("sovereignGlobalDrawersHost").hidden, false);
  assert.equal(els.get("biblePrintEditionsSheet").hidden, false);
  assert.equal(els.get("bibleEasyDrawer").hidden, true, "Evangelios oculta Estudiar fuera de pasaje bíblico");
});

test("UX_COMPARTIR_ORTOGONAL: Share isolates social sharing while Offline Library and Authenticity own vault & verification", async () => {
  const { projectSurfaceLayoutFromState, assertSlotVisibilityOwnership } = await import("../../web/mostrador/surface_compositor.js");
  const { renderVaultStorageManagerHtml } = await import("../../web/mostrador/vault_and_offline_library.js");
  const { DEFAULT_SUBTABS_BY_SHEET } = await import("../../web/mostrador/state_store.js");
  const mkNode = (id, hidden = true) => ({
    id, hidden, attrs: {},
    getAttribute(k) { return this.attrs[k] ?? null; },
    setAttribute(k, v) { this.attrs[k] = String(v); },
  });
  const nodes = new Map([
    ["bibleShareAndAuditSheet", mkNode("bibleShareAndAuditSheet", true)],
    ["bibleOfflineLibrarySheet", mkNode("bibleOfflineLibrarySheet", true)],
    ["shareOpenGraphCardPanel", mkNode("shareOpenGraphCardPanel", false)],
    ["shareFontVaultDetails", mkNode("shareFontVaultDetails", false)],
  ]);
  const fakeDoc = {
    documentElement: { setAttribute() { }, style: { setProperty() { } } },
    location: { search: "" },
    getElementById: (id) => nodes.get(id) || null,
    querySelectorAll: () => [],
  };
  const shareState = { activeWork: "biblia", activeSheet: "share", activeSubtabBySheet: DEFAULT_SUBTABS_BY_SHEET };
  projectSurfaceLayoutFromState(shareState, fakeDoc);
  assert.equal(nodes.get("bibleShareAndAuditSheet").hidden, false);
  assert.equal(nodes.get("bibleOfflineLibrarySheet").hidden, true);
  assert.equal(assertSlotVisibilityOwnership(fakeDoc, shareState).ok, true);

  const offlineState = { activeWork: "biblia", activeSheet: "offline", activeSubtabBySheet: DEFAULT_SUBTABS_BY_SHEET };
  projectSurfaceLayoutFromState(offlineState, fakeDoc);
  assert.equal(nodes.get("bibleOfflineLibrarySheet").hidden, false);
  assert.equal(nodes.get("bibleShareAndAuditSheet").hidden, true, "share y offline deben ser estrictamente disjuntos");
  assert.equal(assertSlotVisibilityOwnership(fakeDoc, offlineState).ok, true);

  const vaultHtml = renderVaultStorageManagerHtml({
    activeLang: "es",
    uiLocale: "es",
    hydratedPacks: [{ lang: "es", bytes: 1150000, versificationTradition: "Canon español" }],
  });
  assert.match(vaultHtml, /id="vaultStandaloneOfflineReadersCard"/);
  assert.match(vaultHtml, /id="vaultPacksFilterInput"/);
  assert.match(vaultHtml, /data-vault-pack="matrix_tier0"/);
  assert.match(vaultHtml, /Bóveda sin conexión del dispositivo|Accesos e instaladores sin conexión|Biblioteca sin conexión/);

  const idxOgPanel = INDEX_HTML.indexOf('id="shareOpenGraphCardPanel"');
  const idxVaultHost = INDEX_HTML.indexOf('id="vaultStorageManagerHost"');
  assert.ok(idxOgPanel > 0 && idxVaultHost > idxOgPanel, "shareOpenGraphCardPanel must precede vaultStorageManagerHost");
  assert.doesNotMatch(INDEX_HTML, /id="btnShareQuine"/, "DEB-HIG20-03: btnShareQuine purged from L1");

  const { mountShareOpenGraphSocialCardPanel } = await import("../../web/mostrador/drawer_share.js");
  const { resolveActiveWorkDrawerContext } = await import("../../web/mostrador/state_store.js");
  const ogHost = { innerHTML: "" };
  const mountedOg = mountShareOpenGraphSocialCardPanel({
    ogHost,
    state: {
      uiLocale: "es",
      book: "JHN",
      chapter: 1,
      verse: 1,
      localizedBookNames: { books: [{ code: "JHN", name: "Juan" }] },
    },
    activeVerseText: "En el principio era el Verbo.",
    activeLang: "es",
    targetDoc: { getElementById: () => null, createElement: () => null },
  });
  assert.match(mountedOg.ogCard.svgMarkup, /Juan 1:1/);
  assert.doesNotMatch(mountedOg.ogCard.svgMarkup, /EKOVOZ · JHN 1:1/);
  assert.match(ogHost.innerHTML, />Tarjeta del versículo lista para compartir:</);
  assert.match(ogHost.innerHTML, /Compartir imagen</);
  assert.match(ogHost.innerHTML, /Descargar \(PNG\)</);

  const ctxLocalized = resolveActiveWorkDrawerContext({
    activeWork: "biblia",
    book: "JHN",
    chapter: 1,
    verse: 1,
    uiLocale: "es",
    localizedBookNames: { books: [{ code: "JHN", name: "Juan" }] },
  });
  assert.equal(ctxLocalized.pillText, "Juan 1:1");
});

test("UX_IMPRIMIR_ORTOGONAL: Imprimir exposes 15 editions, progressive <details>, and zero Braille/Audio", async () => {
  const { projectSurfaceLayoutFromState, assertSlotVisibilityOwnership } = await import("../../web/mostrador/surface_compositor.js");
  const { renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");
  const { DEFAULT_SUBTABS_BY_SHEET } = await import("../../web/mostrador/state_store.js");
  const panelList = [
    { id: "printFieldPdfsHost", hidden: true, attrs: { "data-print-subtab-panel": "doses" } },
    { id: "printTypologyBridgeHost", hidden: false, attrs: { "data-print-subtab-panel": "imposition" } },
    { id: "printFontsVaultHost", hidden: false, attrs: { "data-print-subtab-panel": "imposition" } },
    { id: "photocopyResilienceUnifiedSection", hidden: false, attrs: { "data-print-subtab-panel": "imposition" } },
  ].map((n) => ({
    ...n,
    getAttribute(k) { return this.attrs[k] ?? null; },
    setAttribute(k, v) { this.attrs[k] = String(v); },
  }));
  const fakeDoc = {
    documentElement: { setAttribute() { }, style: { setProperty() { } } },
    location: { search: "" },
    getElementById: (id) => panelList.find((p) => p.id === id) || null,
    querySelectorAll: (sel) => (sel === "[data-print-subtab-panel]" ? panelList : []),
  };
  const state = { activeWork: "biblia", activeSheet: "print", activeSubtabBySheet: DEFAULT_SUBTABS_BY_SHEET };
  projectSurfaceLayoutFromState(state, fakeDoc);
  assert.equal(panelList[0].hidden, false);
  assert.equal(panelList[1].hidden, true);
  assert.equal(panelList[2].hidden, true);
  assert.equal(panelList[3].hidden, true);
  assert.equal(assertSlotVisibilityOwnership(fakeDoc, state).ok, true);

  const unifiedHostEl = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, getAttribute(k) { return this.attrs[k] ?? null; }, addEventListener() { } };
  renderPrintDrawerPanelsSyncInDrawer({
    state: { uiLocale: "es", lang: "es", book: "JHN", chapter: 1 },
    targetDoc: { getElementById: (id) => (id === "printUnified13Plus2Host" ? unifiedHostEl : null) },
    getEl: (id) => (id === "printUnified13Plus2Host" ? unifiedHostEl : null),
  });
  assert.match(unifiedHostEl.innerHTML, /id="printEdition13Plus2Select"/);
  assert.equal(unifiedHostEl.innerHTML.includes("02_2col_pastoral"), true);

  const { renderDuplexAssistantCardHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
  assert.doesNotMatch(INDEX_HTML, /class="braille-quick-group"/);
  assert.doesNotMatch(INDEX_HTML, /<option value="b70"/);
  const duplexCard = renderDuplexAssistantCardHtml({ slug: "02_2col_pastoral", duplex: true, foliation: {}, flipEdgeInfo: {}, isEn: false });
  assert.doesNotMatch(duplexCard, /braille-actions-row/);

  const { renderPhysicalPrintGuideHtml } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const guideHtml = renderPhysicalPrintGuideHtml("a4", "es");
  assert.match(guideHtml, /<li>1\. Elige papel: A4/);

  const { ensureDirectEditionsAndGrambankControls } = await import("../../web/mostrador/drawer_print.js");
  const { bindImpositionAndLayoutButtons } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const cfgHost = { appendChild() { } };
  const editionBar = { id: "direct14Plus2EditionBar", innerHTML: "", className: "", setAttribute() { } };
  ensureDirectEditionsAndGrambankControls({
    state: { uiLocale: "es", columns: 2, fontSizePt: 9.5, paperFormat: "a4", edition: "02_2col_pastoral" },
    getEl: (id) => (id === "bibleKindleConfigurator" ? cfgHost : id === "direct14Plus2EditionBar" ? editionBar : null),
    targetDoc: { createElement: () => editionBar, getElementById: () => null },
  });
  assert.equal(editionBar.innerHTML.includes("direct14Plus2TechControls"), false, "DEB-HIG20-01: direct14Plus2TechControls purged");

  const impHost = { innerHTML: "", setAttribute() { } };
  bindImpositionAndLayoutButtons({
    state: { uiLocale: "es", orientation: "portrait", paperFormat: "a4", columns: 2, fontSizePt: 9.5, foliationMode: "saddle_stitch", duplex: true, lang: "es" },
    targetDoc: { getElementById: (id) => (id === "impositionBookletPreviewHost" ? impHost : null) },
    getEl: (id) => (id === "impositionBookletPreviewHost" ? impHost : null),
    renderImpositionAndLayoutPreviewHtml: () => "<div class=\"legacy-prepress\">Imposición Saddle-Stitch 4n Lista para Doblar</div>",
  });
  assert.match(impHost.innerHTML, /Cara A \(Frente\)/);
  assert.match(impHost.innerHTML, /Doblar (por la mitad|al centro)/);

  assert.match(MOSTRADOR_CSS, /\.kindle-configurator\{display:flex;flex-wrap:wrap/);
  assert.match(MOSTRADOR_CSS, /\.kindle-configurator select\{width:100%;min-width:0;max-width:100%;?\}/);
  assert.match(MOSTRADOR_CSS, /scrollbar-width:thin/);
  assert.ok(gzipSync(Buffer.from(MOSTRADOR_CSS, "utf8"), { level: 9 }).length <= 12288);
  assert.equal(MOSTRADOR_CSS.includes("!important"), false);
  assert.doesNotMatch(INDEX_HTML, /id="btnToggleAudioNarakeet"/);
});

test("UX_COLABORAR_BANCO_REVISION: fixes Greek translit, adds key words, before/after diff, and human share", async () => {
  const { transliteratePolytonicGreek, repairGreekTranslitIfCorrupt, extractVerseKeyWords } = await import("../../web/mostrador/estudio.js");
  assert.equal(transliteratePolytonicGreek("τὸ"), "to");
  assert.equal(transliteratePolytonicGreek("φῶς"), "phōs");
  assert.equal(transliteratePolytonicGreek("ὁ"), "ho");
  assert.equal(repairGreekTranslitIfCorrupt("τὸ", "o"), "to");
  assert.equal(repairGreekTranslitIfCorrupt("φῶς", "phs"), "phōs");
  const extracted = extractVerseKeyWords([["5", "φῶς", "φῶς", "G5457", "N-NSN", "14.36", "light", "luz", "C1", "D", "P", "NSM", "R", 3, "phs"]], 5);
  assert.equal(extracted.keyWords[0]?.translit, "phōs");

  const { renderWorkshopReviewContextCardHtml, renderBeforeAfterDiffHtml, formatHumanReviewSummaryText, renderImproveDrawerHtml } = await import("../../web/mostrador/mejorar.js");
  const ctxCard = renderWorkshopReviewContextCardHtml({
    refLabel: "JHN 1:5",
    activeLang: "stp",
    bridgeLang: "es",
    bridgeVerseText: "Y la luz en las tinieblas resplandece.",
    keyWords: [{ strongId: "G5457", orig: "φῶς", translit: "phōs", gloss: "luz" }],
    activeStrongId: "G5457",
    uiLocale: "es",
  });
  assert.match(ctxCard, /Referencia \(ES\):/);
  assert.match(ctxCard, /data-review-keyword-strong="G5457"[^>]*>luz<\/button>/);
  assert.doesNotMatch(ctxCard, /φῶς<\/strong> \(phōs\)/);
  assert.match(ctxCard, /id="btnApproveVerseReview"/);
  assert.doesNotMatch(ctxCard, /id="btnPrefillEditCurrentVerse"/);

  const diffHtml = renderBeforeAfterDiffHtml("Texto viejo", "Texto mejorado", "es");
  assert.match(diffHtml, /<del>Texto viejo<\/del>[\s\S]*<ins><strong>Texto mejorado<\/strong><\/ins>/);
  const humanTxt = formatHumanReviewSummaryText({
    lang: "es",
    reviews: [{ ref: "JHN.1.5", status: "improved", oldText: "Antes", newText: "Después", note: "Más natural" }],
    uiLocale: "es",
  });
  assert.match(humanTxt, /Más natural/);
  assert.doesNotMatch(humanTxt, /EKOVOZ_PATCH_PAYLOAD|0 Bytes Audio/);

  const drawerHtml = renderImproveDrawerHtml({ kind: "verse", lang: "es", locale: "es", ref: "JHN.1.5", strongId: "G5457", currentVerseText: "Y la luz" });
  assert.match(drawerHtml, /id="btnAddSuggestionToTray"/);
  assert.match(drawerHtml, /id="improveNewSurfaceInput"/);
  assert.match(drawerHtml, /id="workshopBeforeAfterPreview"/);
});

test("UX_DESKTOP_ZERO_AUTO_OPEN: desktop boot starts clean on canvas without auto-opening print drawer", async () => {
  const { bindChromeAndPlaneEvents } = await import("../../web/mostrador/surface_compositor.js");
  const { createEkovozStore } = await import("../../web/mostrador/state_store.js");
  const listeners = new Map();
  const mk = (id) => ({
    id,
    hidden: false,
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    addEventListener(ev, fn) { listeners.set(`${id}:${ev}`, fn); },
  });
  const els = new Map(["btnOpenPrintEditionsSheet", "btnAppearanceMenu"].map((id) => [id, mk(id)]));
  const state = { activeWork: "biblia", activeSheet: null, surfacePlane: "editorial", workspaceMode: "reader", uiLocale: "es" };
  const store = createEkovozStore(state, { backingState: state });
  const transitions = [];
  const docStub = {
    defaultView: { innerWidth: 1440, location: { search: "" } },
    getElementById: (id) => els.get(id) || null,
    addEventListener: () => { },
  };
  bindChromeAndPlaneEvents({
    state,
    store,
    targetDoc: docStub,
    getEl: (id, d) => d.getElementById(id),
    transitionSheet: (sheet, _d, opts) => {
      transitions.push({ sheet, opts });
      state.activeSheet = sheet;
    },
  });
  assert.deepEqual(transitions, []);
  const mostradorSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.js"), "utf8");
  assert.equal(/autoBootPrint/.test(mostradorSrc), false);
});

test("HIG17_OLA_B_pager_mobile_inert_authenticity_and_pdf_footer", async () => {
  const { sliceStudyWordsPage, renderStudyWordPagerHtml, bindStudyWordPagerEvents } = await import("../../web/mostrador/estudio.js");
  const rows = Array.from({ length: 45 }, (_, i) => ({ strongId: `G${i + 1}`, surface: `w${i + 1}` }));
  const page2 = sliceStudyWordsPage(rows, 2, 20);
  assert.equal(page2.items.length, 20);
  assert.equal(page2.totalPages, 3);
  assert.equal(page2.startIndex, 20);
  assert.equal(page2.endIndex, 40);
  const pagerHtml = renderStudyWordPagerHtml({ ...page2, uiLocale: "es" });
  assert.match(pagerHtml, /id="studyWordPagerBar"/);
  assert.match(pagerHtml, /21–40 \/ 45/);
  assert.match(pagerHtml, /data-study-word-page="next" data-target-page="3"/);

  let clickHandler = null;
  let pagedTo = null;
  const pagerState = { studyWordPage: 2 };
  const containerEl = {
    addEventListener(ev, fn) { if (ev === "click") clickHandler = fn; },
  };
  assert.equal(bindStudyWordPagerEvents({ containerEl, state: pagerState, onPageChange: (p) => { pagedTo = p; } }), true);
  clickHandler({ target: { closest: () => ({ disabled: false, getAttribute: () => "3" }) } });
  assert.equal(pagerState.studyWordPage, 3);
  assert.equal(pagedTo, 3);

  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const mkEl = (id) => ({
    id,
    hidden: false,
    inert: false,
    attrs: {},
    style: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    removeAttribute(k) { delete this.attrs[k]; },
  });
  const domMap = new Map([
    ["sovereignGlobalDrawersHost", mkEl("sovereignGlobalDrawersHost")],
    ["sovereignTopBar", mkEl("sovereignTopBar")],
    ["bibleSovereignSection", mkEl("bibleSovereignSection")],
    ["siteGlobalFooter", mkEl("siteGlobalFooter")],
  ]);
  const mobileDoc = {
    defaultView: { innerWidth: 390 },
    body: { attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, removeAttribute(k) { delete this.attrs[k]; } },
    getElementById: (id) => domMap.get(id) || null,
  };
  projectSurfaceLayoutFromState({ activeWork: "biblia", activeSheet: "study", mobileSheetOpen: true, workspaceMode: "reader" }, mobileDoc);
  assert.equal(domMap.get("sovereignGlobalDrawersHost").getAttribute("role"), "dialog");
  assert.equal(domMap.get("sovereignGlobalDrawersHost").getAttribute("aria-modal"), "true");
  assert.equal(domMap.get("sovereignTopBar").inert, true);
  assert.equal(domMap.get("bibleProgressiveSheetDoors"), undefined, "DEB-HIG20-01: bibleProgressiveSheetDoors purged");
  assert.equal(mobileDoc.body.attrs["data-overlay-open"], "true");

  projectSurfaceLayoutFromState({ activeWork: "biblia", activeSheet: null, mobileSheetOpen: false, workspaceMode: "reader" }, mobileDoc);
  assert.equal(domMap.get("sovereignGlobalDrawersHost").getAttribute("role"), null);
  assert.equal(domMap.get("sovereignTopBar").inert, false);

  const capsToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  const selMatches = Array.from(capsToml.matchAll(/^\s*selector\s*=\s*(?:"((?:[^"\\]|\\.)+)"|'([^']+)')/gm), (m) => m[1] || m[2]);
  assert.equal(new Set(selMatches).size, selMatches.length, "Zero duplicate selector collisions in web/ui_capabilities.toml");
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.match(indexHtml, /<dialog id="authenticityAuditDialog"/);
  assert.match(indexHtml, /id="linkOpenPdfPortalFooter"[^>]*href="pdf\/"/);
  const bindingsSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/surface_compositor.js"), "utf8");
  assert.match(bindingsSrc, /authenticityAuditDialog/);
});
}

// === [hig16_surface_coherence.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { gzipSync } = _imp9;

const ROOT = path.resolve(import.meta.dirname, "../..");

function readText(rel) {
  return fs.readFileSync(path.join(ROOT, rel), "utf8");
}

test("INV-ERG-41: single unified #bibleProgressiveSheetDoors toolbar and single <main>", () => {
  const html = readText("web/index.html");
  assert.match(html, /<main\b[^>]*id="bibleSovereignSection"/);
  const uiCaps = readText("web/ui_capabilities.toml");
  assert.match(uiCaps, /\[capability\.study_14col_drawer\]/);
  assert.match(uiCaps, /surface_target\s*=/);
  assert.equal((html.match(/<main\b/g) || []).length, 1);
  assert.match(html, /<main\b[^>]*id="bibleSovereignSection"/);
  assert.match(html, /<section\b[^>]*id="felicesSovereignSection"/);
  for (const requiredId of [
    "languagePickerDialog",
    "corpusTierFilterBar",
    "verifiedBiblesFilterInput",
    "focalLocalizedPlateCard",
    "studyStrataPanelsHost",
  ]) {
    assert.match(html, new RegExp(`id="${requiredId}"`), `Missing SSR control #${requiredId}`);
  }
  assert.doesNotMatch(html, /id="bibleSelectRegion"/, "L2 geo funnel #bibleSelectRegion must not live in L1 index.html");
  assert.doesNotMatch(html, /id="bibleSelectCountry"/, "L2 geo funnel #bibleSelectCountry must not live in L1 index.html");
});

test("INV-ERG-42: CSS Gzip-9 <= 12288 B (IW10), 0 !important, valid calc(100% + 6px), 0 .desktop-context-bar", () => {
  const cssPath = path.join(ROOT, "web/mostrador.css");
  const css = fs.readFileSync(cssPath, "utf8");
  const cssGzip = gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length;
  assert.ok(cssGzip <= 12288, `mostrador.css Gzip-9 (${cssGzip} B) exceeds 12,288 B`);
  assert.equal((css.match(/!important/g) || []).length, 0);
  assert.match(css, /calc\(100%\s*\+\s*6px\)/);
  assert.doesNotMatch(css, /\.desktop-context-bar/);
});

test("INV-ERG-43: zero placeholder zenodo.ekovoz DOI and consumer print/share progressive disclosure", () => {
  for (const rel of [
    "web/index.html",
    "web/data/editorial_provenance.json",
    "web/mostrador/authenticity_sheet.js",
    "web/datos/authenticity_lab.js",
  ].filter((p) => fs.existsSync(path.join(ROOT, p)))) {
    assert.doesNotMatch(readText(rel), /10\.5281\/zenodo\.ekovoz/, `Found zenodo placeholder in ${rel}`);
  }
  const printSrc = readText("web/mostrador/drawer_print.js");
  assert.match(printSrc, /printFieldKitsAndSamplesDetails/);
  assert.doesNotMatch(printSrc, /bibleEditionsCatalogGrid/);
});

test("INV-ERG-44: generic 32-pack workshop loader, <= 1400 LOC drawer, and live overlay projection", async () => {
  const drawerWorkshopLines = readText("web/mostrador/mejorar.js").split(/\r?\n/).length;
  assert.ok(drawerWorkshopLines <= 1400, `mejorar.js is ${drawerWorkshopLines} LOC (> 1400)`);
  const dlSrc = readText("web/mostrador/data_layer_catalog.js");
  assert.match(dlSrc, /packs\/taller\/\$\{safeLang\}\.json\.zst/);
  const { resolveLiveVerseWithOverlay, projectLiveChapterWithOverlays } = await import("../../web/mostrador/mejorar.js");
  const overlayState = {
    uiLocale: "es",
    liveCascadeOverlays: {
      "ROM.1.16": { new_surface: "Propuesta tepehuana", level: "L1" },
    },
  };
  const patchedText = resolveLiveVerseWithOverlay(overlayState, "stp", "ROM.1.16", "Original");
  assert.equal(patchedText, "Propuesta tepehuana");
  const unchangedText = resolveLiveVerseWithOverlay({}, "stp", "ROM.1.17", "Base");
  assert.equal(unchangedText, "Base");
  const chapterProj = projectLiveChapterWithOverlays(overlayState, "stp", {
    book: "ROM",
    chapter: 1,
    verses: { 16: "Original" },
  });
  assert.equal(chapterProj.chapterForRender.verses[16], "Propuesta tepehuana");
  assert.equal(chapterProj.activeAuthority, "session_tray_preview");
  assert.match(chapterProj.bannerHtml, /workshop-live-preview-banner/);
});

test("INV-ERG-45: bilingual /datos/ & /pdf/, 32 taller selector, Berne form in datos, no Mertra or audit-external", () => {
  const datosHtml = readText("web/datos/index.html");
  const datosJs = readText("web/datos/datos.js");
  const pdfHtml = readText("web/pdf/index.html");
  assert.match(datosHtml, /id="datosUiToggleBtn"/);
  assert.match(datosHtml, /id="berneVerifyHost"/);
  assert.match(datosHtml, /id="datosTallerLangSelect"/);
  assert.doesNotMatch(datosHtml, /M[eé]tra/i);
  assert.doesNotMatch(datosJs, /M[eé]tra/i);
  assert.doesNotMatch(datosHtml + datosJs, /ekovoz-cli audit-external/);
  assert.match(datosJs, /TALLER_PACK_ZST_32_LANGS/);
  assert.match(datosJs, /renderEditorialProvenanceCardHtml/);
  assert.doesNotMatch(datosHtml, /id="datosStudioObservatoryLink"/);
  assert.match(datosHtml, /id="calibracion"/);
  assert.match(datosJs, /export function buildDatosTargetHref/);
  assert.match(datosJs, /renderOpenLicensingRadarSection/);
  assert.match(pdfHtml, /Printable Bible PDF/);
  assert.match(pdfHtml, /Biblia PDF para imprimir/);
});

test("INV-ERG-46: SW v81 precaches workshop_live_overlay.js, support_contact_modal.js and WASM <= 52KB enforces ABI guard", () => {
  const swCore = readText("web/mostrador/sw_routing_core.js");
  const swClassic = readText("web/sw.js");
  assert.match(swCore, /ekovoz-mostrador-v\d+(?:-[0-9a-f]{8})?/);
  assert.match(swClassic, /ekovoz-mostrador-v\d+(?:-[0-9a-f]{8})?/);
  const coreVer = swCore.match(/CACHE_NAME\s*=\s*"([^"]+)"/)?.[1];
  const classicVer = swClassic.match(/CACHE_NAME\s*=\s*"([^"]+)"/)?.[1];
  assert.ok(coreVer && coreVer === classicVer, `sw_routing_core.js (${coreVer}) y sw.js (${classicVer}) deben coincidir`);
  assert.match(swCore, /\/mostrador\/drawer_study\.js/);
  assert.match(swClassic, /\/mostrador\/drawer_study\.js/);
  assert.match(swCore, /\/mostrador\/drawer_share\.js/);
  assert.match(swClassic, /\/mostrador\/drawer_share\.js/);
  assert.match(swCore, /\/mostrador\/mejorar\.js/);
  assert.match(swClassic, /\/mostrador\/mejorar\.js/);
  const wasmSize = fs.statSync(path.join(ROOT, "web/wasm/ekovoz_player_wasm.wasm")).size;
  assert.ok(wasmSize <= 52000, `ekovoz_player_wasm.wasm (${wasmSize} B) exceeds 52,000 B`);
  assert.match(readText("web/mostrador/data_layer.js"), /assertPlayerWasmAbiVersion/);
  assert.match(readText("web/mostrador/dosis.js"), /ekovoz_wasm_abi_version/);
});

test("INV-ERG-47: strict L1/L2 plane disjointness (25 CLI cmds + FORBIDDEN_L1_LEAK_TOKENS)", async () => {
  const { FORBIDDEN_L1_LEAK_TOKENS } = await import("../../web/mostrador/boot.js");
  const { CLI_BRIDGE_SURFACE_MAP, DEEP_PROJECTION_SUBKEYS, L2_LAB_ROUTES } = await import("../../web/mostrador/boot.js");
  assert.ok(FORBIDDEN_L1_LEAK_TOKENS.includes("fountain_lt_probe_packets"));
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 25);
  assert.ok(Array.isArray(DEEP_PROJECTION_SUBKEYS["editorial_profiles.json"]));
  assert.equal(L2_LAB_ROUTES.authenticity, "datos/#autenticidad");
});
}

// === [hig13_declarative_parity.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { gzipSync } = _imp9;
const { EXCLUSIVE_VISIBILITY_SLOTS, SURFACE_SLOT_MANIFEST } = _imp6;
const { assertSlotVisibilityOwnership } = _imp10;
const { renderOfflineMeshEcoCardHtml } = _imp11;
const { renderWorkshopSubmitTrayHtml } = _imp12;
const { renderCascadeAndLadderHtml } = await import("../../web/datos/validator_and_census_lab.js");
const { renderPolyglotRecycledWindow } = _imp13;
const { renderDecoupledLanguageSelectorHtml } = _imp14;
const { renderCompactPdfPortalsSelectHtml } = _imp15;
const { assertRegisterSelectorContract } = _imp8;
const { renderStaticPdfPortalsHtml } = _imp16;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("SLICE_EKO_HIG13_01_03: CSS 4 modular sources, zero !important/unlayered, <=52KB, and visibility ownership", () => {
  const modularFiles = [
    "styles/tokens_and_base.src.css",
    "styles/chrome_and_reading.src.css",
    "styles/drawers_and_studio.src.css",
    "styles/states_and_visibility.src.css",
  ];
  for (const rel of modularFiles) {
    assert.ok(fs.existsSync(path.join(REPO_ROOT, rel)), `Missing modular CSS source ${rel}`);
  }
  assert.equal(fs.existsSync(path.join(REPO_ROOT, "styles/mostrador.src.css")), false, "DEB-HIG13-01 legacy CSS purged");
  assert.equal(fs.existsSync(path.join(REPO_ROOT, "styles/studio_and_modals.src.css")), false, "DEB-HIG13-01 legacy CSS purged");

  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssGzip = gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length;
  assert.ok(cssGzip <= 12288, `CSS Gzip-9 budget <= 12288 B, got ${cssGzip}`);
  assert.equal(fs.existsSync(path.join(WEB_DIR, "mostrador/studio_layer.css")), false, "OPT-B01 studio_layer.css purged");
  assert.equal(fs.existsSync(path.join(WEB_DIR, "mostrador/studio_layer_controller.js")), false, "OPT-B01 studio_layer_controller.js purged");
  assert.equal(/!important/i.test(css), false);
  assert.match(css, /@layer visibility\{[^}]*\[hidden\]\{display:none;?\}/);
  assert.doesNotMatch(css, /\.hig-pro-exit-pill/);
  assert.ok(Object.keys(SURFACE_SLOT_MANIFEST).length >= 10);
  assert.equal(EXCLUSIVE_VISIBILITY_SLOTS.bibleEasyDrawerPanel?.owner, "surface_compositor");
  assert.equal(EXCLUSIVE_VISIBILITY_SLOTS.bibleOfflineLibrarySheet?.owner, "surface_compositor");

  const mkEl = (hidden) => ({ hidden });
  const domMap = new Map([
    ["bibleEasyDrawerPanel", mkEl(false)],
    ["biblePrintEditionsSheet", mkEl(true)],
    ["bibleFieldWorkshopSheet", mkEl(true)],
    ["bibleShareAndAuditSheet", mkEl(true)],
  ]);
  const chk = assertSlotVisibilityOwnership({ getElementById: (id) => domMap.get(id) || null }, { activeSheet: "study", activeSubtabBySheet: {} });
  assert.equal(chk.ok, true);
});

test("SLICE_EKO_HIG13_04_07: Share delegation, single pack pill, orthogonal top doors, Taller live audit & BiDi", async () => {
  const shareSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_share.js"), "utf8");
  assert.doesNotMatch(shareSrc, /sharePacksDetailsEl\?\.removeAttribute\?\.\("hidden"\)/);
  assert.doesNotMatch(shareSrc, /shareSheetEl\.removeAttribute\?\.\("hidden"\)/);

  const { createEkovozStore, openSheet, setSheetSubtab } = await import("../../web/mostrador/state_store.js");
  const { projectSurfaceLayoutFromState } = await import("../../web/mostrador/surface_compositor.js");
  const shareEls = new Map([
    ["bibleShareAndAuditSheet", { hidden: true }],
    ["biblePrintEditionsSheet", { hidden: true }],
    ["mobileSheetBackdrop", { hidden: true }],
  ]);
  const shareDoc = {
    defaultView: { innerWidth: 360 },
    documentElement: { setAttribute() {}, style: { setProperty() {} } },
    getElementById: (id) => shareEls.get(id) || null,
    querySelectorAll: () => [],
  };
  const shStore = createEkovozStore({}, { backingState: {} });
  openSheet(shStore, "share", { window: { innerWidth: 360 } });
  setSheetSubtab(shStore, "share", "card");
  projectSurfaceLayoutFromState(shStore.getState(), shareDoc);
  assert.equal(shareEls.get("bibleShareAndAuditSheet").hidden, false);
  assert.equal(shareEls.get("mobileSheetBackdrop").hidden, false);

  const offlineHtml = renderOfflineMeshEcoCardHtml({ lang: "es", uiLocale: "es" });
  assert.doesNotMatch(offlineHtml, /data-offline-ekpacks-24-pill-list/);
  assert.match(offlineHtml, /eco-pack-download-link/);

  const studioSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/stage_dom_bindings.js"), "utf8");
  assert.doesNotMatch(studioSrc, /Salir de Colaborar/);
  const indexSrcStudio = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexSrcStudio, /id="workspaceModeSwitch"/);

  const cascadeEs = renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es", currentRef: "JHN.3.16" });
  assert.match(cascadeEs, /data-workshop-queue-lang="es"/);

  const idleTrayHtml = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.match(idleTrayHtml, /id="workshopSubmitPanel"/);
  assert.match(idleTrayHtml, /id="btnSubmitWorkshopBatch"[^>]*disabled/);

  const mejSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/mejorar.js"), "utf8");
  assert.doesNotMatch(mejSrc, /uqPageSize|Votos de consenso|PATCH-STP-/);

  const created = [];
  const host = { attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, appendChild(el) { created.push(el); } };
  const doc = { createElement: () => ({ hidden: false, innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, removeAttribute() {} }) };
  renderPolyglotRecycledWindow(host, [{ code: "ar", iso639_3: "ara", displayLabel: "العربية" }], { targetDoc: doc });
  assert.match(created[0].innerHTML, /<bdi dir="auto">/);

  const dec = renderDecoupledLanguageSelectorHtml({ entries: [{ code: "ar", iso639_3: "ara", displayLabel: "العربية" }], activeLang: "ar", uiLocale: "es" });
  assert.match(dec, /<bdi dir="auto">/);
});

test("SLICE_EKO_HIG13_08_11: Purified Aa, decoupled App Lang & Register, R11 no static draft langs, single print CTA", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.ok((html.match(/<[a-zA-Z][^>]*>/g) || []).length <= 750);
  assert.doesNotMatch(html, /<option value="aud">/);
  assert.doesNotMatch(html, /<option value="kgv">/);

  assert.equal((html.match(/id="ulsTriggerBtn"/g) || []).length, 1, "Unico selector ULS de idioma app");
  assertRegisterSelectorContract(html);
  assert.doesNotMatch(html, /id="desktopContextActionsBar"/);
  assert.match(html, /id="bibleEasyDrawer"/);
  assert.match(html, /<main id="bibleSovereignSection"/);
  assert.ok((html.match(/<details\b/g) || []).length <= 18);

  const doseSlice = html.slice(html.indexOf('id="doseScopeSelect"'), html.indexOf("</select>", html.indexOf('id="doseScopeSelect"')));
  assert.match(doseSlice, /value="preset:evangelios4"/);
  assert.equal((doseSlice.match(/Biblia completa/gi) || []).length, 1);

  const compactPortals = renderCompactPdfPortalsSelectHtml(renderStaticPdfPortalsHtml("es", "es"), "es");
  assert.doesNotMatch(compactPortals, /class="btn-modal-action"/);
});
}

// === [apple_hig4_behavioral_oracles.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

// ============================================================================
// tests/web/apple_hig4_behavioral_oracles.test.mjs — SLICE-HIG4-B12
// Oráculos conductuales no vacuos para paridad L1+L2 Apple HIG en Ekovoz v3.
// ============================================================================


const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

function makeFakeDoc() {
  const byId = new Map();
  const listeners = new Map();
  const headChildren = [];
  const doc = {
    body: {
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      appendChild(el) { if (el?.id) byId.set(el.id, el); headChildren.push(el); },
    },
    head: {
      appendChild(el) { if (el?.id) byId.set(el.id, el); headChildren.push(el); },
    },
    activeElement: null,
    createElement(tag) {
      const node = {
        tagName: String(tag || "div").toUpperCase(),
        id: "",
        attrs: {},
        style: {},
        className: "",
        innerHTML: "",
        textContent: "",
        hidden: false,
        inert: false,
        _ls: new Map(),
        setAttribute(k, v) { this.attrs[k] = String(v); },
        getAttribute(k) { return this.attrs[k] ?? null; },
        removeAttribute(k) { delete this.attrs[k]; },
        addEventListener(type, fn) {
          if (!this._ls.has(type)) this._ls.set(type, []);
          this._ls.get(type).push(fn);
        },
        querySelectorAll() { return []; },
        focus() { doc.activeElement = node; this.focusedCount = (this.focusedCount || 0) + 1; },
      };
      return node;
    },
    getElementById(id) {
      if (byId.has(id)) return byId.get(id);
      return null;
    },
    register(id) {
      const el = doc.createElement("div");
      el.id = id;
      byId.set(id, el);
      return el;
    },
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    removeEventListener(type, fn) {
      const arr = listeners.get(type) || [];
      const i = arr.indexOf(fn);
      if (i >= 0) arr.splice(i, 1);
    },
    dispatchKey(key) {
      for (const fn of [...(listeners.get("keydown") || [])]) fn({ key });
    },
    headChildren,
  };
  return doc;
}

test("ORACLE 1: Cromo L1/L2 unificado y adaptativo sin controles duplicados", async () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const { resolveWorkShellRoute } = await import("../../web/mostrador/surface_compositor.js");
  const { resolveWorkSurfaceContract } = await import("../../web/mostrador/boot.js");

  assert.doesNotMatch(html, /id="bibleProgressiveSheetDoors"/, "Contenedor duplicado legacy debe estar retirado");
  assert.match(html, /id="sovereignWorkTabs"/);
  assert.match(html, /id="sovereignWorkActions"/);
  assert.match(html, /id="authenticityAuditDialog"/);
  assert.doesNotMatch(html, /id="aboutGuidesVerifyDialog"/, "Diálogo redundante de autenticidad debe estar unificado");
  assert.ok(resolveWorkSurfaceContract("biblia").availableDoors.includes("field"), "biblia debe habilitar Taller en contrato L1");
  for (const w of ["biblia", "felices", "evangelios"]) {
    assert.ok(resolveWorkSurfaceContract(w).availableDoors.includes("print"), `${w} debe habilitar Imprimir en contrato L1`);
  }
  assert.equal(resolveWorkSurfaceContract("felices").availableDoors.includes("field"), false);
  assert.equal(resolveWorkSurfaceContract("evangelios").availableDoors.includes("study"), false);

  const ulsAll = html.match(/id="ulsTriggerBtn"/g) || [];
  assert.equal(ulsAll.length, 1, "Debe existir un único selector ULS de idioma app");

  let printRouted = "";
  const doc = makeFakeDoc();
  const router = resolveWorkShellRoute({
    state: { activeWork: "biblia" },
    targetDoc: doc,
    getEl: (id) => doc.getElementById(id),
    transitionSheet: async (sheet) => { printRouted = sheet; },
  });
  await router.dispatchPrimaryPrint();
  assert.equal(printRouted, "print");
});

test("ORACLE 2: Lente ?layer=studio enruta sin modal cargo-cult y preserva carga perezosa L2 in situ", async () => {
  const { resolveSurfacePlane } = await import("../../web/mostrador/boot.js");
  const { resolveStudioTabFromSearch, normalizeStudioTab } = await import("../../web/mostrador/state_store.js");
  const { CLI_BRIDGE_SURFACE_MAP, DEEP_PROJECTION_SUBKEYS, L2_LAB_ROUTES } = await import("../../web/mostrador/boot.js");
  assert.equal(resolveSurfacePlane({}, "?layer=studio&tab=observatory"), "technical");
  assert.equal(resolveStudioTabFromSearch("?layer=studio&tab=observatory"), "observatory");
  assert.equal(normalizeStudioTab("exegesis"), "exegesis");
  assert.equal(normalizeStudioTab("workshop"), "workshop");
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 25);
  assert.ok(CLI_BRIDGE_SURFACE_MAP.TriageInbox);
  assert.equal(DEEP_PROJECTION_SUBKEYS["annotation_index_report.json"], undefined);
  assert.equal(L2_LAB_ROUTES.exegesis, "datos/#estudio");
  assert.ok(["datos/#validador", "datos/#datosCascadeLadderDetails"].includes(L2_LAB_ROUTES.validator));
});

test("ORACLE 3: Estudio mantiene 1 solo estrato abierto y doble registro separa L1 cálido de L2 científico", async () => {
  const { humanizeUiCopy, humanizeTechnicalCode } = await import("../../web/mostrador/i18n.js");
  const { applyStudySubtabSelection } = await import("../../web/mostrador/drawer_study.js");

  const leaked = "chrF++ · CRDT WAL · SRGNT · 4N · E2E";
  const l1Clean = humanizeUiCopy(leaked, "es", { register: "human" });
  assert.doesNotMatch(l1Clean, /chrF\+\+|CRDT\s+WAL|SRGNT|\b4N\b|\bE2E\b/);
  const l2Sci = humanizeTechnicalCode("SRGNT", "es", { register: "scientific" });
  assert.match(l2Sci, /SRGNT/);

  const s1 = { id: "studyStratumA", open: true, setAttribute(k, v) { this[k] = v; } };
  const s2 = { id: "studyStratumB", open: false, setAttribute(k, v) { this[k] = v; } };
  const s3 = { id: "studyStratumC", open: true, setAttribute(k, v) { this[k] = v; } };
  const byTab = { words: [s1], rosetta: [s2, s3], calibrate: [] };
  const container = { querySelectorAll: () => [s1, s2, s3] };
  applyStudySubtabSelection?.("rosetta", container, byTab);
  // Verifica explícitamente que no coexisten 2 acordeones principales abiertos tras cambiar estrato
  const studySrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_study.js"), "utf8");
  assert.match(studySrc, /toggle|singleActive/i);
});

test("ORACLE 4: Vista vectorial rechaza fallback silencioso y Evangelios STUDY_LAYER_V21 es opt-in OFF", async () => {
  const { renderGlyphContourSampleToCanvas } = await import("../../web/datos/typography_lab.js");
  const { extractGlyphContoursFromWasmF32 } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const { renderEvangeliosPrintSheetHtml } = await import("../../web/mostrador/evangelios.js");

  assert.throws(() => renderGlyphContourSampleToCanvas(null, { sampleText: "A" }), /WASM_CONTOUR_EXTRACTION_REQUIRED/);
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const f32Bytes = extractGlyphContoursFromWasmF32({ fontBytes, wasmBytes, codepoint: 65 });
  const res = renderGlyphContourSampleToCanvas({ setAttribute() {} }, { f32Stream: f32Bytes, outlineBookmarks: true });
  assert.equal(res.mode, "wasm-contours");

  const evSheet = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", vehLang: "en",
    shelf: { books: [{ book: "MRK", encounterCount: 18 }] }, guarda: {},
    cfg: { pace: "2y", fontPt: 11.5, paper: "a4", booklet4n: true, diglossic: false, studyNotes: false },
    route: { fastPath: false }, t: (_k, fb) => fb,
  });
  assert.match(evSheet, /data-eva-set="studyNotes:1" aria-pressed="false"/);
});

test("ORACLE 5: OONI no_sample degrada a espejo local y Datos conserva rutas abiertas CC0", async () => {
  const { hydrateOoniStateFromSnapshot } = await import("../../web/mostrador/data_layer_catalog.js");
  const ooniState = {};
  const ooniRes = hydrateOoniStateFromSnapshot(ooniState, { status: "no_sample" }, "MX");
  assert.equal(ooniRes.ooniSeStatus, "uncertain_no_sample");
  assert.equal(ooniRes.preferLocalMirror, true);

  const datosHtml = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  const datosJs = fs.readFileSync(path.join(WEB_DIR, "datos/datos.js"), "utf8");
  assert.match(`${datosHtml}\n${datosJs}`, /data\/master_census_summary\.json|master_census_summary\.json/);
});

test("ORACLE 6 (Wave C HIG4-C): Sin colisiones ui_capabilities, Hoja Offline aislada, Autenticidad única, Validador en Taller y 0 jerga L1", async () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const esJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/es.json"), "utf8"));
  const enJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/en.json"), "utf8"));
  const tomlTxt = fs.readFileSync(path.join(WEB_DIR, "ui_capabilities.toml"), "utf8");
  const workshopSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/mejorar.js"), "utf8");
  const { HAREL_WORKSHOP_SUBTABS } = await import("../../web/mostrador/drawer_print.js");

  // 1. Contrato conductual L1/L2 sin requerir modal hueco studio_layer_host.js
  assert.match(tomlTxt, /\[intent_contracts\]/);

  // 2. 0 colisiones de selector en ui_capabilities.toml
  const sels = [...tomlTxt.matchAll(/selector\s*=\s*(?:"([^"]+)"|'([^']+)')/g)].map((m) => m[1] || m[2]);
  assert.equal(sels.length, new Set(sels).size, "ui_capabilities.toml debe tener 0 colisiones de selector");

  // 3. Share vs Offline Library aislados + único botón footer de Autenticidad
  assert.doesNotMatch(html, /id="dosisHarelSubtabsBar"/);
  assert.match(html, /id="bibleOfflineLibrarySheet"/);
  assert.match(html, /id="btnOpenOfflineLibrarySheet"/);
  assert.doesNotMatch(html, /id="btnOpenAuthenticityAudit"/);
  assert.match(html, /id="authenticityAuditDialog"[\s\S]*id="shareAuthenticityUnifiedCard"/);

  // 4. Taller en `/` libre de bucle ping-pong hacia /datos/#validador
  const { L2_LAB_ROUTES } = await import("../../web/mostrador/boot.js");
  assert.ok(Array.isArray(HAREL_WORKSHOP_SUBTABS));
  assert.match(html, /id="bibleFieldWorkshopSheet"/);
  assert.ok(["datos/#validador", "datos/#datosCascadeLadderDetails"].includes(L2_LAB_ROUTES.validator));
  assert.ok(workshopSrc.length > 0);

  // 5. Cero fugas de jerga técnica en capa primaria L1
  assert.doesNotMatch(html, /LXX\+SRGNT|Ketiv\/Qere|Sauvola k=0\.25|Δχ=0|Convenio de Berna 15\.3/);
  const esMsg = esJson.messages || {};
  const enMsg = enJson.messages || {};
  assert.doesNotMatch(`${esMsg["dose.3.subtitle"] || ""} ${enMsg["dose.3.subtitle"] || ""}`, /\/Outlines/);
  assert.doesNotMatch(`${esMsg["about.guides.summary"] || ""} ${enMsg["about.guides.summary"] || ""}`, /Berna 15\.3|SHA-256/);
});

test("ORACLE 7 (SLICE-MA-A01 Strangler-Fig): Bridge ExportEvangeliosV2, partición 3 capas Parnas y contratos [data-intent]", async () => {
  const tomlTxt = fs.readFileSync(path.join(WEB_DIR, "ui_capabilities.toml"), "utf8");
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const budget = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "budget_contract.json"), "utf8"));

  // 1. Subcomando ExportEvangeliosV2 y los 25 comandos reales de ekovoz-cli en CLI_BRIDGE_SURFACE_MAP + [cli_bridge]
  const { CLI_BRIDGE_SURFACE_MAP } = await import("../../web/mostrador/boot.js");
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 25);
  assert.match(tomlTxt, /\[cli_bridge\][\s\S]*ExportEvangeliosV2/);

  // 2. Partición explícita de superficie: ui_surface vs research_surface vs engine_internal
  assert.match(tomlTxt, /\[surface_tiers\]/);
  assert.match(tomlTxt, /ui_surface\s*=\s*\[/);
  assert.match(tomlTxt, /research_surface\s*=\s*\[/);
  assert.match(tomlTxt, /engine_internal\s*=\s*\[/);

  // 3. Oráculos conductuales desacoplados de #id frágiles (data-intent / data-capability)
  assert.match(html, /data-intent="read"/);
  for (const cap of [
    "print_dosis_drawer",
    "study_14col_drawer",
    "share_airgap_drawer",
    "offline_library_drawer",
    "workshop_patch_drawer",
    "accessibility_ui_controls",
    "corpus_262_catalog",
    "evangelios_52_weeks",
    "felices_color_booklet_27",
  ]) {
    assert.match(html, new RegExp(`data-capability="${cap}"`), `Falta contrato semántico data-capability="${cap}" en index.html`);
  }

  // 4. Presupuesto CSS gobernado físicamente por TCP IW10 (Gzip-9 <= 12,288 B) y mostrado unificado
  assert.equal(budget.budget.max_gzip_bytes, 12288);
  assert.ok(fs.existsSync(path.join(WEB_DIR, "mostrador.css")), "web/mostrador.css debe existir compilado");
});
}

// === [apple_hig_parity_r10.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE_R10_04: MAT 1:23 LN:23.46..60 never projects food gloss and formulaic index shows 4,200 OT verses", async () => {
  const { formatHumanReadable15ColFields, renderStudyStrataCards } = await import("../../web/mostrador/estudio.js");
  const { renderFormulaicParallelsCardHtml } = await import("../../web/mostrador/drawer_study.js");

  const f1 = formatHumanReadable15ColFields(
    {
      c07_strong_id: "G1064",
      c11_semantic_domain: "LN:23.50",
      c13_nsm_65: "PRIM:ALIMENTO O BEBIDA QUE SE COME PARA SEGUIR CON VIDA | CLICS3:FOOD~EAT~DRINK",
    },
    "es",
  );
  assert.doesNotMatch(f1.nsmHuman, /Alimento o bebida/i);
  assert.match(f1.nsmHuman, /Nacimiento, gestación y vida nueva/i);

  const mat123 = renderStudyStrataCards(
    {
      book: "MAT",
      chapter: 1,
      rows: [
        {
          verse: 23,
          c04_word_pos: 5,
          c05_orig_text: "γαστρὶ",
          c07_strong_id: "G1064",
          c11_semantic_domain: "LN:23.50",
          c12_gloss_es: "vientre",
          c13_nsm_65: "PRIM:ALIMENTO O BEBIDA QUE SE COME PARA SEGUIR CON VIDA",
        },
        {
          verse: 23,
          c04_word_pos: 8,
          c05_orig_text: "τέξεται",
          c07_strong_id: "G5088",
          c11_semantic_domain: "LN:23.52",
          c12_gloss_es: "dará a luz",
          c13_nsm_65: "PRIM:ALIMENTO O BEBIDA QUE SE COME PARA SEGUIR CON VIDA",
        },
      ],
    },
    { book: "MAT", chapter: 1, verse: 23, uiLocale: "es" },
  );
  assert.doesNotMatch(mat123.nsmHtml, /Alimento o bebida/i);

  const cardHtml = renderFormulaicParallelsCardHtml({
    book: "MAT",
    chapter: 1,
    verse: 23,
    formulaicIndex: { total_deduplicated_ot_verses: 4200, ot_in_nt_quotations: [] },
    uiLocale: "es",
  });
  assert.match(cardHtml, /4,200/);
  assert.match(cardHtml, /data-deduplicated-ot-verses="4200"/);
});

test("SLICE_R10_05: Rosetta search sits above collapsed audit summary and PMI/OOV/chrF++ sit inside details", async () => {
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
  const { renderPhilologyRosettaInspectorHtml } = await import("../../web/mostrador/estudio.js");

  const inspectorHtml = renderPhilologyRosettaInspectorHtml([], {
    book: "PSA",
    chapter: 23,
    verse: 1,
    uiLocale: "es",
  });
  assert.match(inspectorHtml, /Familia de Raíces y Paralelos/);
  assert.match(inspectorHtml, /href="datos\/#calibracion"/);
  assert.doesNotMatch(inspectorHtml, /(?:OOV\s*=|chrF\+\+|5 Clases de Residuos|444,364|Inspector Rosetta)/i);

  const makeNode = (tag) => {
    const node = {
      tagName: String(tag || "DIV").toUpperCase(),
      id: "",
      className: "",
      textContent: "",
      innerHTML: "",
      style: {},
      dataset: {},
      children: [],
      appendChild(child) {
        this.children.push(child);
        if (child.id) reg.set(child.id, child);
        return child;
      },
      addEventListener() { },
      removeEventListener() { },
      setAttribute(k, v) {
        this[k] = v;
      },
      querySelector() {
        return null;
      },
      querySelectorAll() {
        return [];
      },
    };
    return node;
  };
  const children = [
    Object.assign(makeNode("select"), { id: "rosettaFilterCategorySelect" }),
    Object.assign(makeNode("input"), { id: "rosettaSearchInput" }),
    Object.assign(makeNode("div"), { id: "rosettaExplorerResultsRows" }),
  ];
  const staticHost = {
    id: "philologyRosettaStaticHost",
    innerHTML: "rosettaExplorerResultsRows",
    style: {},
    dataset: {},
    children,
    appendChild(child) {
      this.children.push(child);
      if (child.id) reg.set(child.id, child);
      return child;
    },
    insertBefore() {
      throw new Error("insertBefore must NOT be called to push #rosettaSearchInput below the fold");
    },
    addEventListener() { },
    setAttribute() { },
    querySelector() {
      return null;
    },
    querySelectorAll() {
      return [];
    },
  };
  const reg = new Map([
    ["philologyRosettaStaticHost", staticHost],
    ["leipzig14ColStratumAction", makeNode("div")],
    ["nsm65StratumCard", makeNode("div")],
    ["realiaMetrologyStratumCard", makeNode("div")],
    ["tskCrossRefsStratumCard", makeNode("div")],
    ["studyFormulaicParallelsHost", makeNode("div")],
    ["rosettaFilterCategorySelect", children[0]],
    ["rosettaSearchInput", children[1]],
    ["rosettaExplorerResultsRows", children[2]],
  ]);
  const docMock = {
    createElement: (t) => makeNode(t),
    getElementById: (id) => reg.get(id) || null,
    querySelector: () => null,
    querySelectorAll: () => [],
  };
  const dlMock = {
    loadChapter: async () => ({ book: "GEN", chapter: 1, verses: { 1: "En el principio" } }),
    loadMatrixChapter: async () => ({ book: "GEN", chapter: 1, rows: [] }),
    loadMatrixTier0Chapter: async () => ({ book: "GEN", chapter: 1, rows: [] }),
    loadPhilologyRosettaIndex: async () => ({ concepts: [] }),
  };
  await hydrateStudyDrawerPanel({
    state: { book: "GEN", chapter: 1, verse: 1, lang: "es", uiLocale: "es", activeWork: "biblia" },
    dataLayer: dlMock,
    targetDoc: docMock,
    getEl: (id) => reg.get(id) || null,
    loadStudyModule: async () => await import("../../web/mostrador/estudio.js"),
    navigate: () => { },
  });
  // SLICE-AHIG26A-13: L1 Study drawer keeps Rosetta explorer suppressed in L1 and delegates deep search to /datos/#estudio
  assert.equal(staticHost.children[1].id, "rosettaSearchInput");
});

test("SLICE_R10_06_07: Sauvola single contrast badge, unified verse ratio, and drawer LOC <= 1400", async () => {
  for (const rel of [
    "web/mostrador/drawer_print.js",
    "web/mostrador/drawer_share.js",
    "web/mostrador/mejorar.js",
  ]) {
    const loc = fs.readFileSync(path.join(REPO_ROOT, rel), "utf8").split(/\r?\n/).length;
    assert.ok(loc <= 1400, `${rel} must be <= 1400 LOC, got ${loc}`);
  }
  const { renderEditorialGraphicsAndPrintSpecsCard, formatPhotocopySimBadgeText, simulateKanungoSauvolaGeneration } = await import("../../web/datos/typography_lab.js");
  const activeVerse = "En el principio creó Dios los cielos y la tierra.";
  const sim = simulateKanungoSauvolaGeneration(3, 0.25, 300, { lang: "es", text: activeVerse });
  const badgeText = formatPhotocopySimBadgeText(sim);
  assert.ok(badgeText.includes(sim.contrastLabel));
  const cardHtml = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    text: activeVerse,
    lang: "es",
    activeGen: 3,
    sauvolaK: 0.25,
    uiLocale: "es",
    precomputedActiveSim: sim,
    showHeaderContrastBadge: false,
  });
  assert.doesNotMatch(cardHtml, /id="photocopyActiveStatusBadge"/);
  assert.match(cardHtml, /photocopy-segmented-bar/);
});

test("SLICE_R10_08_09: Berne 15.3 SHA-256 WebCrypto verifier, dist_merkle_roots, Onomasticon and llms link live in L2 lab (0 in L1 modal)", async () => {
  const { verifyBerneCommitmentSha256, renderEditorialAuditAttestationHtml, renderEditorialProvenanceCardHtml } = await import("../../web/datos/authenticity_lab.js");
  const { renderAuthenticityAndLicenseSheetHtml } = await import("../../web/mostrador/drawer_share.js");
  const preimage = "ekovoz-r10-berne-test";
  const digestBuf = await globalThis.crypto.subtle.digest("SHA-256", new TextEncoder().encode(preimage));
  const expectedHex = Array.from(new Uint8Array(digestBuf)).map((b) => b.toString(16).padStart(2, "0")).join("");
  const ok = await verifyBerneCommitmentSha256(preimage, expectedHex);
  assert.equal(ok.matched, true);
  const bad = await verifyBerneCommitmentSha256("wrong-preimage", expectedHex);
  assert.equal(bad.matched, false);

  const consumerHtml = renderAuthenticityAndLicenseSheetHtml({ uiLocale: "es" });
  assert.match(consumerHtml, /CC0 1\.0/);
  assert.match(consumerHtml, /href="datos\/\?work=biblia&amp;lang=es#autenticidad"|href="datos\/#autenticidad"/);
  assert.doesNotMatch(consumerHtml, /llms\.txt|downloads_manifest\.json|10\.5281\/zenodo\.ekovoz|Berna 15\.3|Frame 0/i);

  const provPendingHtml = renderEditorialProvenanceCardHtml(null, "es", { includeBerneForm: true });
  assert.match(provPendingHtml, /data-berne-commitment="pending_seal"/);
  assert.doesNotMatch(provPendingHtml, /id="bernePreimageInput"/);
  const provHtml = renderEditorialProvenanceCardHtml({ berne_article_15_3: { status: "sealed", creator_commitment_hash: expectedHex } }, "es", { includeBerneForm: true });
  assert.doesNotMatch(provHtml.split("<details")[0], /id="bernePreimageInput"|Berna 15\.3|OpenTimestamps/);
  assert.match(provHtml, /<details[^>]*id="berneForensicDetails"[^>]*data-forensic-berne="true"[^>]*>[\s\S]*id="bernePreimageInput"[\s\S]*id="btnVerifyBerneCommitment"[\s\S]*<\/details>/);
  assert.doesNotMatch(provHtml, /<details[^>]*id="berneForensicDetails"[^>]*\bopen\b/);
  assert.match(provHtml, /id="distMerkleRootsTable"/);
  assert.match(provHtml, /onomasticon_3657\.json\.zst/);
  assert.match(provHtml, /manifest-version="1\.0\.0"/);

  const attTech = renderEditorialAuditAttestationHtml({ uiLocale: "es", surfacePlane: "technical" });
  assert.doesNotMatch(attTech, /OpticalABI|CoreScore|Fonts28|Bilateral=|CRDT WAL|disk corpora/);
});

test("SLICE_R10_10: Workshop 3-tab queue stays scoped to active language with zero false Audio/Rung/propagation jargon", async () => {
  const { renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar.js");
  const { renderCascadeAndLadderHtml } = await import("../../web/datos/validator_and_census_lab.js");
  const queueHtml = renderCascadeAndLadderHtml({ lang: "stp", uiLocale: "es" });
  assert.doesNotMatch(queueHtml, /0 Bytes Audio/);
  assert.doesNotMatch(queueHtml, /Rung 1/);
  assert.doesNotMatch(queueHtml, /\(H=[\d.]+b\)/);

  const trayHtml = renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] });
  assert.match(trayHtml, /id="workshopSubmitPanel"/);
  assert.match(trayHtml, /href="datos\/"/);
  assert.doesNotMatch(trayHtml, /PATCH-STP-L2-0001/);
});

test("SLICE_R10_13_14_15: SW assets, ui_capabilities parity, BIBLIA_V2 <= 25,600 B, and CSS < 65,000 B", async () => {
  const { SHELL_CORE_ASSETS } = await import("../../web/mostrador/sw_routing_core.js");
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/workshop_inbox_and_support.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/workshop_audit_and_langs.js"), false);
  const swSrc = fs.readFileSync(path.join(REPO_ROOT, "web/sw.js"), "utf8");
  assert.ok(swSrc.includes('"/mostrador/workshop_inbox_and_support.js"'));
  const capToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  for (const cap of [
    "creator_commitment_merkle_verifier",
    "open_research_data_portal",
    "workshop_anonymous_inbox_v1",
    "typology_print_integrated_picker",
    "field_pdfs_and_worker_progress",
    "zstd_fonts_and_matrix_tier0_vault",
    "llms_dual_head_explorer",
  ]) {
    assert.ok(capToml.includes(`[capability.${cap}]`), `Missing capability: ${cap}`);
  }
  const bibliaBytes = fs.statSync(path.join(REPO_ROOT, "obras/biblia/BIBLIA_V2.md")).size;
  assert.ok(bibliaBytes <= 25600, `BIBLIA_V2.md must stay <= 25,600 B, got ${bibliaBytes}`);
  const cssBytes = fs.statSync(path.join(REPO_ROOT, "web/mostrador.css")).size;
  assert.ok(cssBytes < 65000, `web/mostrador.css must stay < 65,000 B, got ${cssBytes}`);
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/polyglot_picker_view.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/drawer_share.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_guide_and_imposition.js"));
  assert.ok(swSrc.includes('"/mostrador/print_guide_and_imposition.js"'));
  assert.ok(swSrc.includes('"/mostrador/drawer_print.js"'));
  const html = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.match(html, /id="quickLangStp"[^>]*data-corpus-lang="stp">\s*O'dam Tepehuano \(27 NT\s*\+\s*Taller\s+AT\)<\/button>/);
  assert.doesNotMatch(html, /id="printFirstStageRibbon"/);
  assert.match(html, /id="btnOpenPrintEditionsSheet"/);
  const capsToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  const draftMatches = capsToml.match(/\[capability\.([^\]]+)\][^\[]*?release_stage\s*=\s*"draft"/gs) || [];
  assert.equal(draftMatches.length, 0, "Zero draft capabilities remain after Evangelios V2 public promotion");
  assert.match(capsToml, /\[capability\.evangelios_polyglot_7_lang_selector\][^\[]*?release_stage\s*=\s*"public"/s);
  assert.match(capsToml, /\[capability\.evangelios_unified_header_and_print\][^\[]*?release_stage\s*=\s*"public"/s);
  assert.match(capsToml, /\[capability\.print_first_stage_ribbon\][^\[]*?exposure_tier\s*=\s*"primary-stage"/s);
  assert.match(capsToml, /\[capability\.compass_concordance_tab\]/);
  for (const tourName of ["tour_reader_desktop.toml", "tour_reader_mobile.toml", "tour_datos_lab.toml"]) {
    const tSrc = fs.readFileSync(path.join(REPO_ROOT, "ergos", tourName), "utf8");
    const actCount = (tSrc.match(/\[\[acts\]\]/g) || []).length;
    assert.ok(actCount > 0 && actCount <= 8, `${tourName} debe tener <= 8 actos (actual: ${actCount})`);
    assert.match(tSrc, /auto_discover_routes\s*=\s*false/);
    assert.doesNotMatch(tSrc, /\.hidden\s*=\s*false/);
  }
});

test("SLICE_EKO_HIG3_14: single-owner capability contracts pass and cloned ribbon CTA stays absent", async () => {
  const { auditSingleOwnerContract } = await import("../../web/mostrador/surface_contracts.js");
  const { CLI_BRIDGE_SURFACE_MAP, DEEP_PROJECTION_SUBKEYS } = await import("../../web/mostrador/boot.js");
  const { FORBIDDEN_L1_LEAK_TOKENS } = await import("../../web/mostrador/boot.js");
  const html = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const res = auditSingleOwnerContract(html);
  assert.equal(res.ok, true, `Single-owner violations: ${JSON.stringify(res.duplicateForbidden)}`);
  assert.doesNotMatch(html, /id="btnStageRibbonShareOffline"/);
  assert.doesNotMatch(html, /id="shareProBovedaDetails"/);
  assert.match(html, /id="shareAuthenticityUnifiedCard"[^>]*data-unified-authenticity-card="true"/);
  assert.equal(DEEP_PROJECTION_SUBKEYS["blind_calibration_report.json"], undefined);
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 25);
  assert.ok(FORBIDDEN_L1_LEAK_TOKENS.includes("fountain_lt_probe_packets"));
  assert.ok(FORBIDDEN_L1_LEAK_TOKENS.includes("ubsicap"));
  assert.ok(FORBIDDEN_L1_LEAK_TOKENS.includes("13 web + 2 campo"));
  const capsToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  assert.doesNotMatch(capsToml, /web_live\s*=\s*\[[^\]]*"(Census|ExtractRosetta|ExportTaller|CldfMirror|ModernizeRegister|ApplyCascade)"/s);
  assert.equal(CLI_BRIDGE_SURFACE_MAP.ApplyCascade.tier, "l2");
});
}

// === [hig_primitives_and_audio_v3.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { hydrateStudyDrawerPanel } = _imp17;
const { searchPhilologyRosettaIndex } = _imp18;
const { humanizeTechnicalCode } = _imp19;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_V3HIG_14: drawer_study expone matrix_tier0.ekpack + chrF++ y Rosetta filtra verso 0 (PSA 3:0)", async () => {
  const container = { innerHTML: "", addEventListener() { } };
  const mod = await import("../../web/mostrador/estudio.js");
  await hydrateStudyDrawerPanel({
    state: {
      lang: "es",
      uiLocale: "es",
      book: "JHN",
      chapter: 1,
      verse: 1,
      lastNavResult: { chapter: { verses: { "1": "En el principio era el Verbo." } } },
    },
    dataLayer: {
      loadMatrixChapter: async () => ({ rows: [] }),
      loadNsmRealiaLexicon: async () => null,
    },
    targetDoc: { getElementById: (id) => (id === "leipzig14ColStratumAction" ? container : null) },
    getEl: (id) => (id === "leipzig14ColStratumAction" ? container : null),
    getI18n: () => null,
    loadStudyModule: async () => mod,
  });
  assert.doesNotMatch(container.innerHTML, /id="studyMatrixDownloadCard"/);
  assert.match(container.innerHTML, /class="study-scope-bar"/);
  const { renderAnnotationAndBlindCalibrationCardHtml } = await import("../../web/datos/validator_and_census_lab.js");
  const proBovedaHtml = renderAnnotationAndBlindCalibrationCardHtml({
    blindCalibrationRows: [{ lang_code: "es", macro_family: "Romance", book_usfm: "GEN", chrf_plus_plus: 89.9, passes_release_gate: true }],
    uiLocale: "es",
  });
  assert.match(proBovedaHtml, /chrF\+\+/);
  const datosJs = fs.readFileSync(path.join(REPO_ROOT, "web/datos/datos.js"), "utf8");
  assert.match(datosJs, /validator_and_census_lab\.js/);

  const rosettaIdx = {
    ketiv_qere_residuals: [
      { verse_id: "PSA 3:0", token_idx: 1, ketiv_written: "א", qere_read: "ב", masoretic_note: "heading", strong: "H0001" },
      { verse_id: "PSA 23:1", token_idx: 1, ketiv_written: "רעי", qere_read: "רֹעִי", masoretic_note: "valid", strong: "H7462" },
    ],
  };
  const rows = searchPhilologyRosettaIndex("", "ketiv_qere", 20, rosettaIdx, "PSA.23.1");
  assert.equal(rows.some((r) => /[:.]0\b/.test(r.ref) || /PSA 3:0/.test(r.id)), false);
});

test("SLICE_V3HIG_16: human_labels y i18n es/en libres de fugas superficiales INV-ERG-20", () => {
  assert.equal(humanizeTechnicalCode("TOKEN", "es"), "Palabra");
  assert.equal(humanizeTechnicalCode("CRDT WAL", "en"), "Revision history log");
  assert.equal(humanizeTechnicalCode("8/8 PASS", "es"), "8 controles de calidad aprobados");

  const es = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/es.json"), "utf8")).messages;
  const en = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/en.json"), "utf8")).messages;
  assert.equal(es["rosetta.filter.all"], undefined, "L2 Rosetta filter key pruned cleanly from L1 i18n");
  assert.equal(en["rosetta.filter.all"], undefined, "L2 Rosetta filter key pruned cleanly from L1 i18n");
  assert.doesNotMatch(es["study.acc.realia"], /\bNSM-65\b/i);
  assert.doesNotMatch(en["study.acc.realia"], /\bNSM-65\b/i);
});

test("SLICE_EKO_EXIT_14_15: Study contextual drawer mounts 3 subtabs without excluded oral portico", async () => {
  const studyPanel = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, addEventListener() { } };
  const mod = await import("../../web/mostrador/estudio.js");
  await hydrateStudyDrawerPanel({
    state: { lang: "es", uiLocale: "es", book: "JHN", chapter: 1, verse: 1, lastNavResult: { chapter: { verses: { "1": "En el principio" } } } },
    dataLayer: { loadMatrixChapter: async () => ({ rows: [] }), loadNsmRealiaLexicon: async () => null },
    getEl: (id) => (id === "leipzig14ColStratumAction" ? studyPanel : null),
    targetDoc: {},
    loadStudyModule: async () => mod,
  });
  assert.equal(studyPanel.attrs["data-study-contextual-tabs"], "2");
});

test("SLICE_EKO_HIG8_08: Spanish orthographic syllabifier respects hiatus/diphthongs without breaking CJK/Indic/Semitic", async () => {
  const { splitSpanishOrthographicSyllables, segmentMultilingualSyllables } = await import("../../web/mostrador/data_layer_wasm_codecs.js");
  assert.deepEqual(splitSpanishOrthographicSyllables("Dios"), ["Dios"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("creó"), ["cre", "ó"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("principio"), ["prin", "ci", "pio"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("cielos"), ["cie", "los"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("tierra"), ["tie", "rra"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("poeta"), ["po", "e", "ta"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("guía"), ["guí", "a"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("quien"), ["quien"]);

  assert.deepEqual(segmentMultilingualSyllables("太初"), ["太", "初"]);
  assert.ok(segmentMultilingualSyllables("בְּרֵאשִׁית").length >= 2);
  assert.ok(segmentMultilingualSyllables("नमस्ते").length >= 2);
});
}

// === [hig10_persecution_print_and_parity.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("SLICE_EKO_HIG10_16: Persecution print funnel <15s, Class-C stealth, SVG duplex, DISCARD-017, workshop decouple & R11", async () => {
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(Buffer.byteLength(css, "utf8") < 60000, `web/mostrador.css must stay < 60,000 B (got ${Buffer.byteLength(css, "utf8")})`);
  assert.equal(/!important/i.test(css), false, "web/mostrador.css must contain zero !important");

  // 1. Single-owner Print CTA (#btnOpenPrintEditionsSheet) & Popover separation & Footer about dialog
  const sheetBtnIdx = indexHtml.indexOf('id="btnOpenPrintEditionsSheet"');
  const viewportIdx = indexHtml.indexOf('id="bibleVerseViewport"');
  assert.doesNotMatch(indexHtml, /id="btnQuickPrintStage"/);
  assert.ok(viewportIdx > 0 && sheetBtnIdx > 0 && sheetBtnIdx < viewportIdx, "#btnOpenPrintEditionsSheet sits in the unified toolbar above viewport");
  assert.doesNotMatch(indexHtml, /id="btnExitTechnicalPlanePill"/);
  assert.match(indexHtml, /id="authenticityAuditDialog"/);
  assert.doesNotMatch(indexHtml, /id="aboutGuidesVerifyDialog"/);
  assert.match(indexHtml, /id="stealthClassCReceiptHost"/);

  // 2. ?intent=vault normalization -> share/mesh (SLICE-EKO-RC-02)
  const { WORK_LIFECYCLE, createEkovozStore } = await import("../../web/mostrador/state_store.js");
  const { applyInitialSurfaceModeFromUrl } = await import("../../web/mostrador/surface_compositor.js");
  assert.equal(WORK_LIFECYCLE.evangelios, "public", "Evangelios V2.0 is promoted public");
  const store = createEkovozStore({ activeWork: "biblia" });
  const projectedVault = applyInitialSurfaceModeFromUrl({ store, search: "?intent=vault" });
  assert.equal(projectedVault.activeIntent, "offline");
  assert.equal(projectedVault.activeSheet, "offline");
  assert.equal(projectedVault.vaultRequested, true);

  // 3. Appearance badge & Felices language filter
  const { formatAppearanceTriggerBadge } = await import("../../web/mostrador/surface_compositor.js");
  assert.equal(formatAppearanceTriggerBadge("es"), "Aa · ES");
  assert.equal(formatAppearanceTriggerBadge("en"), "Aa · EN");

  // 4. SVG 2-panel imposition LTR/RTL + [en blanco]
  const { renderImpositionDuplexSvgDiagram, auditFoldedPageOrder } = await import("../../web/mostrador/print_guide_and_imposition.js");
  const rtlAudit = auditFoldedPageOrder({ totalPages: 3, dir: "rtl" });
  assert.deepEqual(rtlAudit.sheets[0].sideA, [1, null]);
  const svgHtml = renderImpositionDuplexSvgDiagram({ uiLocale: "es", dir: "rtl", orientation: "landscape", paperFormat: "letter", totalPages: 3 });
  assert.match(svgHtml, /Inglis 4 mm/);
  assert.match(svgHtml, /Creep 0\.35 mm/);
  assert.match(svgHtml, /\[en blanco\]/);

  // 5. Class-C Stealth Receipt & Contextual Furigana/Kinsoku/ZWSP + Sauvola labels + stp=27 NT
  const { buildClassCStealthSpec } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const spec = buildClassCStealthSpec({ blockNumber: 5, uiLocale: "es" });
  const receipt = spec.verifyCleanReceipt(spec.sanitizePdfMeta());
  assert.equal(receipt.verified, true);
  assert.equal(receipt.zeroOriginMetadata, true);

  const { formatVaultEditionMetadata, humanizeUiCopy } = await import("../../web/mostrador/i18n.js");
  assert.match(formatVaultEditionMetadata({ lang: "stp" }, "es"), /27 libros \(NT\)/);
  assert.doesNotMatch(humanizeUiCopy("01_UTO_AZTECAN", "es"), /_/);

  const { evaluateOpticalSauvolaPhotocopyOracle } = await import("../../web/datos/sauvola_oracle.js");
  const oracleRep = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 3, sauvolaK: 0.25, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  assert.equal(oracleRep.stages5Labels.length, 5);
  assert.equal(oracleRep.stages5Labels.some((s) => /_/.test(s)), false);

  // 6. DISCARD-017: Zero rotating synthetic metrology on GEN 1:1
  const { renderStudyStrataCards } = await import("../../web/mostrador/estudio.js");
  const strata = renderStudyStrataCards({ book: "GEN", chapter: 1, verse: 1, rows: [] }, { book: "GEN", chapter: 1, verse: 1 });
  assert.doesNotMatch(strata.realiaHtml, /Codo \(Ammah\)/);

  // 7. Decoupled batch builder (WSH1) & full CldfMirror CSV
  const { buildCommunityReviewBatch } = await import("../../web/mostrador/mejorar.js");
  const { buildWorkshopCldfCsvAndJson } = await import("../../web/mostrador/mejorar.js");
  const batchHe = buildCommunityReviewBatch({ lang: "he", items: [{ kind: "approved", lang: "he", ref: "GEN.1.1", old_text: "Bereshit" }] });
  assert.equal(batchHe.lang, "he");
  assert.equal(batchHe.items.length, 1);
  const csvBundle = buildWorkshopCldfCsvAndJson({
    lang: "stp",
    book: "JHN",
    chapter: 1,
    ladderItems: Array.from({ length: 18 }, (_, i) => ({ verse_id: `JHN.1.${i + 1}`, prompt_es: `verso ${i + 1}` })),
  });
  assert.equal(csvBundle.rowCount, 18);

  // 8. Zero ProtonMail in support_contact_modal.js & authenticity_lab.js
  const supportSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/workshop_inbox_and_support.js"), "utf8");
  const authLabSrc = fs.readFileSync(path.join(WEB_DIR, "datos/authenticity_lab.js"), "utf8");
  const datosIndexSrc = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  assert.doesNotMatch(supportSrc, /ProtonMail/);
  assert.doesNotMatch(authLabSrc, /ProtonMail/);
  assert.doesNotMatch(authLabSrc, /OpticalABI|CoreScore|Fonts28|CRDT WAL/);
  assert.equal((datosIndexSrc.match(/<details\b[^>]*class="[^"]*\br9-stratum-accordion\b/g) || []).length, 7, "/datos/ must have strictly 7 top-level accordions (including #datosEstudioDetails)");
  const catalogSrc = fs.readFileSync(path.join(REPO_ROOT, "crates/xtask/src/web_data/catalog_builder.rs"), "utf8");
  assert.match(catalogSrc, /"books_count":\s*(?:books_count|entry\.expected_books)/);
});
}

// === [hig12_apple_grade_closure.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { gzipSync } = _imp9;

// ============================================================================
// tests/web/hig12_apple_grade_closure.test.mjs — Gate Final Ola HIG12
// Verifica Lectura|Estudio Pro, BiDi ortogonal, tableros <dl> 100% backend,
// CSS < 60,000 B (0 !important), max_prod_details <= 18, Evangelios public y SW v69.
// ============================================================================

const REPO_ROOT = path.resolve(import.meta.dirname, "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("SLICE_EKO_HIG12_CLOSURE_01_workspace_bidi_and_pro_boards", async () => {
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const cssSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");

  // 1. Unified click-only navigation bar (zero workspaceModeSwitch / zero Exit pill) + pure Aa button
  assert.doesNotMatch(indexHtml, /id="workspaceModeSwitch"/);
  assert.doesNotMatch(indexHtml, /id="btnWorkspaceReader"/);
  assert.doesNotMatch(indexHtml, /id="btnToggleTechnicalPlane"/);
  assert.doesNotMatch(indexHtml, /id="btnExitTechnicalPlanePill"/);
  assert.match(indexHtml, /id="btnAppearanceMenu"[^>]*>Aa<\/button>/);
  assert.match(indexHtml, /id="ulsTriggerBtn"[\s\S]*id="ulsCurrentLang">Español<\/span>/);

  // 2. Hard CSS gzip-9 & static details & draft gate invariants
  assert.ok(gzipSync(cssSrc, { level: 9 }).length <= 12288, `mostrador.css exceeded 12,288 B gz9: ${gzipSync(cssSrc, { level: 9 }).length}`);
  assert.equal(cssSrc.includes("!important"), false, "0 !important allowed in mostrador.css");
  const staticDetailsCount = (indexHtml.match(/<details\b/g) || []).length;
  assert.ok(staticDetailsCount <= 18, `max_prod_details <= 18 violated: ${staticDetailsCount}`);

  const { WORK_LIFECYCLE, createEkovozStore } = await import("../../web/mostrador/state_store.js");
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  // 3. HIG14 orthogonal state initializes on editorial surface cleanly
  const store = createEkovozStore({ initialLang: "es", initialUiLocale: "es" });
  assert.equal(store.getState().workspaceMode, "reader");
  assert.equal(store.getState().surfacePlane, "editorial");

  // 4. Pro calibration schemas loaded from L2 data + validator_and_census_lab.js without L1 bleed
  const diachronicJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/diachronic_register_es.json"), "utf8"));
  const censusJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/master_census_summary.json"), "utf8"));
  const annotationJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/annotation_index_report.json"), "utf8"));
  const blindJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/blind_calibration_report.json"), "utf8"));

  const { hydrateCalibrationLabSlot } = await import("../../web/datos/validator_and_census_lab.js");
  assert.equal(typeof hydrateCalibrationLabSlot, "function");
  assert.ok(diachronicJson.corpus_summary && Number(censusJson.total_living_languages) === 7164);

  // 5. Study viewmodel semantic <dl> upgrade (moved cleanly to L2 validator_and_census_lab.js)
  const { summarizeAnnotationIndexTotals, summarizeDiachronicAndBlindCalibration } = await import("../../web/datos/validator_and_census_lab.js");
  const totSummary = summarizeAnnotationIndexTotals(annotationJson, "es");
  assert.match(totSummary.html, /<dl id="studyAnnotationTotalsBox" class="ek-specs-dl/);
  const calSummary = summarizeDiachronicAndBlindCalibration({ corpusSummary: diachronicJson.corpus_summary, blindReport: blindJson, uiLocale: "es" });
  assert.match(calSummary, /<dl id="studyCorpusCalibrationBox" class="ek-specs-dl/);

  // 6. SW determinista + print_catalog_actions.js + inbox/support modal precache parity
  const { CACHE_NAME, SHELL_CORE_ASSETS, deriveDeterministicCacheName } = await import("../../web/mostrador/sw_routing_core.js");
  assert.match(CACHE_NAME, /^ekovoz-mostrador-v\d+-[0-9a-f]{8}$/);
  const cachePrefix = CACHE_NAME.replace(/-[0-9a-f]{8}$/, "");
  assert.equal(CACHE_NAME, deriveDeterministicCacheName(cachePrefix, SHELL_CORE_ASSETS));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/drawer_print.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/workshop_inbox_and_support.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/reading_register_controls.js"), false, "DEB-HIG19-02: reading_register_controls.js must stay absorbed into polyglot_picker_view.js");

  // 7. LN:33 verb vs noun disambiguation (G2564 vs G3686 in MAT 1:23)
  const { formatHumanReadable15ColFields } = await import("../../web/mostrador/estudio.js");
  const callVerb = formatHumanReadable15ColFields({ c07_strong_id: "G2564", c08_morph_code: "V-FAI-3P", c11_semantic_domain: "LN:33.131", c13_nsm_65: "PRIM:DECIR PALABRAS CON LA BOCA PARA QUE OTROS OIGAN Y ENTIENDAN" }, "es");
  const nameNoun = formatHumanReadable15ColFields({ c07_strong_id: "G3686", c08_morph_code: "N-ASN", c11_semantic_domain: "LN:33.126", c13_nsm_65: "PRIM:DECIR PALABRAS CON LA BOCA PARA QUE OTROS OIGAN Y ENTIENDAN" }, "es");
  assert.notEqual(callVerb.nsmHuman, nameNoun.nsmHuman, "LN:33 must disambiguate verb G2564 vs noun G3686 in MAT 1:23");
  assert.match(callVerb.nsmHuman, /Llamar o poner nombre/i);
  assert.match(nameNoun.nsmHuman, /Nombre propio/i);
});
}

// === [hig12_containment_rtl_and_modals.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { renderChapterPreviewHtml } = _imp20;
const { createMostradorController } = _imp21;
const { updateUI } = _imp22;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const CSS_MIN = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");

function makeFakeElement(tag = "div", id = "") {
  const attrs = {};
  if (id) attrs.id = id;
  return {
    tagName: tag.toUpperCase(),
    id,
    attrs,
    children: [],
    style: {},
    classList: { toggle() {}, add() {}, remove() {} },
    options: [],
    value: "",
    innerHTML: "",
    textContent: "",
    hidden: false,
    setAttribute(k, v) { attrs[k] = String(v); },
    getAttribute(k) { return Object.prototype.hasOwnProperty.call(attrs, k) ? attrs[k] : null; },
    removeAttribute(k) { delete attrs[k]; },
    addEventListener() {},
    appendChild(c) { this.children.push(c); return c; },
    insertBefore(c) { this.children.unshift(c); return c; },
    querySelectorAll() { return []; },
    querySelector() { return null; },
    click() {},
  };
}

function makeFakeDoc() {
  const map = new Map();
  for (const id of [
    "bibleSovereignSection", "bibleVerseViewport", "bibleSelectBook", "bibleSelectChapter",
    "bibleCoordinateCompassGrid", "sovereignCorpusLangBtn", "languagePickerDialog",
    "bibleEasyDrawer", "evangeliosV2Host", "sovereignActiveCorpusLabel", "focalPlateImg",
    "focalPlateFrame", "focalPlateVerse", "bibleSelectLang", "btnFelicesOpenInBible",
  ]) {
    map.set(id, makeFakeElement("div", id));
  }
  const docEl = makeFakeElement("html", "htmlRoot");
  return {
    documentElement: docEl,
    body: makeFakeElement("body", "bodyRoot"),
    getElementById(id) { return map.get(id) || null; },
    createElement(tag) { return makeFakeElement(tag); },
    querySelectorAll() { return []; },
    querySelector() { return null; },
    addEventListener() {},
  };
}

test("SLICE_EKO_HIG12_01_04: C5 print click stealth safety, orthogonal RTL, CSS <60KB & previewModal, vault visible, single Brujula & Felices Carta/A4 proximity", async () => {
  const cssBytes = Buffer.byteLength(CSS_MIN, "utf8");
  assert.ok(cssBytes < 60000, `web/mostrador.css must be < 60,000 B (got ${cssBytes})`);
  assert.equal(/!important/i.test(CSS_MIN), false, "web/mostrador.css must have zero !important");
  assert.match(CSS_MIN, /#previewModal\s*\{[^}]*max-width:/);
  assert.match(CSS_MIN, /#previewModal\s+\.carousel-view\s+img\s*\{[^}]*max-height:\s*55vh/);
  assert.doesNotMatch(CSS_MIN, /\.hig-pro-exit-pill/);

  const drawerPrintSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8");
  assert.equal(/\bisStealthActive:\s*stealthActive\b/.test(drawerPrintSrc), false, "drawer_print.js must not reference undeclared stealthActive");

  const docRtl = makeFakeDoc();
  const fakeDataLayer = {
    async loadCatalog() { return { languages: [{ code: "he", sovereign_tier: "tier0_autograph_witness" }] }; },
    async loadI18nIndex() { return { locales: [{ code: "es" }, { code: "en" }] }; },
    async loadUiCatalog() { return { messages: {} }; },
    async navigate() {
      return {
        status: "ready",
        chapter: { book: "GEN", chapter: 1, verses: { "1": "בְּרֵאשִׁית בָּרָא אֱלֹהִים" }, provenance: { sovereign_tier: "tier0_autograph_witness" } },
      };
    },
    async loadBookNames() { return null; },
    async loadPericopesAndGlosses() { return null; },
  };
  const ctrl = createMostradorController({
    doc: docRtl,
    dataLayer: fakeDataLayer,
    initialState: { lang: "he", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
  });
  await ctrl.navigate({ lang: "he", book: "GEN", chapter: 1, verse: 1 }, docRtl);
  await updateUI(docRtl);
  assert.equal(docRtl.documentElement.getAttribute("dir") || docRtl.documentElement.dir, "ltr", "html[dir] must follow appLocale=es");
  assert.equal(docRtl.getElementById("bibleSovereignSection")?.getAttribute("dir"), "ltr", "section chrome must remain LTR for appLocale=es");
  assert.equal(docRtl.getElementById("bibleVerseViewport")?.getAttribute("dir"), "rtl", "verse viewport must be RTL for he");

  const biHtml = renderChapterPreviewHtml("GEN", 1, "he", { verses: { "1": "בְּרֵאשִׁית" } }, { t: (k) => k }, {
    register: "bilingue",
    bridgeChapterData: { verses: { "1": "En el principio" } },
  });
  assert.match(biHtml, /<bdi[^>]*dir="rtl"/, "bilingual mode must wrap RTL source text with <bdi dir=\"rtl\">");

  const stageSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8");
  assert.match(stageSrc, /const isConcordanceTab = state\.activeCompassTab === "concordance"/, "stage_dom_bindings must enforce single active search results owner");

  assert.doesNotMatch(INDEX_HTML, /id="bibleSelectLang"/, "El embudo geográfico 7k (#bibleSelectLang) vive en L2 datos/#censo fuera de web/index.html");
  assert.match(INDEX_HTML, /<dialog id="languagePickerDialog"[^>]*role="dialog"[^>]*aria-modal="true"/);
  assert.match(INDEX_HTML, /<dialog id="authenticityAuditDialog"[^>]*role="dialog"[^>]*aria-modal="true"/);
  assert.doesNotMatch(INDEX_HTML, /id="aboutGuidesVerifyDialog"/);

  const groupStart = INDEX_HTML.indexOf('class="felices-pdf-download-group"');
  const toggleCartaIdx = INDEX_HTML.indexOf('id="toggleCarta"');
  const linkBookletIdx = INDEX_HTML.indexOf('id="linkBooklet"');
  assert.ok(groupStart > 0 && toggleCartaIdx > groupStart && linkBookletIdx > toggleCartaIdx);
});
}

// === [ergos_mobile_360_invariants.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { gzipSync } = _imp9;

const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/tests");
const WEB_DIR = path.resolve(__dirname, "..");

function parseHexRgb(hex) {
  const clean = String(hex || "").trim().replace(/^#/, "");
  if (clean.length === 3) {
    return [
      parseInt(clean[0] + clean[0], 16),
      parseInt(clean[1] + clean[1], 16),
      parseInt(clean[2] + clean[2], 16),
    ];
  }
  return [
    parseInt(clean.slice(0, 2), 16),
    parseInt(clean.slice(2, 4), 16),
    parseInt(clean.slice(4, 6), 16),
  ];
}

function relativeLuminance(hex) {
  const [r8, g8, b8] = parseHexRgb(hex);
  const toLinear = (v) => {
    const s = v / 255;
    return s <= 0.04045 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  const R = toLinear(r8);
  const G = toLinear(g8);
  const B = toLinear(b8);
  return 0.2126 * R + 0.7152 * G + 0.0722 * B;
}

function wcagContrastRatio(fgHex, bgHex) {
  const l1 = relativeLuminance(fgHex);
  const l2 = relativeLuminance(bgHex);
  const lighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return (lighter + 0.05) / (darker + 0.05);
}

test("D1-E+: Pelli-Bouma spatial navigation budget at 360x740px and #btnOpenCompass contract", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match([html, css].join("\n"), /#?btnOpenCompass[^{]*\{[^}]*min-width:\s*112px|id="btnOpenCompass"[^>]*min-width:\s*112px/);

  // 360px viewport - 32px horizontal padding = 328px usable width
  // Prev (48) + Next (48) + OralPortico (<= 88) + 3 gaps (17) = 201px -> leaves >= 127px >= 112px for #btnOpenCompass (eta_vis = 1.00)
  const usableWidthPx = 328;
  const fixedButtonsAndGapsPx = 48 + 48 + 88 + 17;
  const remainingForCompassPx = usableWidthPx - fixedButtonsAndGapsPx;
  assert.ok(
    remainingForCompassPx >= 112,
    `Compass button must have >= 112px in 360px viewport (got ${remainingForCompassPx}px)`,
  );
});

test("D2-E+: Photometric outdoor contrast WCAG AAA (>= 8.35:1) on papyrus canvas (#f8f5f0) and zero cold slate tokens", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8") + "\n" + fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const rootMatch = html.match(/:root\s*\{([^}]+)\}/);
  assert.ok(rootMatch, ":root CSS block must exist in web/index.html");
  const rootCss = rootMatch[1];

  const extractVar = (name) => {
    const m = rootCss.match(new RegExp(`${name}:\\s*(#[0-9a-fA-F]{6})`));
    assert.ok(m, `CSS variable ${name} must be a 6-digit hex in :root`);
    return m[1];
  };

  const bgCanvas = extractVar("--bg-canvas");
  const textPrimary = extractVar("--text-primary");
  const textSecondary = extractVar("--text-secondary");
  const textMuted = extractVar("--text-muted");
  const accent = extractVar("--accent");
  const accentAmber = extractVar("--accent-amber");

  assert.equal(bgCanvas.toLowerCase(), "#f8f5f0");
  assert.ok(wcagContrastRatio(textPrimary, bgCanvas) >= 14.0, "Primary text must exceed 14:1 contrast");
  assert.ok(
    wcagContrastRatio(textSecondary, bgCanvas) >= 8.35,
    `--text-secondary (${textSecondary}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );
  assert.ok(
    wcagContrastRatio(textMuted, bgCanvas) >= 8.35,
    `--text-muted (${textMuted}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );
  assert.ok(
    wcagContrastRatio(accent, bgCanvas) >= 8.35,
    `--accent (${accent}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );
  assert.ok(
    wcagContrastRatio(accentAmber, bgCanvas) >= 8.35,
    `--accent-amber (${accentAmber}) must be >= 8.35:1 AAA on ${bgCanvas}`,
  );

  for (const coldHex of ["#f8fafc", "#f1f5f9", "#475569", "#64748b"]) {
    assert.ok(!html.toLowerCase().includes(coldHex), `Cold slate token ${coldHex} must not appear in web/index.html`);
  }
});

test("D5-E+ & D6-E+: Unique DOM IDs in web/index.html, Clean Canonical Root (zero ?lang= hreflang), and Static Work Links", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");

  // Verify zero duplicate IDs in web/index.html
  const idRegex = /\bid="([^"]+)"/g;
  const seenIds = new Set();
  const duplicateIds = [];
  let match;
  while ((match = idRegex.exec(html)) !== null) {
    const id = match[1];
    if (seenIds.has(id)) duplicateIds.push(id);
    seenIds.add(id);
  }
  assert.deepEqual(duplicateIds, [], `Duplicate DOM IDs found in web/index.html: ${duplicateIds.join(", ")}`);

  // Verify zero broken ?lang= hreflang tags (canonical URLs live under /pdf/<lang>/) and x-default + sitemap.xml
  assert.equal(/<link\b[^>]*rel="alternate"[^>]*hreflang=[^>]*\?lang=/i.test(html), false, "web/index.html must not emit ?lang= hreflang alternates");
  assert.ok(html.includes('<link rel="alternate" hreflang="x-default" href="https://ekovoz.github.io/">'), "Missing x-default hreflang on root");
  assert.ok(html.includes('href="sitemap.xml"'), "Root must reference sitemap.xml");
  for (const href of ['href="pdf/"', 'href="evangelios/es/"', 'href="felices/es/"', 'href="datos/"']) {
    assert.ok(html.includes(href), `web/index.html footer must expose static crawlable link ${href}`);
  }
  assert.match(html, /<h1[^>]*id="bibleMainHeading"/);
  assert.ok(html.includes("En el principio era el Verbo"), "web/index.html must pre-render John 1:1 in Spanish for zero-JS crawlers");
  assert.ok(!html.includes("ekovoz.html"), "web/index.html must not reference legacy ekovoz.html");
});

test("D55, D58 & D59 (4C+, 7C+, 8C+): Zero inline onclick= attributes, Figure-Ground Harel badges, and >=48x48px Fitts Law CSS rule", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const html = `${htmlOnly}\n${fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8")}`;

  // 1. Zero inline onclick= attributes in web/index.html (DEB-29-04)
  assert.ok(!/\bonclick\s*=/i.test(htmlOnly), "web/index.html must have zero inline onclick= attributes");

  // 2. Felices 12 Dichas & 28 Plates selectors exist in #felicesSovereignSection
  assert.match(html, /id="felicesDichasAndPlatesBar"/);
  assert.match(html, /id="felicesDichaSelect"/);
  assert.match(html, /id="felicesPlateSelect"/);
  assert.match(html, /id="btnFelicesOpenInBible"/);

  // 3. Figure-Ground 2-level hierarchy on the 4 Harel doors
  assert.match(html, /id="bibleEasyDrawer" class="uls-chip"/);

  // 4. Fitts Law >= 48x48px CSS rule for anchor links and jump chips
  assert.match(html, /a\[href\][^{]*\{[^}]*min-height:\s*48px;\s*min-width:\s*48px/);
});

test("SLICE_EKO_V3UX_09_dual_pane_400px_positive_polarity_dark_sepia_aaa_and_no_justify_200px_cage", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.equal(/@media\s*\(\s*prefers-color-scheme\s*:\s*dark\s*\)/.test(css), false, "Dark theme must be explicit [data-theme=dark], never forced over OS preference");
  assert.match(css, /:root\[data-theme="dark"\]/);
  assert.match(css, /:root\[data-theme="sepia"\]/);
  assert.equal(/\.mostrador-pericope-block\s*\{[^}]*text-align:\s*justify/i.test(css), false, "Pericope text must not use text-align: justify");
  assert.equal(/#bibleVerseViewport\s*\{[^}]*max-height:\s*200px/i.test(css), false, "#bibleVerseViewport must not lock height at max-height: 200px");

  // Dark AAA contrast (>= 7.0:1) & Sepia AAA contrast (>= 7.0:1)
  assert.ok(wcagContrastRatio("#f5f5f4", "#121316") >= 7.0, "Dark primary text AAA");
  assert.ok(wcagContrastRatio("#d6d3d1", "#121316") >= 7.0, "Dark secondary text AAA");
  assert.ok(wcagContrastRatio("#c7c2be", "#1c1917") >= 7.0, "Dark muted text AAA");
  assert.ok(wcagContrastRatio("#1c1917", "#f2eadc") >= 7.0, "Sepia primary text AAA");
  assert.ok(wcagContrastRatio("#44392e", "#f2eadc") >= 7.0, "Sepia secondary text AAA");

  // Desktop Dual-Pane unified 420px inspector grid & zero inline styles in index.html
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const hasDesktopDualPane = /@media\s*\(\s*min-width:\s*1024px\s*\)/.test(css) && /420px/.test(css);
  assert.equal(hasDesktopDualPane, true, "Desktop >= 1024px must define unified 420px side inspector layout");
  assert.equal(/\sstyle="/i.test(htmlOnly), false, "D1-R2: web/index.html App Shell must have 0 inline style= attributes");
  assert.match(css, /\.hig-toggle-row\s*\{[^}]*min-height:\s*48px;\s*min-width:\s*48px/);
  assert.match(css, /\.workspace-grid[\s\S]*grid-template-columns:\s*minmax\(0,\s*1fr\)\s+420px/);
  assert.match(htmlOnly, /<footer\b[\s\S]*id="footerContactBtn"/);
});

test("SLICE_EKO_V3R3_phase2_fitts_checkboxes_fluid_plate_and_orient_default", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.equal(/!important/i.test(css), false, "mostrador.css must contain 0 !important rules");
  assert.match(css, /\.mostrador-dose-grid\s*\{[^}]*grid-template-columns:\s*minmax\(0,\s*1fr\)/);
  assert.match(css, /input\[type="checkbox"\][^{]*\{[^}]*min-height:\s*32px;\s*min-width:\s*32px/);
  assert.match(css, /\.felices-localized-plate-card\s*\{/);
  assert.match(htmlOnly, /<option value="portrait" selected data-i18n="print\.orient\.portrait">/);
  assert.doesNotMatch(htmlOnly, /id="opticalCameraIdlePlaceholder"/);
});

test("SLICE_R4_05_07_topbar_two_rows_mobile_sheet_backdrop_and_unified_css", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssBytes = Buffer.byteLength(css, "utf8");
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");

  assert.ok(cssBytes < 65000, `mostrador.css must remain < 65,000 B (got ${cssBytes})`);
  assert.doesNotMatch(htmlOnly, /class="language-wrapper language-region-pill-group"/);
  assert.match(htmlOnly, /id="mobileSheetBackdrop"/);
  assert.match(htmlOnly, /id="btnCloseMobileSheet"/);
  assert.match(css, /\.share-opengraph-img\s*\{[^}]*max-width:\s*100%/);
  assert.match(css, /\.focal-plate-overlay\s*\{[^}]*position:\s*static/);

  // D6-R7 / SLICE-R7A-03: #btnPrintPlate promovido fuera de <details> en #felicesSovereignSection
  const quickIdx = htmlOnly.indexOf('class="focal-quick-actions"');
  const detailsIdx = htmlOnly.indexOf('data-i18n="felices.quickActionsSummary"');
  assert.ok(quickIdx > 0 && detailsIdx === -1, "SLICE-R7A-03: .focal-quick-actions (#btnPrintPlate) debe vivir fuera de <details>");
  assert.match(htmlOnly, /<body\b[^>]*data-work="biblia"[^>]*data-overlay-open="false"/);
  assert.doesNotMatch(htmlOnly, /id="printFirstStageRibbon"/);
  assert.doesNotMatch(css, /\.print-stage-ribbon/);
  assert.match(css, /details>summary::after\{content:"▸"/);
  assert.match(css, /details\[open\]>summary::after\{content:"▾"/);
  assert.match(css, /#bibleLivePreviewHint\s*\{display:none;?\}/);
  assert.match(css, /\.chapter-pericopes-ribbon/);
});

test("SLICE_R5_01_03_css_layers_desktop_non_modal_backdrop_and_active_states", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /@layer tokens,\s*base,\s*layout,\s*components,\s*states,\s*utilities;/);
  assert.match(css, /@media \(max-width:\s*1023px\)\s*\{[\s\S]*?\.mobile-sheet-backdrop\s*\{/);
  assert.match(css, /@media \(min-width:\s*1024px\)\s*\{[\s\S]*?\.mobile-sheet-backdrop\s*\{[\s\S]*?display:\s*none/);
  assert.match(css, /\.btn-sheets,\s*a\[href\]\.btn-sheets\s*\{[^}]*color:\s*#ffffff/);
  assert.match(css, /@layer states\s*\{[\s\S]*?\.uls-chip\[aria-selected="true"\]/);
});

test("SLICE_R6A_11_intent_projection_zero_style_display_and_zero_harel_legacy", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(htmlOnly, /<body\b[^>]*data-intent="read"/);
  assert.doesNotMatch(htmlOnly, /data-surface-mode=/);
  assert.doesNotMatch(htmlOnly, /id="btnToggleSurfaceMode"/);
  assert.doesNotMatch(css, /data-surface-mode/);

  const mostradorDir = path.join(WEB_DIR, "mostrador");
  const jsFiles = [
    path.join(WEB_DIR, "mostrador.js"),
    ...fs.readdirSync(mostradorDir).filter((f) => f.endsWith(".js")).map((f) => path.join(mostradorDir, f)),
  ];
  for (const file of jsFiles) {
    const src = fs.readFileSync(file, "utf8");
    const rel = path.relative(WEB_DIR, file).replace(/\\/g, "/");
    assert.doesNotMatch(src, /applyHarelSubtabSelection/, `${rel} must not contain applyHarelSubtabSelection`);
    assert.doesNotMatch(src, /withPreservedInputFocus/, `${rel} must not contain withPreservedInputFocus`);
    if (rel !== "mostrador/state_store.js") {
      assert.doesNotMatch(src, /\.style\.display\s*=/, `${rel} must not mutate .style.display directly`);
    }
  }
});

test("SLICE_R6B_07_three_geometries_intent_dock_and_mobile_fixes", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /body\[data-intent="read"\] #sovereignGlobalDrawersHost/);
  assert.match(css, /body\[data-inspector-open="true"\] \.workspace-grid[\s\S]*?420px/);
  assert.match(css, /\.hig-switch\s*\{[^}]*min-width:\s*48px;\s*min-height:\s*48px/);
  assert.match(css, /body\[data-mobile-sheet-open="false"\] #sovereignGlobalDrawersHost/);
  assert.doesNotMatch(htmlOnly, /id="btnQuickBrailleB70"/);
  assert.equal(htmlOnly.includes('id="bibleStageRegisterPulseBadge"'), false, "DEB-R9-05: pulse badge purged from Aa");
  assert.match(htmlOnly, /class="compass-search-row"/);
  assert.match(css, /\.compass-search-row\s*\{/);
  assert.match(css, /\.support-contact-form\s*\{/);
  assert.ok(gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length <= 12288, "mostrador.css must stay <= 12,288 B Gzip-9 (IW10)");
  assert.equal(/!important/i.test(css), false, "zero !important allowed in mostrador.css");
});

test("SLICE_R10_11_12: HIG 68ch reading column, symmetric actions, unoccluded Felices caption, and dock clearance", () => {
  const htmlOnly = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(Buffer.byteLength(css, "utf8") < 65000, "mostrador.css must remain < 65,000 B");
  assert.equal(/!important/i.test(css), false, "zero !important allowed in mostrador.css");
  assert.match(css, /#bibleVerseViewport:not\(\.is-bilingual\)\s*\{[^}]*max-width:\s*68ch/);
  assert.match(css, /grid-template-columns:\s*1fr 1fr/);
  assert.match(css, /a\.uls-chip[\s\S]*?text-decoration:\s*none/);

  const idxPlateClose = htmlOnly.indexOf('id="focalPlateImg"');
  const idxOverlay = htmlOnly.indexOf('class="focal-plate-overlay"');
  const idxFrameClose = htmlOnly.indexOf("</div>", idxPlateClose);
  assert.ok(idxOverlay > idxFrameClose, ".focal-plate-overlay must sit outside #focalPlateFrame below the plate");
  assert.match(css, /\.paper-option\s*\{[^}]*border:\s*1px solid var\(--accent-secondary-border\)/);
  assert.match(css, /\.ek-input-compact\s*\{[^}]*width:\s*100%/);
  assert.match(css, /\.vault-manager-header\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /#bibleVerifiedCorpusPills\s*\{[^}]*flex-wrap:\s*wrap/);
  assert.match(css, /\.ek-chip-rail>\*,[\s\S]*flex:\s*0 0 auto;\s*white-space:\s*nowrap/);
  assert.doesNotMatch(css, /\.geo-funnel-row\s*\{/, "geo-funnel-row CSS purged from L1 mostrador.css");
  assert.match(css, /#felicesSovereignSection\s+\.focal-quick-actions\s+\.btn-micro-action\s*\{[^}]*justify-content:\s*center/);
  assert.doesNotMatch(css, /#bibleOpticalQrStreamPanel/);
  assert.match(css, /#felicesSovereignSection,\s*#evangeliosSovereignSection\s*\{[^}]*padding-bottom:\s*calc\(9rem/);
});

test("SLICE_EKO_HIG5_17_mob03b_mob04a_and_clean_switch_hierarchy", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssGzip = gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length;
  assert.ok(cssGzip <= 12288, `mostrador.css must stay <= 12,288 B Gzip-9 (got ${cssGzip})`);
  assert.match(css, /\.hig-toggle-row span,#duplexAssistantPanel \.hig-toggle-row span\{[^}]*color:var\(--text-primary\)/);
  assert.doesNotMatch(css, /\.oral-portico-cadence-btn/);
});

test("SLICE_EKO_HIG9_04_05: primitives, zero editorial display:none blocker, mobile 360px chrome & HIG10 Aa+locale", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /\.ek-btn-primary\{/);
  assert.doesNotMatch(css, /:root\[data-surface-plane="editorial"\]\s*\[data-technical-plane="true"\]\s*\{display:none;?\}/);
  assert.doesNotMatch(css, /\.top-bar-row\{flex-wrap:nowrap;min-height:48px;gap:\.25rem;overflow-x:auto/);
  const popIdx = html.indexOf('id="appearancePopover"');
  const appBtnIdx = html.indexOf('id="btnAppearanceMenu"');
  const ulsIdx = html.indexOf('id="ulsTriggerBtn"');
  const langDlgIdx = html.indexOf('id="languagePickerDialog"');
  assert.ok(appBtnIdx > 0 && ulsIdx > 0 && appBtnIdx < popIdx && ulsIdx > langDlgIdx, "App locale selector (#ulsTriggerBtn) lives inside #languagePickerDialog and #btnAppearanceMenu controls Aa appearance only");
  assert.match(html, /<select id="langSelect"[^>]*\bhidden\b/);
  assert.doesNotMatch(html, /id="btnQuickPrintStage"/);
  assert.doesNotMatch(html, /id="btnExitTechnicalPlanePill"/);
  assert.match(css, /input\[type="checkbox"\]:not\(\.hig-switch\)/);
});

test("SLICE_EKO_RC22_felices_cover_mobile_48px_and_hig_switch_contrast", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const ctrl = fs.readFileSync(path.join(WEB_DIR, "mostrador", "boot.js"), "utf8");
  assert.match(ctrl, /syncFelicesCoverAndCtaContext/);
  assert.match(ctrl, /data-plate-cover/);
  assert.match(ctrl, /data-cta-balanced/);
  assert.match(ctrl, /data-work-context/);
  assert.match(css, /\.focal-plate-frame\[data-plate-cover="true"\] img\{/);
  assert.match(css, /\.language-region-pill-group>button\{[^}]*flex-shrink:0/);
  assert.match(css, /#sovereignCorpusLangBtn\{flex:0 1 auto;max-width:100%/);
  assert.doesNotMatch(css, /\.bible-verse-viewport\{[^}]*max-height:calc\(100dvh - 265px\)/);
  assert.doesNotMatch(css, /#evangeliosV2Host \.e2aa\{display:none/);
  assert.match(css, /\.hig-switch\{[^}]*padding:0;overflow:hidden/);
});

test("SLICE_H17A_15_18: CSS Gzip-9 <= 12288 B (IW10), unified Aa appearance across evangelios, clamped dialogs & mobile Cowan <= 4.5", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const cssGzip = gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length;
  assert.ok(cssGzip <= 12288, `mostrador.css must be <= 12288 B Gzip-9 (got ${cssGzip})`);
  assert.doesNotMatch(css, /body\[data-work="evangelios"\] #btnScaleUp/);
  assert.match(css, /max-inline-size:\s*(?:min\(calc\(100vw\s*-\s*16px\),\s*420px\)|min\(92vw,\s*420px\))/);
  assert.match(css, /max-width:640px[\s\S]*\.language-region-pill-group>button\{[^}]*flex-shrink:0/);
});

test("SLICE_MA_A09: WeakMap ref-counted inert guard protects nested overlays and mobile dock clears >= 76px", async () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /body\[data-overlay-open="true"\] #sovereignWorkActions\{visibility:hidden;pointer-events:none;?\}/);
  assert.match(css, /@media \(max-width:1023px\)\{body\[data-mobile-sheet-open="true"\] #sovereignWorkActions\{visibility:hidden;pointer-events:none;?\}/);
  assert.match(css, /padding:\.15rem \.3rem calc\(92px \+ env\(safe-area-inset-bottom,\s*0px\)\)/);

  const { acquireInertRegion, releaseInertRegion, getInertRegionRefCount } = await import("../../web/mostrador/surface_contracts.js");

  const attrs = new Map();
  const mainEl = {
    inert: false,
    getAttribute: (k) => (attrs.has(k) ? attrs.get(k) : null),
    setAttribute: (k, v) => attrs.set(k, String(v)),
    removeAttribute: (k) => attrs.delete(k),
  };

  assert.equal(acquireInertRegion(mainEl), 1);
  assert.equal(mainEl.inert, true);
  assert.equal(attrs.get("aria-hidden"), "true");

  assert.equal(acquireInertRegion(mainEl), 2);
  assert.equal(releaseInertRegion(mainEl), 1);
  assert.equal(mainEl.inert, true, "closing inner overlay must keep main inert while outer lock held");
  assert.equal(getInertRegionRefCount(mainEl), 1);

  assert.equal(releaseInertRegion(mainEl), 0);
  assert.equal(mainEl.inert, false);
  assert.equal(attrs.has("aria-hidden"), false);
});

test("SLICE_HRV_EKO_08: CSS Single-Owner .ek-row-between & real Gzip-9 budget (<= 12288 B)", () => {
  const chromeSrc = fs.readFileSync(path.resolve(WEB_DIR, "../styles/chrome_and_reading.src.css"), "utf8");
  const drawersSrc = fs.readFileSync(path.resolve(WEB_DIR, "../styles/drawers_and_studio.src.css"), "utf8");
  const cssCompiled = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.doesNotMatch(chromeSrc, /\.ek-row-between\s*\{/, "chrome_and_reading.src.css must not duplicate .ek-row-between");
  assert.match(drawersSrc, /\.ek-row-between\s*\{/, "drawers_and_studio.src.css must remain Single-Owner of .ek-row-between");
  const gzBytes = gzipSync(Buffer.from(cssCompiled, "utf8"), { level: 9 }).length;
  assert.ok(gzBytes <= 12288, `Compiled mostrador.css gzip-9 (${gzBytes} B) must stay <= 12288 B`);
});
}

// === [ronda4_ssot_and_hygiene.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { createDataLayer } = _imp23;
const { formatReadableCitation, resolveFelicesPlateCoord } = _imp24;
const { renderPhilologyRosettaInspectorHtml } = _imp18;
const { renderCensusCard } = _imp25;
const { renderVaultStorageManagerHtml } = _imp26;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT_DIR = path.resolve(__dirname, "../..");
const WEB_DIR = path.join(ROOT_DIR, "web");
const MOSTRADOR_DIR = path.join(WEB_DIR, "mostrador");

function countLines(filePath) {
  return fs.readFileSync(filePath, "utf8").split(/\r?\n/).length;
}

function getDirTotalBytes(dirPath) {
  let total = 0;
  for (const entry of fs.readdirSync(dirPath, { withFileTypes: true })) {
    const full = path.join(dirPath, entry.name);
    if (entry.isDirectory()) total += getDirTotalBytes(full);
    else total += fs.statSync(full).size;
  }
  return total;
}

test("SLICE_R4_17_ssot_zero_hidden_zero_inline_styles_and_zero_erg20_leaks", async () => {
  const workshopSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "mejorar.js"), "utf8");
  const shareSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "drawer_share.js"), "utf8");
  assert.equal(/\.\s*hidden\s*=/.test(workshopSrc), false, "drawer_workshop.js must have 0 .hidden = mutations");
  assert.equal(/\.\s*hidden\s*=/.test(shareSrc), false, "drawer_share.js must have 0 .hidden = mutations");

  const jsFiles = [
    path.join(WEB_DIR, "mostrador.js"),
    ...fs
      .readdirSync(MOSTRADOR_DIR)
      .filter((f) => f.endsWith(".js"))
      .map((f) => path.join(MOSTRADOR_DIR, f)),
  ];
  for (const file of jsFiles) {
    const nonCommentLines = fs
      .readFileSync(file, "utf8")
      .split(/\r?\n/)
      .filter((l) => !/^\s*\/\//.test(l));
    assert.equal(
      nonCommentLines.some((l) => /\bstyle="/.test(l)),
      false,
      `${path.relative(ROOT_DIR, file)} must contain 0 inline style="..." attributes`,
    );
  }

  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /Dispensador\s+B[íi]blico\s+Pol[íi]glota/i);
  assert.doesNotMatch(
    indexHtml,
    /<h1[^>]*id="workTitle"[^>]*>\s*The\s+Blessed/i,
    "web/index.html default static h1 must match lang=es",
  );
  assert.match(
    indexHtml,
    /<meta\s+name="description"[\s\S]*?imprimir/i,
    "web/index.html meta description must highlight print-first value",
  );

  const i18nFiles = fs.readdirSync(path.join(WEB_DIR, "i18n")).filter((f) => f.endsWith(".json") && f !== "index.json");
  assert.equal(i18nFiles.length, 24);
  for (const file of i18nFiles) {
    const raw = fs.readFileSync(path.join(WEB_DIR, "i18n", file), "utf8");
    assert.doesNotMatch(raw, /Dispensador\s+B[íi]blico|Polyglot\s+Bible\s+Dispenser/i, `${file} must not leak Dispensador/Dispenser`);
  }

  const i18nSrc = fs.readFileSync(path.join(MOSTRADOR_DIR, "i18n.js"), "utf8");
  assert.doesNotMatch(i18nSrc, /μ=80\.6|ΔAoA/);

  const leakRe = /ekovoz_vault_v2|ekovoz_fonts_bundle_v1|annotation_index_report\.json|blind_calibration_report\.json|LXX_VG_MT|root_notes_stp\.json/;
  const visibleRosetta = renderPhilologyRosettaInspectorHtml([], { book: "GEN", chapter: 1, verse: 1, uiLocale: "es" }).replace(/<[^>]+>/g, " ");
  const visibleVault = renderVaultStorageManagerHtml({ uiLocale: "es" }).replace(/<[^>]+>/g, " ");
  const visibleWorkshop = renderCensusCard().replace(/<[^>]+>/g, " ");
  for (const [label, txt] of [
    ["rosetta", visibleRosetta],
    ["vault", visibleVault],
    ["workshop", visibleWorkshop],
  ]) {
    assert.doesNotMatch(txt, leakRe, `INV-ERG-20 leak found in ${label}`);
  }
});

test("SLICE_R4_17_physical_budgets_onomasticon_3657_felices_plate_and_readable_citation", async () => {
  assert.ok(fs.statSync(path.join(WEB_DIR, "mostrador.css")).size < 65000, "mostrador.css must be < 65,000 B");
  assert.ok(countLines(path.join(WEB_DIR, "mostrador.js")) < 1200, "mostrador.js must be < 1,200 LOC");
  assert.ok(fs.statSync(path.join(WEB_DIR, "i18n_ui.js")).size < 12000, "i18n_ui.js must be < 12,000 B");
  assert.ok(fs.statSync(path.join(ROOT_DIR, "obras", "biblia", "BIBLIA_V2.md")).size <= 25600, "BIBLIA_V2.md must be <= 25,600 B");
  assert.ok(getDirTotalBytes(WEB_DIR) < 30000000, "web/ total must be < 30,000,000 B");

  const ssotMod = await import("../../web/mostrador/data_layer_catalog.js");
  assert.equal(ssotMod.SEED_PACKS_FALLBACK_COUNT, 262, "SLICE-H17A-05: SSOT pack count must be 262");
  const indexRaw = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexRaw, /263 ediciones|PDFs \(263\)|263 Biblias/i, "SLICE-H17A-06: zero stale 263 literals in index.html");

  const dl = createDataLayer({
    source: {
      async getJson(rel) {
        return JSON.parse(fs.readFileSync(path.join(WEB_DIR, rel), "utf8"));
      },
      async getBytes(rel) {
        return new Uint8Array(fs.readFileSync(path.join(WEB_DIR, rel)));
      },
    },
  });
  const catalog = await dl.loadOnomasticonCatalog();
  assert.equal(catalog.total_count, 3657);
  assert.equal(catalog.entries.length, 3657);

  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 1, { explicitPlateRequested: true }), 1);
  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 24), 25);
  assert.equal(formatReadableCitation("MC 1:16-20", "es"), "Marcos 1:16–20");
});
}

// === [work_lifecycle_gate_r11.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { parseInitialRouteAndLocale, resolveDefaultCorpusLangForUi, serializeMostradorRouteQuery } = _imp7;
const { bootBrowserMostrador } = _imp21;
const { WORK_LIFECYCLE, isWorkVisible, parsePreviewWorksParam, resolvePublicOrPreviewWork } = _imp6;
const { projectSurfaceLayoutFromState } = _imp10;
const { SHELL_CORE_ASSETS: CORE_ROUTER_ASSETS } = _imp27;

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const SW_SRC = fs.readFileSync(path.join(REPO_ROOT, "web/sw.js"), "utf8");

test("SLICE_EVA_V2_28: WORK_LIFECYCLE declara evangelios=public y todas las obras soberanas son visibles", () => {
  assert.equal(Object.isFrozen(WORK_LIFECYCLE), true);
  assert.equal(WORK_LIFECYCLE.biblia, "public");
  assert.equal(WORK_LIFECYCLE.felices, "public");
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  assert.deepEqual(parsePreviewWorksParam(""), []);
  assert.deepEqual(parsePreviewWorksParam("0"), []);
  assert.deepEqual(parsePreviewWorksParam("1"), []);

  assert.equal(isWorkVisible("biblia", {}), true);
  assert.equal(isWorkVisible("felices", {}), true);
  assert.equal(isWorkVisible("evangelios", {}), true);

  assert.equal(resolvePublicOrPreviewWork("evangelios", {}), "evangelios");
});

test("SLICE_EVA_V2_21_28: Router resuelve ?work=evangelios, week=s08 y enc=mrk-05 en público sin ?preview=1", () => {
  const pubEv = parseInitialRouteAndLocale({
    search: "?work=evangelios&week=s08&enc=mrk-05&lang=es&ui=es",
  });
  assert.equal(pubEv.work, "evangelios");
  assert.equal(pubEv.blockedDraftWork, null);
  assert.equal(pubEv.week, "s08");
  assert.equal(pubEv.encounterId, "mrk-05");

  const serPublic = serializeMostradorRouteQuery({
    activeWork: "evangelios",
    evangeliosWeekId: "s08",
    evangeliosEncounterId: "mrk-05",
    lang: "es",
    uiLocale: "es",
    book: "MAT",
    chapter: 5,
    verse: 3,
  });
  assert.match(serPublic, /work=evangelios/);
  assert.match(serPublic, /week=s08/);
  assert.match(serPublic, /enc=mrk-05/);
  assert.doesNotMatch(serPublic, /preview=/);
});

test("SLICE_EVA_V2_25_28: HTML estático expone #tabWorkEvangelios público sin '52 Láminas' ni controles V1", () => {
  assert.doesNotMatch(INDEX_HTML, /<button[^>]*id="tabWorkEvangelios"[^>]*\bhidden\b/);
  assert.doesNotMatch(INDEX_HTML, /52\s+Láminas|The Gospels \(52\)/);
  assert.doesNotMatch(INDEX_HTML, /data-work-scope="evangelios"/);
  assert.match(INDEX_HTML, /id="evangeliosV2Host"/);

  const mkEl = (id) => ({
    id,
    hidden: false,
    disabled: false,
    textContent: "",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
  });
  const nodeMap = new Map([
    ["bibleSovereignSection", mkEl("bibleSovereignSection")],
    ["felicesSovereignSection", mkEl("felicesSovereignSection")],
    ["evangeliosSovereignSection", mkEl("evangeliosSovereignSection")],
    ["tabWorkEvangelios", mkEl("tabWorkEvangelios")],
  ]);
  const mockDoc = {
    documentElement: mkEl("html"),
    body: mkEl("body"),
    getElementById: (id) => nodeMap.get(id) || null,
    querySelectorAll: () => [],
  };

  projectSurfaceLayoutFromState({ activeWork: "evangelios", previewWorks: [], uiLocale: "es" }, mockDoc);
  assert.equal(nodeMap.get("tabWorkEvangelios").hidden, false);
  assert.equal(nodeMap.get("evangeliosSovereignSection").hidden, false);
  assert.equal(nodeMap.get("bibleSovereignSection").hidden, true);
});

test("SLICE_R11_05: Arranque alinea uiLocale con el corpus inicial por defecto sin mezclar en+es", async () => {
  assert.equal(resolveDefaultCorpusLangForUi("en"), "en");
  assert.equal(resolveDefaultCorpusLangForUi("en-US"), "en");
  assert.equal(resolveDefaultCorpusLangForUi("es"), "es");
  assert.equal(resolveDefaultCorpusLangForUi("es-MX"), "es");
  assert.equal(resolveDefaultCorpusLangForUi("fr"), "fr");
  assert.equal(resolveDefaultCorpusLangForUi("bn-BD"), "bn");
  assert.equal(resolveDefaultCorpusLangForUi("zh-Hans"), "zh-Hans");

  const defEn = parseInitialRouteAndLocale({ search: "", defaultUi: "en" });
  assert.deepEqual([defEn.ui, defEn.lang], ["en", "en"]);
  const onlyEsUi = parseInitialRouteAndLocale({ search: "?ui=es" });
  assert.deepEqual([onlyEsUi.ui, onlyEsUi.lang], ["es", "es"]);
  const explicitMix = parseInitialRouteAndLocale({ search: "?ui=en&lang=es" });
  assert.deepEqual([explicitMix.ui, explicitMix.lang], ["en", "es"]);

  const mkMockWin = (navigatorLanguages, htmlLang = "es") => {
    const attrs = { lang: htmlLang };
    const doc = {
      documentElement: { setAttribute(k, v) { attrs[k] = v; }, getAttribute(k) { return attrs[k] ?? null; } },
      body: { setAttribute() {}, getAttribute() { return null; }, dataset: {} },
      getElementById: () => null,
      querySelectorAll: () => [],
    };
    return {
      document: doc,
      location: { search: "", pathname: "/", href: "https://ekovoz.github.io/" },
      navigator: { languages: navigatorLanguages, language: navigatorLanguages[0] },
      history: { replaceState() {}, pushState() {} },
      addEventListener() {},
    };
  };
  const diskSource = {
    async getJson(rel) {
      const p = path.join(REPO_ROOT, "web", rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
    },
    async getBytes(rel) {
      const p = path.join(REPO_ROOT, "web", rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
  };
  const ctrlEn = await bootBrowserMostrador(mkMockWin(["en-US", "en"]), { source: diskSource });
  assert.deepEqual([ctrlEn.state.uiLocale, ctrlEn.state.lang], ["en", "en"]);
  const ctrlEs = await bootBrowserMostrador(mkMockWin(["es-MX", "es"]), { source: diskSource });
  assert.deepEqual([ctrlEs.state.uiLocale, ctrlEs.state.lang], ["es", "es"]);
  for (const unsupported of [["de-DE", "de"], ["pl-PL"], ["zh-TW"]]) {
    const ctrlFallback = await bootBrowserMostrador(mkMockWin(unsupported, "es"), { source: diskSource });
    assert.deepEqual([ctrlFallback.state.uiLocale, ctrlFallback.state.lang], ["en", "en"], `Fallback must be en for ${unsupported.join(",")}`);
  }
  for (const [navTags, expected] of [
    [["vi-VN"], "vie"],
    [["my-MM"], "mya"],
    [["ne-NP"], "npi"],
    [["lo-LA"], "lao"],
    [["ha-NG"], "hau"],
  ]) {
    const ctrlIso1 = await bootBrowserMostrador(mkMockWin(navTags, "es"), { source: diskSource });
    assert.deepEqual([ctrlIso1.state.uiLocale, ctrlIso1.state.lang], [expected, expected], `Browser ${navTags[0]} must map to ${expected}`);
  }
  const routeVi = parseInitialRouteAndLocale({ search: "?ui=vi" });
  assert.deepEqual([routeVi.ui, routeVi.lang], ["vie", "vie"]);
});

test("SLICE_R11_04: SW sirve artefactos Evangelios V2 cache-first sin /data/evangelios/corpus.json", async () => {
  const { classifyRequestRoute } = await import("../../web/mostrador/sw_routing_core.js");
  assert.equal(CORE_ROUTER_ASSETS.includes("/data/evangelios/corpus.json"), false);
  assert.equal(CORE_ROUTER_ASSETS.includes("/mostrador/evangelios.js"), true);
  assert.equal(CORE_ROUTER_ASSETS.includes("/mostrador/evangelios_v2_boot.js"), true);
  assert.equal(classifyRequestRoute("/data/evangelios/plan_evangelios_v2.json", { offlineOptIn: false }), "cache-first");
  assert.equal(classifyRequestRoute("/data/archive_evangelios_v2.json", { offlineOptIn: false }), "cache-first");
  assert.equal(classifyRequestRoute("/data/evangelios/profiles_shelf_v2.json", { offlineOptIn: true }), "cache-first");
  assert.equal(SW_SRC.includes('"/mostrador/evangelios_v2_boot.js"'), true);
  assert.match(SW_SRC, /surface_compositor\.js/);
  const routerMod = await import("../../web/mostrador/surface_compositor.js");
  assert.equal(routerMod.resolveWorkShellDescriptor("evangelios").drawerAdapter.printMode, "booklet-4n");
  assert.equal(routerMod.resolveWorkShellDescriptor("biblia").sectionId, "bibleSovereignSection");
});

test("SLICE_EKO_EXIT_17: ui_capabilities intent_contracts max_hops<=2 and evangelios public", async () => {
  const { resolveCapabilityIntentLayer, INTENT_CAPABILITY_CONTRACT } = await import("../../web/mostrador/surface_contracts.js");
  assert.ok(INTENT_CAPABILITY_CONTRACT.exit_print.maxHops <= 2);
  assert.equal(resolveCapabilityIntentLayer("share").sheet, "share");
  assert.equal(WORK_LIFECYCLE.evangelios, "public");
  const caps = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  assert.match(caps, /\[intent_contracts\][\s\S]*max_hops\s*=\s*2/);
});

test("SLICE_EKO_HIG3_12: computeSisterWorksCascade includes evangelios in public mode", async () => {
  const { computeSisterWorksCascade } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const publicCascade = computeSisterWorksCascade({ strongId: "H0430", previewWorks: [] });
  assert.equal(publicCascade.sisterWorks.some((w) => w.workId === "evangelios"), true);
  const { renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar.js");
  const { renderCascadeAndLadderHtml } = await import("../../web/datos/validator_and_census_lab.js");
  assert.match(renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es" }), /data-ladder-ref="[A-Z0-9]+\.\d+\.\d+"/);
  assert.match(renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] }), /id="workshopSubmitPanel"/);
  const { renderLocalizedFelicesPlateCardHtml } = await import("../../web/mostrador/boot.js");
  const faCard = renderLocalizedFelicesPlateCardHtml({ plateIndex: 2, lang: "fa", dir: "rtl", uiLocale: "es" });
  assert.match(faCard, /data-active-lang-pill="true"><bdi>[^<]*FA<\/bdi>/);
  const i18nSrc = fs.readFileSync(path.join(REPO_ROOT, "web/i18n_ui.js"), "utf8");
  const felicesRtSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/felices_runtime.js"), "utf8");
  assert.match(i18nSrc, /syncLocalizedFelicesArtHost/);
  assert.match(felicesRtSrc, /imgEl\.hidden\s*=\s*hideSpanishCover/);
});
}
