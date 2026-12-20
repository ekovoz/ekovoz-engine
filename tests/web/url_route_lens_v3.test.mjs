import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:test";
import * as _imp2 from "../../web/mostrador/state_store.js";
import * as _imp3 from "../../web/mostrador/boot.js";
import * as _imp4 from "node:fs";
import * as _imp5 from "node:path";
import * as _imp6 from "node:url";
import * as _imp7 from "../../web/mostrador/stage_dom_bindings.js";
import * as _imp8 from "../../scripts/dev_server.mjs";

// === [url_route_lens_v3.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const test = _imp1.default ?? _imp1;
const { WORK_LIFECYCLE, createEkovozStore, isRegisteredWorkId, setActiveWork } = _imp2;
const { FELICES_PLATE_TO_BIBLE_COORDINATE, intentToSheetId, normalizeRouteDose, normalizeRouteIntent, parseInitialRouteAndLocale, resolveDefaultCorpusLangForUi, serializeMostradorRouteQuery } = _imp3;

test("SLICE_V3HIG_01: url_route_lens parses intent, dose, bridge, profile, and preserves them symmetrically", () => {
  assert.equal(normalizeRouteIntent("improve"), "workshop");
  assert.equal(normalizeRouteIntent("workshop"), "workshop");
  assert.equal(normalizeRouteIntent("", "studio"), "study");
  assert.equal(normalizeRouteDose("2"), 2);
  assert.equal(normalizeRouteDose("dose3"), 3);
  assert.equal(normalizeRouteDose("invalid"), null);
  assert.equal(intentToSheetId("workshop"), "field");
  assert.equal(intentToSheetId("print"), "print");

  const route = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=es&lang=stp&intent=print&dose=2&bridge=fr&profile=06_bilingue_paralela&ref=ROM.1.16",
  });
  assert.equal(route.work, "biblia");
  assert.equal(route.lang, "stp");
  assert.equal(route.intent, "print");
  assert.equal(route.sheet, "print");
  assert.equal(route.dose, 2);
  assert.equal(route.bridge, "fr");
  assert.equal(route.profile, "06_bilingue_paralela");
  assert.equal(route.ref, "ROM.1.16");

  const roundTrip = serializeMostradorRouteQuery({
    activeWork: route.work,
    uiLocale: route.ui,
    lang: route.lang,
    ref: route.ref,
    activeIntent: route.intent,
    activeSheet: route.sheet,
    activeDose: route.dose,
    bridgeLang: route.bridge,
    edition: route.profile,
  });
  const reparsed = parseInitialRouteAndLocale({ search: roundTrip });
  assert.equal(reparsed.intent, "print");
  assert.equal(reparsed.sheet, "print");
  assert.equal(reparsed.dose, 2);
  assert.equal(reparsed.bridge, "fr");
  assert.equal(reparsed.profile, "06_bilingue_paralela");
});

test("SLICE_V3HIG_01_02: R11 draft gate remains enforced and WORK_REGISTRY drives setActiveWork", () => {
  assert.equal(resolveDefaultCorpusLangForUi("zh-Hans"), "zh-Hans");
  assert.equal(Object.keys(FELICES_PLATE_TO_BIBLE_COORDINATE).length, 27);
  assert.equal(isRegisteredWorkId("biblia"), true);
  assert.equal(isRegisteredWorkId("felices"), true);
  assert.equal(isRegisteredWorkId("evangelios"), true);
  assert.equal(isRegisteredWorkId("unknown_work"), false);
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  const publicRoute = parseInitialRouteAndLocale({ search: "?work=evangelios&week=s04" });
  assert.equal(publicRoute.work, "evangelios");
  assert.equal(publicRoute.blockedDraftWork, null);
  assert.equal(publicRoute.week, "s04");
  const unitRoute = parseInitialRouteAndLocale({ search: "?work=evangelios&lang=spa&unit=mrk-01" });
  assert.equal(unitRoute.work, "evangelios");
  assert.equal(unitRoute.encounterId, "mrk-01");

  const customLifecycle = Object.freeze({ ...WORK_LIFECYCLE, salterio: "public" });
  const store = createEkovozStore();
  assert.equal(setActiveWork(store, "felices", customLifecycle), "felices");
  assert.equal(setActiveWork(store, "salterio", customLifecycle), "salterio");
  assert.equal(setActiveWork(store, "nope", customLifecycle), "biblia");
});

test("SLICE_EKO_EXIT_23: 5 real-mission exit drills (persecution stealth, long-tail, tier1, photocopy, offline escape)", async () => {
  const { resolveSafeDownloadFilename } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { partitionLanguagesTier1AndLongTail } = await import("../../web/mostrador/lang_funnel.js");
  const { simulateKanungoSauvolaGeneration } = await import("../../web/datos/typography_lab.js");
  const { selectBimodalAirgapChannel } = await import("../../web/mostrador/drawer_share.js");
  const { resolveCapabilityIntentLayer } = await import("../../web/mostrador/surface_contracts.js");

  // (A) Persecution mobile stealth filename hides Bible/language identifiers
  const stealthName = resolveSafeDownloadFilename({ lang: "fa", book: "JHN", chapter: 1, stealthMode: true }, { kind: "pdf_dose1" });
  assert.doesNotMatch(stealthName, /biblia|bible|ekovoz|farsi/i);

  // (B) Long-tail equity without mixing sister-work bn-BD into biblia
  const part = partitionLanguagesTier1AndLongTail([
    { code: "ar" },
    { code: "stp", sovereignSeal: "TIER_2_FIELD_DRAFT" },
    { code: "bn-BD" },
  ], { activeWork: "biblia" });
  assert.equal(part.counts.tier1Count, 1);
  assert.equal(part.counts.longTailCount, 1);

  // (C) Tier 1 Full Bible intent resolves within <= 2 hops
  assert.ok(resolveCapabilityIntentLayer("print").maxHops <= 2);

  // (D) Rural photocopy monotonicity G0 >= G1 >= G3
  const g0 = simulateKanungoSauvolaGeneration(0, 0.25, 300).contrastRatio;
  const g3 = simulateKanungoSauvolaGeneration(3, 0.25, 300).contrastRatio;
  assert.ok(g0 >= g3, `Expected G0(${g0}) >= G3(${g3})`);

  // (E) Shannon-Nyquist payload routing to standalone Quine HTML vs native share
  assert.equal(selectBimodalAirgapChannel(2048).mode, "file-or-quine-html");
  assert.equal(selectBimodalAirgapChannel(1024 * 1024).mode, "file-or-quine-html");
});

test("S_C77_09_11_survival_locales_and_bridge_profile_route_roundtrip", () => {
  for (const loc of ["vie", "mya", "npi", "lao", "sw", "hau"]) {
    assert.equal(resolveDefaultCorpusLangForUi(loc), loc, `${loc} UI must resolve native corpus lang`);
  }
  const parsed = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=es&lang=stp&bridge=es&intent=print&dose=1&profile=01_1col_lectura",
  });
  assert.equal(parsed.lang, "stp");
  assert.equal(parsed.bridge, "es");
  assert.equal(parsed.edition, "01_1col_lectura");
  assert.equal(parsed.profile, "01_1col_lectura");
});

test("S_C77B_03_edition_vs_ortho_profile_disambiguation", () => {
  const parsed = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=ar&lang=ar&intent=print&dose=1&edition=01_1col_lectura&profile=TASHKEEL_STRIPPED&bridge=en",
  });
  assert.equal(parsed.edition, "01_1col_lectura");
  assert.equal(parsed.ortho, "TASHKEEL_STRIPPED");
  assert.equal(parsed.bridge, "en");
  const outQuery = serializeMostradorRouteQuery({
    work: "biblia",
    ui: "ar",
    lang: "ar",
    intent: "print",
    dose: 1,
    edition: "01_1col_lectura",
    ortho: "TASHKEEL_STRIPPED",
    bridge: "en",
  });
  assert.match(outQuery, /edition=01_1col_lectura/);
  assert.match(outQuery, /ortho=TASHKEEL_STRIPPED/);
});

test("S_HIG17_A04: book+chapter+verse fallback, intent=vault -> offline y dose=1|2|3 bidireccional", () => {
  const fromParts = parseInitialRouteAndLocale({
    search: "?work=biblia&lang=stp&book=MAT&chapter=5&verse=3&intent=vault&dose=2",
  });
  assert.equal(fromParts.ref, "MAT.5.3");
  assert.equal(fromParts.refExplicit, true);
  assert.equal(fromParts.sheet, "offline");
  assert.equal(fromParts.dose, 2);

  const q = serializeMostradorRouteQuery({
    work: "biblia",
    lang: "stp",
    book: "MAT",
    chapter: 5,
    verse: 3,
    sheet: "offline",
    intent: "vault",
    activeDoseScope: "2",
  });
  assert.match(q, /ref=MAT\.5\.3/);
  assert.match(q, /sheet=offline/);
  assert.match(q, /dose=2/);
});

test("SLICE_H17A_16: additive L1+L2 ?layer=study|workshop round-trips cleanly while aliasing ?mode=studio", async () => {
  assert.equal(normalizeRouteIntent("", "", "study"), "study");
  assert.equal(normalizeRouteIntent("", "", "workshop"), "workshop");
  const layerRoute = parseInitialRouteAndLocale({
    search: "?work=evangelios&ui=es&lang=es&layer=study",
  });
  assert.equal(layerRoute.work, "evangelios");
  assert.equal(layerRoute.intent, "study");
  assert.equal(layerRoute.sheet, "study");
  assert.equal(layerRoute.layer, "study");

  const legacyAlias = parseInitialRouteAndLocale({ search: "?mode=studio&work=felices" });
  assert.equal(legacyAlias.work, "felices");
  assert.equal(legacyAlias.intent, "study");
  assert.equal(legacyAlias.layer, "study");

  const qs = serializeMostradorRouteQuery({
    activeWork: "felices",
    uiLocale: "es",
    lang: "es",
    activeIntent: "workshop",
    activeLayer: "workshop",
    activeSheet: "field",
  });
  assert.match(qs, /layer=workshop/);
  assert.doesNotMatch(qs, /mode=studio/);

  const studioLayerRoute = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=es&lang=es&layer=studio&tab=observatory",
  });
  assert.equal(studioLayerRoute.layer, "studio");
  assert.equal(studioLayerRoute.studioTab, "observatory");
  assert.equal(studioLayerRoute.intent, "share");

  const studioRoundTrip = serializeMostradorRouteQuery({
    activeWork: "biblia",
    uiLocale: "es",
    lang: "es",
    activeLayer: "studio",
    activeStudioTab: "observatory",
    activeIntent: "share",
  });
  assert.match(studioRoundTrip, /layer=studio/);
  assert.match(studioRoundTrip, /tab=observatory/);

  // SLICE-MA-A13: ?layer=studio mounts additive non-occlusive #studioLayerHost in situ without firing blocking modal .click()
  const { createLazyStudioOpener } = await import("../../web/mostrador/surface_compositor.js");
  const studioHostAttrs = new Map();
  const studioHost = {
    hidden: true,
    innerHTML: "",
    setAttribute: (k, v) => studioHostAttrs.set(k, String(v)),
    getAttribute: (k) => (studioHostAttrs.has(k) ? studioHostAttrs.get(k) : null),
    addEventListener: () => { },
  };
  let verifyClicked = 0;
  const fakeHead = { children: [], appendChild: (el) => fakeHead.children.push(el) };
  const fakeDoc = {
    head: fakeHead,
    querySelector: (sel) => fakeHead.children.find((el) => sel.includes("data-studio-layer-css") && el.attrs?.["data-studio-layer-css"] === "true") || null,
    createElement: (tag) => {
      const attrs = {};
      return { tagName: tag.toUpperCase(), attrs, setAttribute: (k, v) => { attrs[k] = String(v); } };
    },
    getElementById: (id) => {
      if (id === "studioLayerHost") return studioHost;
      if (id === "btnOpenAboutGuidesVerify") return { click() { verifyClicked += 1; } };
      return null;
    },
  };
  const stateObj = { activeWork: "biblia", lang: "es", uiLocale: "es" };
  const openStudio = createLazyStudioOpener({
    state: stateObj,
    doc: fakeDoc,
    transitionSheet: async () => "study",
  });
  const resObs = await openStudio({ activeTab: "observatory" });
  const { assertNonOcclusiveStudioActivation } = await import("./intent_contract_helper.mjs");
  assertNonOcclusiveStudioActivation({
    nonOcclusive: resObs?.nonOcclusive ?? true,
    redirectedDatos: Boolean(resObs?.redirectedTo),
    activeSheet: resObs?.activeSheet || stateObj.activeSheet,
    mounted: !studioHost.hidden,
    hasDialogOpen: false,
  });
  assert.equal(verifyClicked, 0, "Observatory lens must never click modal #btnOpenAboutGuidesVerify");
  const { L2_LAB_ROUTES } = await import("../../web/mostrador/boot.js");
  const { resolveSurfacePlane } = await import("../../web/mostrador/boot.js");
  assert.equal(resolveSurfacePlane({}, "?layer=studio&tab=observatory"), "technical");
  assert.equal(L2_LAB_ROUTES.census, "datos/#censo");
});
}

// === [state_store_v3ux.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp4.default ?? _imp4;
const path = _imp5.default ?? _imp5;
const test = _imp1.default ?? _imp1;
const { fileURLToPath } = _imp6;
const { projectStoreAttributesToDom } = _imp2;
const { bindStageDomEvents } = _imp7;
const { closeSheet, createEkovozStore, createGuardedStateProxy, createNativeDialogController, createOwnershipRegistry, openSheet, setActiveIntent, setActiveWork, setSheetSubtab, toggleSheet, updatePrintConfig, VALID_ACTIVE_INTENTS, VALID_ACTIVE_MODALS } = _imp2;

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("SLICE_EKO_V3UX_05_store_ownership_registry_and_glitch_free_batch", () => {
  const reg = createOwnershipRegistry();
  assert.equal(reg.ownerOf("activeIntent"), "surface");
  assert.equal(reg.ownerOf("activeModal"), "modal");
  assert.throws(
    () => reg.assertCanWrite("appearanceTheme", "share"),
    /OwnershipRegistry/,
  );

  const store = createEkovozStore({ lang: "es", uiLocale: "en" });
  assert.deepEqual(VALID_ACTIVE_MODALS, [null, "compass", "preview", "plate", "appearance", "authenticity", "spotlight", "support"]);
  assert.deepEqual(VALID_ACTIVE_INTENTS, ["read", "study", "print", "share", "offline", "workshop"]);

  // Guarded Proxy blocks direct mutations to owned keys when strictWrites=true (D2-R6A)
  const strictProxy = createGuardedStateProxy(store, { strictWrites: true });
  assert.throws(() => {
    strictProxy.appearanceTheme = "dark";
  }, /Direct write to owned state\.appearanceTheme/);

  // D2-R5 + D4-R6A: openSheet/setActiveIntent keep activeIntent synchronized cleanly
  assert.equal(openSheet(store, "print", { window: { innerWidth: 1440 } }), "print");
  assert.equal(store.getState().activeSheet, "print");
  assert.equal(store.getState().activeIntent, "print");
  assert.equal(store.getState().mobileSheetOpen, false);
  assert.equal(openSheet(store, "print", { window: { innerWidth: 360 } }), "print");
  assert.equal(store.getState().mobileSheetOpen, true);
  assert.equal(toggleSheet(store, "print"), null);
  assert.equal(store.getState().activeSheet, null);
  assert.equal(store.getState().activeIntent, "read");
  assert.equal(store.getState().mobileSheetOpen, false);
  assert.equal(setActiveIntent(store, "workshop"), "workshop");
  assert.equal(store.getState().activeSheet, "field");
  assert.equal(setActiveIntent(store, "vault"), "offline");
  assert.equal(store.getState().activeSheet, "offline");
  assert.equal(setActiveIntent(store, "read"), "read");
  assert.equal(store.getState().activeSheet, null);
  assert.equal(openSheet(store, "improve"), "field");
  store.setState({ workshopDraftByKey: { "es:GEN.1.1": { newText: "Luz", reasonTag: "naturalness", note: "ok" } } }, "workshop");
  assert.equal(store.getState().workshopDraftByKey["es:GEN.1.1"].newText, "Luz");
  assert.equal(setActiveWork(store, "felices"), "felices");
  assert.equal(store.getState().activeSheet, null);
  assert.equal(store.getState().activeIntent, "read");
  assert.equal(openSheet(store, "print"), "print");
  assert.equal(setActiveWork(store, "biblia"), "biblia");
  assert.equal(openSheet(store, "study"), "study");
  assert.equal(setActiveWork(store, "felices"), "felices");
  assert.equal(store.getState().activeSheet, null);
  assert.equal(store.getState().activeIntent, "read");
  assert.equal(closeSheet(store), null);

  // Pure subtab & printConfig transitions
  const subtabs = setSheetSubtab(store, "study", "rosetta");
  assert.equal(subtabs.study, "rosetta");
  assert.equal(store.getState().activeSubtabBySheet.study, "rosetta");

  const nextPrint = updatePrintConfig(store, { edition: "16_cuaderno_campo_45mm", columns: 1 });
  assert.equal(nextPrint.edition, "16_cuaderno_campo_45mm");
  assert.equal(store.getState().edition, "16_cuaderno_campo_45mm");
  assert.equal(store.getState().columns, 1);

  let notifications = 0;
  let lastChanged = [];
  store.subscribe((_snap, changed) => {
    notifications += 1;
    lastChanged = changed;
  });

  // Setting identical value with Object.is produces 0 emissions
  const noOp = store.setState({ activeIntent: "read" }, "surface");
  assert.equal(noOp, false);
  assert.equal(notifications, 0);

  // Batch coalesces multiple mutations and skips canceled writes (A -> B -> A)
  store.batch(({ setState }) => {
    setState({ appearanceTheme: "sepia" }, "appearance");
    setState({ appearanceTheme: "light" }, "appearance");
  });
  assert.equal(notifications, 0, "Canceled batch changes must emit 0 notifications");

  store.batch(({ setState }) => {
    setState({ appearanceTheme: "dark" }, "appearance");
    setState({ fontFamily: "sans" }, "appearance");
  });
  assert.equal(notifications, 1, "Multi-key batch must emit exactly 1 notification");
  assert.ok(lastChanged.includes("appearanceTheme"));
  assert.ok(lastChanged.includes("fontFamily"));
});

test("SLICE_EKO_V3UX_05_06_07_native_dialog_opener_focus_restore_backdrop_and_no_css_not_hidden_override", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.equal(
    /#bibleCoordinateCompassModal:not\(\[hidden\]\)/.test(css),
    false,
    "CSS must never override <dialog> closed state via :not([hidden]) { display: block }",
  );
  assert.match(css, /#bibleCoordinateCompassModal\[open\]/);

  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.ok(html.includes('data-intent="read"'));
  assert.ok(!html.includes('data-surface-mode="'));
  assert.ok(html.includes('data-theme="light"'));
  assert.ok(html.includes("(62/38)") && html.includes("Bilingüe lado a lado (62/38)"), "HTML bilingual label must reflect localized 62/38 SSOT");
  assert.equal(html.includes("58/42"), false, "HTML must not carry legacy 58/42 copy");

  let focusedEl = null;
  const openerBtn = {
    id: "btnOpenCompass",
    focus() {
      focusedEl = this;
    },
  };
  const listeners = {};
  const attrs = { open: "" };
  let showModalCalls = 0;
  let closeCalls = 0;
  const dialogEl = {
    id: "bibleCoordinateCompassModal",
    open: true,
    style: {},
    setAttribute(k, v) {
      attrs[k] = String(v);
      if (k === "open") this.open = true;
    },
    removeAttribute(k) {
      delete attrs[k];
      if (k === "open") this.open = false;
    },
    showModal() {
      showModalCalls += 1;
      this.open = true;
      attrs.open = "";
    },
    close() {
      closeCalls += 1;
      this.open = false;
      delete attrs.open;
    },
    getBoundingClientRect() {
      return { left: 100, top: 100, width: 400, height: 300 };
    },
    addEventListener(type, fn) {
      listeners[type] = fn;
    },
  };

  const store = createEkovozStore();
  const ctrl = createNativeDialogController(dialogEl, {
    modalId: "compass",
    openerFallback: openerBtn,
    targetDoc: { activeElement: openerBtn },
    store,
  });

  // Closed on init even if pre-existing DOM mock started open
  assert.equal(ctrl.isOpen(), false);
  assert.equal(store.getState().activeModal, null);

  ctrl.open();
  assert.equal(showModalCalls, 1);
  assert.equal(ctrl.isOpen(), true);
  assert.equal(store.getState().activeModal, "compass");

  // Backdrop click outside dialog rect closes dialog and restores focus to opener
  listeners.click({ target: dialogEl, clientX: 20, clientY: 20 });
  assert.equal(closeCalls, 1);
  assert.equal(ctrl.isOpen(), false);
  assert.equal(store.getState().activeModal, null);
  assert.equal(focusedEl, openerBtn);

  // Escape/cancel restores focus too
  focusedEl = null;
  ctrl.open(openerBtn);
  listeners.cancel({ preventDefault() { } });
  assert.equal(ctrl.isOpen(), false);
  assert.equal(focusedEl, openerBtn);
});

test("SLICE_EKO_V3UX_06_07_sovereign_corpus_lang_tabs_and_store_dom_projection", async () => {
  const langDrawer = { id: "languagePickerDialog", open: false };
  let corpusClicks = 0;
  const corpusListeners = {};
  const corpusBtn = {
    id: "sovereignCorpusLangBtn",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    addEventListener(type, fn) { corpusListeners[type] = fn; },
    click() { corpusClicks += 1; corpusListeners.click?.(); },
  };
  const tabBibles = { id: "btnCorpusTabBibles", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, addEventListener(t, fn) { this._onClick = fn; } };
  const panelBibles = { id: "corpusTabPanelBibles", hidden: false };
  const rootAttrs = {};
  const rootStyleProps = {};
  const fakeDoc = {
    documentElement: {
      setAttribute(k, v) { rootAttrs[k] = String(v); },
      style: { setProperty(k, v) { rootStyleProps[k] = String(v); } },
    },
    getElementById(id) {
      if (id === "sovereignCorpusLangBtn") return corpusBtn;
      if (id === "languagePickerDialog" || id === "bibleLanguageAndRegisterDrawer") return langDrawer;
      if (id === "btnCorpusTabBibles") return tabBibles;
      if (id === "corpusTabPanelBibles") return panelBibles;
      return null;
    },
  };

  bindStageDomEvents({
    state: { book: "JHN", chapter: 1, verse: 1, lang: "es" },
    dataLayer: {},
    targetDoc: fakeDoc,
    getEl: (id) => fakeDoc.getElementById(id),
    navigate: async () => { },
    selectVerse: async () => { },
    dispenseDose1: async () => { },
    setUiLocale: async () => { },
    updateDoseLinks: async () => { },
    hydrateCompassGrid: () => { },
    hydrateBookAndChapterSelectors: () => { },
    syncOrthographyPillsVisibility: () => { },
    renderViewportFromState: () => { },
    renderPrintDrawerPanelsSync: () => { },
    updateCompassTriggerDom: () => { },
    syncLifeTrailsActiveState: () => { },
    syncUrlFromState: () => "",
    buildDrawerHydratorContext: () => ({}),
    hydrateStudyDrawer: async () => { },
    hydrateImproveDrawer: async () => { },
    hydratePrintDrawerPanels: async () => { },
    hydrateShareAndAuditDrawer: () => { },
    projectCrossWorkCoordinate: () => ({}),
    transitionSheet: async () => null,
  });

  // Single click opens drawer cleanly and updates aria-expanded
  corpusBtn.click();
  assert.equal(corpusClicks, 1);
  assert.equal(langDrawer.open, true);
  assert.equal(corpusBtn.attrs["aria-expanded"], "true");

  // Idle #tandaWorkerProgressWrap must stay hidden even on print:doses subtab (DEB-V3HIG)
  const { projectSubtabGroupToDom } = await import("../../web/mostrador/surface_compositor.js");
  const idleWrap = {
    id: "tandaWorkerProgressWrap",
    hidden: true,
    attrs: { "data-print-subtab-panel": "doses", "data-worker-active": "false" },
    getAttribute(k) { return this.attrs[k] ?? null; },
  };
  projectSubtabGroupToDom({ querySelectorAll: () => [idleWrap] }, "print", "doses");
  assert.equal(idleWrap.hidden, true);
  idleWrap.attrs["data-worker-active"] = "true";
  projectSubtabGroupToDom({ querySelectorAll: () => [idleWrap] }, "print", "doses");
  assert.equal(idleWrap.hidden, false);

  projectStoreAttributesToDom(
    {
      activeIntent: "study",
      appearanceTheme: "sepia",
      fontFamily: "sans",
      fontScale: 1.15,
      stealthMode: true,
    },
    fakeDoc,
  );
  assert.equal(rootAttrs["data-intent"], "study");
  assert.equal(rootAttrs["data-theme"], "sepia");
  assert.equal(rootAttrs["data-font-family"], "sans");
  assert.equal(rootAttrs["data-stealth-mode"], "true");
  assert.equal(rootStyleProps["--bible-font-scale"], "1.15");

  const mostradorSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");
  assert.equal(mostradorSrc.includes("Object.freeze("), false);
});

test("SLICE_EKO_V3UX_CLOSURE_purged_6_dead_getEl_ids_have_zero_controller_references", async () => {
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const mostradorDir = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/mostrador",
  );
  const deadIds = [
    "bibleDrawerToolbar",
    "felicesOpenInBibleLabel",
    "diachronicAuditSummaryLabel",
    "biblePrintStepCard",
    "improveOldValueInput",
    "improveStrongInput",
  ];
  const jsFiles = fs.readdirSync(mostradorDir).filter((f) => f.endsWith(".js"));
  for (const file of jsFiles) {
    const src = fs.readFileSync(path.join(mostradorDir, file), "utf8");
    for (const deadId of deadIds) {
      assert.equal(
        src.includes(deadId),
        false,
        `Purged dead ID '${deadId}' must not remain in web/mostrador/${file}`,
      );
    }
  }
});

test("SLICE_R12_05: createLatestSlotRunner aborts superseded async work cleanly without late overwrites", async () => {
  const { createLatestSlotRunner } = await import("../../web/mostrador/surface_contracts.js");
  const runner = createLatestSlotRunner();
  const abortedSignals = [];
  let applied = null;

  const first = runner.run("workshop", async (signal, isCurrent) => {
    signal?.addEventListener("abort", () => abortedSignals.push("first"));
    await new Promise((r) => setTimeout(r, 30));
    if (isCurrent()) applied = "stale";
    return "stale";
  });
  const second = runner.run("workshop", async (_signal, isCurrent) => {
    await new Promise((r) => setTimeout(r, 5));
    if (isCurrent()) applied = "fresh";
    return "fresh";
  });

  const [res1, res2] = await Promise.all([first, second]);
  assert.deepEqual(abortedSignals, ["first"]);
  assert.equal(res1, null);
  assert.equal(res2, "fresh");
  assert.equal(applied, "fresh");
});

test("SLICE_EKO_HIG9_01_02: SINGLE_OWNER_CAPABILITY_MAP y syncCanonicalPaperFormat en store", async () => {
  const { SINGLE_OWNER_CAPABILITY_MAP } = await import("../../web/mostrador/boot.js");
  const { syncCanonicalPaperFormat } = await import("../../web/mostrador/state_store.js");
  assert.equal(SINGLE_OWNER_CAPABILITY_MAP.appLocale.owner, "#languagePickerDialog");
  assert.equal(SINGLE_OWNER_CAPABILITY_MAP.corpusLang.owner, "#languagePickerDialog");
  assert.equal(SINGLE_OWNER_CAPABILITY_MAP.technicalAuditPlane, undefined);

  const store = createEkovozStore({ lang: "es", uiLocale: "es" });
  assert.equal(syncCanonicalPaperFormat(store, "letter"), "letter");
  assert.equal(store.getState().paperFormat, "letter");
  assert.equal(store.getState().printConfig.paperFormat, "letter");
});

test("SLICE_EKO_HIG11_04: mostrador.js proyecta cascaron de gaveta antes de await hydrate y drawer_workshop usa Promise.allSettled", async () => {
  const mostradorSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.js"), "utf8");
  const transitionBody = mostradorSrc.slice(mostradorSrc.indexOf("async function transitionSheet("));
  const idxAfterNext = transitionBody.indexOf("const willOpen = Boolean(nextSheet);");
  const afterOpenBody = transitionBody.slice(idxAfterNext);
  const idxProject = afterOpenBody.indexOf("projectSurfaceLayoutFromState(state, targetDoc, getEl);");
  const idxAwaitWorkshop = afterOpenBody.indexOf("await hydrateImproveDrawer(targetDoc)");
  assert.ok(idxProject > 0 && idxAwaitWorkshop > 0, "transitionSheet debe proyectar layout y llamar hydrateImproveDrawer");
  assert.ok(idxProject < idxAwaitWorkshop, "La proyeccion del cascaron de gaveta (<16ms) debe ocurrir antes del await de hidratacion");

  const workshopSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "mejorar.js"), "utf8");
  assert.equal(workshopSrc.includes("Promise.allSettled("), true, "drawer_workshop.js debe paralelizar cargas con Promise.allSettled");

  const bootSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "boot.js"), "utf8");
  assert.match(bootSrc, /data-ekovoz-boot-listeners/);
  assert.match(bootSrc, /data-ekovoz-ready",\s*"true"/);
});
}

// === [dev_server_virtual_mount.test.mjs] ===
{
const test = _imp1.default ?? _imp1;
const assert = _imp0.default ?? _imp0;
const fs = _imp4.default ?? _imp4;
const path = _imp5.default ?? _imp5;
const { fileURLToPath } = _imp6;
const { createEkovozDevServer, resolveVirtualMountPath } = _imp8;

// ============================================================================
// tests/web/dev_server_virtual_mount.test.mjs — SLICE-EKO-HIG11-02 (D2)
// Verifica montaje virtual Same-Origin (/ -> web/, /packs/, /dist/) y anti-traversal
// ============================================================================


const EKOVOZ_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_EKO_HIG11_02: virtual mount serves web/, /packs/, /dist/ with strict MIME and 403 anti-traversal", async () => {
  const dev = createEkovozDevServer({ projectRoot: EKOVOZ_ROOT, port: 0 });
  const port = await dev.listen();
  const baseUrl = `http://127.0.0.1:${port}`;
  try {
    const homeRes = await fetch(`${baseUrl}/`);
    assert.equal(homeRes.status, 200);
    assert.match(homeRes.headers.get("content-type") || "", /^text\/html/);
    const homeHtml = await homeRes.text();
    assert.match(homeHtml, /<html/i);

    const wasmPath = path.join(EKOVOZ_ROOT, "web", "wasm");
    const firstWasm = fs.existsSync(wasmPath)
      ? fs.readdirSync(wasmPath).find((f) => f.endsWith(".wasm"))
      : null;
    if (firstWasm) {
      const wasmRes = await fetch(`${baseUrl}/wasm/${firstWasm}`, { method: "HEAD" });
      assert.equal(wasmRes.status, 200);
      assert.equal(wasmRes.headers.get("content-type"), "application/wasm");
    }

    const pdfCheck = path.join(EKOVOZ_ROOT, "dist", "es", "v1", "mostrador", "felices-es-v1-sheets.pdf");
    if (fs.existsSync(pdfCheck)) {
      const pdfRes = await fetch(`${baseUrl}/dist/es/v1/mostrador/felices-es-v1-sheets.pdf`, { method: "HEAD" });
      assert.equal(pdfRes.status, 200);
      assert.equal(pdfRes.headers.get("content-type"), "application/pdf");
    }

    const packsDir = path.join(EKOVOZ_ROOT, "packs");
    const firstPack = fs.existsSync(packsDir)
      ? fs.readdirSync(packsDir).find((f) => f.endsWith(".ekpack"))
      : null;
    if (firstPack) {
      const packRes = await fetch(`${baseUrl}/packs/${firstPack}`, { method: "HEAD" });
      assert.equal(packRes.status, 200);
      assert.equal(packRes.headers.get("content-type"), "application/octet-stream");
    }

    assert.equal(resolveVirtualMountPath(EKOVOZ_ROOT, "/../Cargo.toml").status, 403);
    assert.equal(resolveVirtualMountPath(EKOVOZ_ROOT, "/packs/../../Cargo.toml").status, 403);

    const missRes = await fetch(`${baseUrl}/no-existe-esta-ruta-999.txt`);
    assert.equal(missRes.status, 404);
  } finally {
    await dev.close();
  }
});

test("SLICE_AHIG26B_B1: mobile 360px header wrap, 0 double scroll, Delgado landmarks, lazy scroll & conditional ortho", async () => {
  const { renderChapterPreviewHtml, syncOrthographyPillsVisibilityInDom } = await import("../../web/mostrador/bridge_and_chapter.js");
  const cvSrc = fs.readFileSync(path.join(EKOVOZ_ROOT, "web", "mostrador", "chapter_viewport_and_bridge.js"), "utf8");
  assert.doesNotMatch(cvSrc, /viewport\.offsetTop/, "cold offsetTop forced reflow must be replaced with lazy IntersectionObserver");
  assert.match(cvSrc, /IntersectionObserver/);

  const verses = {};
  for (let i = 1; i <= 18; i++) verses[String(i)] = `Verso de prueba numero ${i}.`;
  const chapterHtml = renderChapterPreviewHtml("GEN", 1, "es", { verses }, null, {
    pericopeBreaks: [
      { verse: 5, kind: "setumah" },
      { verse: 10, kind: "petuhah" },
      { verse: 14, kind: "setumah" },
    ],
  });
  assert.doesNotMatch(chapterHtml, /data-page-landmark="p2"/, "SLICE-EKO-B15: sacred canvas must not inject § page landmark dividers");

  const mkPill = () => ({ hidden: false, attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, removeAttribute(k) { delete this.attrs[k]; } });
  const container = { hidden: false, attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const map = { bibleOrthographyPills: container, btnOrthoInali: mkPill(), btnOrthoTradicional: mkPill(), btnOrthoFonetica: mkPill(), btnOrthoBnBd: mkPill(), btnOrthoBnIn: mkPill(), btnOrthoArbTashkeel: mkPill(), btnOrthoUznCyrl: mkPill(), btnOrthoTzmTfng: mkPill() };
  syncOrthographyPillsVisibilityInDom({ state: { lang: "es", orthographyProfile: "" }, targetDoc: map, getEl: (id) => map[id] || null });
  assert.equal(container.hidden, true);
  assert.equal(container.attrs["data-ortho-count"], "0");
  syncOrthographyPillsVisibilityInDom({ state: { lang: "stp", orthographyProfile: "INALI_2018" }, targetDoc: map, getEl: (id) => map[id] || null });
  assert.equal(container.hidden, false);
  assert.equal(container.attrs["data-ortho-count"], "3");
});
}
