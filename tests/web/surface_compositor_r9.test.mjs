import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const MOSTRADOR_CSS = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");

test("SLICE_R9_01: SURFACE_SLOT_MANIFEST and resolveActiveWorkDrawerContext cover all 12 subtabs and 3 works", async () => {
  const { SURFACE_SLOT_MANIFEST, resolveActiveWorkDrawerContext, syncStickyDrawerContextHeader } = await import(
    "../../web/mostrador/projection_contract.js"
  );
  const { enforceSubtractiveSlotOwnership } = await import("../../web/mostrador/surface_compositor.js");

  assert.equal(Object.keys(SURFACE_SLOT_MANIFEST).length, 10);
  assert.equal(SURFACE_SLOT_MANIFEST["print:doses"].primary, "mostradorDoseCards");
  assert.equal(SURFACE_SLOT_MANIFEST["field:audit"].primary, "externalAudit8LocksPanel");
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
  const { resolveWorkDrawerAdapter } = await import("../../web/mostrador/projection_contract.js");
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
  assert.ok(opens >= 3 && opens <= 6, "Expected flat <details> accordions in Study drawer");
  const detailsBlocks = [...studySlice.matchAll(/<details\b[\s\S]*?<\/details>/g)];
  for (const [block] of detailsBlocks) {
    assert.equal((block.match(/<details\b/g) || []).length, 1, "No nested <details> allowed (depth <= 2)");
  }
});

test("SLICE_R13_06: CHROME_DRAWER_PRIORITY unifica las 4 gavetas como primary conservando tabWorkEvangelios público", async () => {
  const { CHROME_DRAWER_PRIORITY, resolveDrawerChromePriority } = await import("../../web/mostrador/projection_contract.js");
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
  const { bindAuthenticitySheetIsolation, renderAuthenticityAndLicenseSheetHtml } = await import(
    "../../web/mostrador/authenticity_sheet.js"
  );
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
  const { bindSupportContactDialog } = await import("../../web/mostrador/authenticity_sheet.js");
  const provHtml = renderEditorialProvenanceCardHtml(null, "es", { includeBerneForm: false });
  assert.match(provHtml, /href="#autenticidad"/);
  assert.doesNotMatch(provHtml, /placeholder="Frase de autoría"/);
  const provFormHtml = renderEditorialProvenanceCardHtml(null, "es", { includeBerneForm: true });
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
  const { applyInitialSurfaceModeFromUrl, createSurfaceCompositor, projectSubtabGroupToDom } = await import(
    "../../web/mostrador/surface_compositor.js"
  );
  const { patchTextAndAttrs, patchStoreState } = await import("../../web/mostrador/dom_patch.js");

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
  assert.match(MOSTRADOR_CSS, /@media \(max-width:767px\)[\s\S]*#bibleLivePreviewHint\s*\{display:none;?\}/);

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

  const { formatAppearanceTriggerBadge, filterCorpusLanguageDrawerByWork } = await import(
    "../../web/mostrador/chrome_and_plane_bindings.js"
  );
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
  const { renderVaultStorageManagerHtml } = await import("../../web/mostrador/vault_manager_panel.js");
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
    ["shareOfflinePacksDetails", mkNode("shareOfflinePacksDetails", false)],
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
  assert.match(vaultHtml, /id="vaultMorePacksDetails"/);
  assert.match(vaultHtml, /data-vault-pack="matrix_tier0"/);
  assert.match(vaultHtml, /Bóveda sin conexión del dispositivo|Accesos e instaladores sin conexión/);

  const idxOgPanel = INDEX_HTML.indexOf('id="shareOpenGraphCardPanel"');
  const idxVaultHost = INDEX_HTML.indexOf('id="vaultStorageManagerHost"');
  assert.ok(idxOgPanel > 0 && idxVaultHost > idxOgPanel, "shareOpenGraphCardPanel must precede vaultStorageManagerHost");
  assert.match(INDEX_HTML, /id="btnShareQuine"/);

  const { mountShareOpenGraphSocialCardPanel } = await import("../../web/mostrador/social_and_photocopy_cards.js");
  const { resolveActiveWorkDrawerContext } = await import("../../web/mostrador/projection_contract.js");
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

  const { renderDuplexAssistantCardHtml } = await import("../../web/mostrador/print_work_and_photocopy.js");
  assert.doesNotMatch(INDEX_HTML, /class="braille-quick-group"/);
  assert.doesNotMatch(INDEX_HTML, /<option value="b70"/);
  const duplexCard = renderDuplexAssistantCardHtml({ slug: "02_2col_pastoral", duplex: true, foliation: {}, flipEdgeInfo: {}, isEn: false });
  assert.doesNotMatch(duplexCard, /braille-actions-row/);

  const { renderPhysicalPrintGuideHtml } = await import("../../web/mostrador/print_guide_and_progress.js");
  const guideHtml = renderPhysicalPrintGuideHtml("a4", "es");
  assert.match(guideHtml, /<li>1\. Elige papel: A4/);

  const { ensureDirectEditionsAndGrambankControls } = await import("../../web/mostrador/print_config_projector.js");
  const { bindImpositionAndLayoutButtons } = await import("../../web/mostrador/print_imposition_and_duplex_svg.js");
  const cfgHost = { appendChild() { } };
  const editionBar = { id: "direct14Plus2EditionBar", innerHTML: "", className: "", setAttribute() { } };
  ensureDirectEditionsAndGrambankControls({
    state: { uiLocale: "es", columns: 2, fontSizePt: 9.5, paperFormat: "a4", edition: "02_2col_pastoral" },
    getEl: (id) => (id === "bibleKindleConfigurator" ? cfgHost : id === "direct14Plus2EditionBar" ? editionBar : null),
    targetDoc: { createElement: () => editionBar, getElementById: () => null },
  });
  assert.match(editionBar.innerHTML, /<details id="direct14Plus2TechControls"/);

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
  const { transliteratePolytonicGreek, repairGreekTranslitIfCorrupt, extractVerseKeyWords } = await import("../../web/mostrador/study_verse_viewmodel.js");
  assert.equal(transliteratePolytonicGreek("τὸ"), "to");
  assert.equal(transliteratePolytonicGreek("φῶς"), "phōs");
  assert.equal(transliteratePolytonicGreek("ὁ"), "ho");
  assert.equal(repairGreekTranslitIfCorrupt("τὸ", "o"), "to");
  assert.equal(repairGreekTranslitIfCorrupt("φῶς", "phs"), "phōs");
  const extracted = extractVerseKeyWords([["5", "φῶς", "φῶς", "G5457", "N-NSN", "14.36", "light", "luz", "C1", "D", "P", "NSM", "R", 3, "phs"]], 5);
  assert.equal(extracted.keyWords[0]?.translit, "phōs");

  const {
    renderWorkshopReviewContextCardHtml,
    renderBeforeAfterDiffHtml,
    formatHumanReviewSummaryText,
    renderImproveDrawerHtml,
  } = await import("../../web/mostrador/mejorar_renderers.js");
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
  const { bindChromeAndPlaneEvents } = await import("../../web/mostrador/chrome_and_plane_bindings.js");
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
  const { sliceStudyWordsPage, renderStudyWordPagerHtml, bindStudyWordPagerEvents } = await import("../../web/mostrador/study_word_pager.js");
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
    ["bibleProgressiveSheetDoors", mkEl("bibleProgressiveSheetDoors")],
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
  assert.equal(domMap.get("bibleProgressiveSheetDoors").getAttribute("data-inert-by-sheet"), "true");
  assert.equal(mobileDoc.body.attrs["data-overlay-open"], "true");

  projectSurfaceLayoutFromState({ activeWork: "biblia", activeSheet: null, mobileSheetOpen: false, workspaceMode: "reader" }, mobileDoc);
  assert.equal(domMap.get("sovereignGlobalDrawersHost").getAttribute("role"), null);
  assert.equal(domMap.get("sovereignTopBar").inert, false);
  assert.equal(domMap.get("bibleProgressiveSheetDoors").getAttribute("data-inert-by-sheet"), null);

  const capsToml = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  const selMatches = Array.from(capsToml.matchAll(/^\s*selector\s*=\s*(?:"((?:[^"\\]|\\.)+)"|'([^']+)')/gm), (m) => m[1] || m[2]);
  assert.equal(new Set(selMatches).size, selMatches.length, "Zero duplicate selector collisions in web/ui_capabilities.toml");
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.match(indexHtml, /<dialog id="authenticityAuditDialog"/);
  assert.match(indexHtml, /id="linkOpenPdfPortalFooter"[^>]*href="pdf\/"/);
  const bindingsSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/chrome_and_plane_bindings.js"), "utf8");
  assert.match(bindingsSrc, /authenticityAuditDialog/);
});
