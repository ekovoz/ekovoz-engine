import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { resolveSelectableBridgeLang } from "../../web/mostrador/diglossic_chapter_renderer.js";
import { hydrateImproveDrawerPanel } from "../../web/mostrador/drawer_workshop.js";
import {
  POLYGLOT_RECYCLED_WINDOW_CAP,
  bindCorpusPolyglotAndUiPreferences,
  renderPolyglotRecycledWindow,
} from "../../web/mostrador/polyglot_picker_view.js";
import { renderWorkshopSubmitTrayHtml } from "../../web/mostrador/mejorar_renderers.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_V3HIG_10: stage_dom_bindings < 840 LOC, uiLocale en top bar y ventana reciclada <= 36 filas", async () => {
  const bindingsLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8").split(/\r?\n/).length;
  assert.ok(bindingsLoc < 840, `stage_dom_bindings.js must be < 840 LOC, got ${bindingsLoc}`);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const topIdx = indexHtml.indexOf('id="sovereignTopBar"');
  const popIdx = indexHtml.indexOf('id="appearancePopover"');
  const appBtnIdx = indexHtml.indexOf('id="btnAppearanceMenu"');
  const ulsIdx = indexHtml.indexOf('id="ulsTriggerBtn"');
  const corpusIdx = indexHtml.indexOf('id="bibleLanguageAndRegisterDrawer"');
  assert.ok(topIdx > 0 && appBtnIdx > topIdx && appBtnIdx < popIdx && ulsIdx > popIdx && ulsIdx < corpusIdx, "Aa·ES button in top bar opens unified #appearancePopover containing #ulsTriggerBtn (D2-HIG15)");
  assert.match(indexHtml, /id="bibleBridgeLangSelect"/);
  assert.match(indexHtml, /id="polyglotRecycledListHost"/);

  const synthetic80 = Array.from({ length: 80 }, (_, i) => ({
    code: `l${i}`,
    iso639_3: `l${String(i).padStart(2, "0")}`,
    displayLabel: `Lang ${i}`,
  }));
  const created = [];
  const host = {
    children: [],
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    appendChild(el) { this.children.push(el); created.push(el); },
  };
  const doc = {
    createElement: (tag) => ({
      tag,
      hidden: false,
      textContent: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      removeAttribute(k) { delete this.attrs[k]; },
    }),
  };
  const rendered = renderPolyglotRecycledWindow(host, synthetic80, { activeLang: "l5", targetDoc: doc });
  assert.equal(rendered.length, POLYGLOT_RECYCLED_WINDOW_CAP);
  assert.equal(created.length, POLYGLOT_RECYCLED_WINDOW_CAP);
  renderPolyglotRecycledWindow(host, synthetic80.slice(0, 12), { activeLang: "l1", targetDoc: doc });
  assert.equal(created.length, POLYGLOT_RECYCLED_WINDOW_CAP, "DOM pool must be recycled without allocating extra nodes");

  let navArgs = null;
  const listeners = {};
  const bridgeNode = { value: "en", addEventListener(ev, fn) { listeners[ev] = fn; } };
  const st = { book: "JHN", chapter: 1, lang: "fr", register: "bilingue" };
  bindCorpusPolyglotAndUiPreferences({
    state: st,
    dataLayer: null,
    targetDoc: { getElementById: (id) => (id === "bibleBridgeLangSelect" ? bridgeNode : null) },
    getEl: (id) => (id === "bibleBridgeLangSelect" ? bridgeNode : null),
    navigate: async (args) => { navArgs = args; },
    setUiLocale: async () => { },
  });
  await listeners.change?.({ target: { value: "ar" } });
  assert.equal(st.bridgeLang, "ar");
  assert.deepEqual(navArgs, { lang: "fr", register: "bilingue" });

  const pickerSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/polyglot_picker_view.js"), "utf8");
  assert.match(pickerSrc, /projectOnDemandSilWindow/);
  assert.match(pickerSrc, /windowHost\.hidden\s*=\s*true/);

  // D3-HIG12: ISO deduplication (stp 1x), #bibleSelectLang preserved during search, no #btnCorpusOfflineDownload gateway
  assert.doesNotMatch(indexHtml, /id="btnCorpusOfflineDownload"/);
  assert.doesNotMatch(pickerSrc, /langSelect\.innerHTML\s*=/);
  const stpSearchHost = { children: [], attrs: {}, hidden: false, innerHTML: "", setAttribute(k, v) { this.attrs[k] = String(v); }, appendChild(c) { this.children.push(c); }, addEventListener() { } };
  const fakeLangSel = { value: "es", innerHTML: '<option value="es">ES</option><option value="stp">STP</option>', addEventListener() { } };
  let filterHandler = null;
  const fakeFilterInp = { value: "", addEventListener(ev, fn) { if (ev === "input") filterHandler = fn; } };
  const mockGet = (id) => ({ quickLangFilterInput: fakeFilterInp, polyglotRecycledListHost: stpSearchHost, bibleSelectLang: fakeLangSel }[id] || null);
  bindCorpusPolyglotAndUiPreferences({
    state: { lang: "es", uiLocale: "es" },
    dataLayer: {
      async loadCatalog() {
        return {
          languages: [
            { code: "stp", iso639_3: "stp", name: "Southeastern Tepehuan", displayLabel: "O'dam (stp)" },
            { code: "stp", iso639_3: "stp", name: "O'dam SIL", displayLabel: "O'dam Tepehuano (stp)" },
          ],
        };
      },
      async loadAllRegionShards() { return []; },
    },
    targetDoc: { getElementById: mockGet },
    getEl: mockGet,
    navigate: async () => { },
    setUiLocale: async () => { },
  });
  await filterHandler?.({ target: { value: "stp" } });
  const visibleStp = stpSearchHost.innerHTML.match(/data-corpus-lang="stp"/g) || [];
  assert.equal(visibleStp.length, 1, "stp must be deduplicated strictly to 1 entry in SIL search");
  assert.match(fakeLangSel.innerHTML, /value="es"/, "#bibleSelectLang options must never be overwritten during search");
});

test("SLICE_V3HIG_11: resolveSelectableBridgeLang soporta cualquier par .ekpack (fr<->ar) y puente regional Tier 4", () => {
  assert.equal(resolveSelectableBridgeLang({ curLang: "fr", state: { bridgeLang: "ar" } }), "ar");
  assert.equal(resolveSelectableBridgeLang({ curLang: "zh-Hans", state: { bridgeLang: "de" } }), "de");
  const lusophoneTier4 = resolveSelectableBridgeLang({ curLang: "xwa" });
  assert.equal(typeof lusophoneTier4, "string");
  assert.ok(lusophoneTier4.length >= 2);
});

test("SLICE_V3HIG_12: Taller unificado apunta al selector global sin duplicar conmutadores de idioma", async () => {
  const trayAr = renderWorkshopSubmitTrayHtml({ lang: "ar", uiLocale: "en", trayItems: [] });
  assert.match(trayAr, /data-lang="ar"/);
  assert.doesNotMatch(trayAr, /id="tallerExtraLangSelect"/);

  const catalogEl = { id: "tallerArtifactsCatalog", innerHTML: "", addEventListener() { } };
  const dynamicEl = { id: "tallerArtifactsDynamicList", innerHTML: "" };
  const containerEl = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, removeAttribute() { } };
  const els = new Map([
    ["tallerArtifactsCatalog", catalogEl],
    ["tallerArtifactsDynamicList", dynamicEl],
    ["socraticElicitorContainer", containerEl],
    ["cascadeImpactPreviewList", { innerHTML: "" }],
  ]);
  const mod = await import("../../web/mostrador/mejorar.js");
  await hydrateImproveDrawerPanel({
    state: {
      lang: "ar",
      uiLocale: "es",
      book: "JHN",
      chapter: 1,
      verse: 1,
      activeSheet: "field",
      activeSubtabBySheet: { field: "audit" },
      lastNavResult: { chapter: { verses: { 1: "في البدء" } } },
    },
    targetDoc: { getElementById: (id) => els.get(id) || null, querySelectorAll: () => [] },
    getEl: (id) => els.get(id) || null,
    getI18n: () => null,
    loadImproveModule: async () => mod,
    dataLayer: {
      async loadFieldWorkshopData() { return null; },
      async loadElicitationLadder250() { return []; },
      async loadChapterMatrix() { return { rows: [] }; },
    },
  });
  assert.equal(containerEl.attrs["data-field-workshop-lang"], "ar");
  assert.match(dynamicEl.innerHTML, /id="workshopSubmitPanel"/);
});

test("SLICE_R11_UI_LANG_SWAP: clicking #ulsTriggerBtn swaps trigger in place with #langSelect and calls showPicker", () => {
  const listeners = new Map();
  let pickerOpened = 0;
  let localeSet = "";
  const trigger = {
    hidden: false,
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    focus() {},
    addEventListener(ev, fn) { listeners.set(`trigger:${ev}`, fn); },
  };
  const selectEl = {
    hidden: true,
    value: "en",
    focus() {},
    showPicker() { pickerOpened += 1; },
    addEventListener(ev, fn) { listeners.set(`select:${ev}`, fn); },
  };
  const getEl = (id) => (id === "ulsTriggerBtn" ? trigger : id === "langSelect" ? selectEl : null);
  bindCorpusPolyglotAndUiPreferences({
    state: { lang: "es", uiLocale: "es" },
    dataLayer: null,
    targetDoc: { getElementById: getEl },
    getEl,
    setUiLocale: async (loc) => { localeSet = loc; },
  });
  listeners.get("trigger:click")();
  assert.equal(trigger.hidden, true);
  assert.equal(selectEl.hidden, false);
  assert.equal(pickerOpened, 1);
  listeners.get("select:blur")();
  assert.equal(trigger.hidden, false);
  assert.equal(selectEl.hidden, true);
});
