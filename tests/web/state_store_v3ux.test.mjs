import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { projectStoreAttributesToDom } from "../../web/mostrador/projection_contract.js";
import { bindStageDomEvents } from "../../web/mostrador/stage_dom_bindings.js";
import {
  closeSheet,
  createEkovozStore,
  createGuardedStateProxy,
  createNativeDialogController,
  createOwnershipRegistry,
  openSheet,
  setActiveIntent,
  setActiveWork,
  setSheetSubtab,
  toggleSheet,
  updatePrintConfig,
  VALID_ACTIVE_INTENTS,
  VALID_ACTIVE_MODALS,
} from "../../web/mostrador/state_store.js";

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
  assert.ok(html.includes("bilingual (62/38)"), "HTML bilingual label must reflect 62/38 SSOT");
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
  const { createLatestSlotRunner } = await import("../../web/mostrador/dom_patch.js");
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
  const { SINGLE_OWNER_CAPABILITY_MAP } = await import(
    "../../web/mostrador/projection_contract.js"
  );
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

  const workshopSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "drawer_workshop.js"), "utf8");
  assert.equal(workshopSrc.includes("Promise.allSettled("), true, "drawer_workshop.js debe paralelizar cargas con Promise.allSettled");

  const bootSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "boot.js"), "utf8");
  assert.match(bootSrc, /data-ekovoz-boot-listeners/);
  assert.match(bootSrc, /data-ekovoz-ready",\s*"true"/);
});
