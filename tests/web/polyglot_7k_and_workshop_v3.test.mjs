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

test("SLICE_V3HIG_10: stage_dom_bindings <= 900 LOC, uiLocale en languagePickerDialog y ventana reciclada <= 12 filas", async () => {
  const bindingsLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8").split(/\r?\n/).length;
  assert.ok(bindingsLoc <= 900, `stage_dom_bindings.js must be <= 900 LOC, got ${bindingsLoc}`);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const topIdx = indexHtml.indexOf('id="sovereignTopBar"');
  const popIdx = indexHtml.indexOf('id="appearancePopover"');
  const appBtnIdx = indexHtml.indexOf('id="btnAppearanceMenu"');
  const langDlgIdx = indexHtml.indexOf('id="languagePickerDialog"');
  const ulsIdx = indexHtml.indexOf('id="ulsTriggerBtn"');
  assert.ok(topIdx > 0 && appBtnIdx > topIdx && appBtnIdx < popIdx && langDlgIdx > popIdx && ulsIdx > langDlgIdx, "Standalone Aa trigger sits in top bar and #ulsTriggerBtn lives inside #languagePickerDialog (D05/D08)");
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
  assert.equal(containerEl.attrs["data-taller-32-packs"], "32");
  assert.equal(containerEl.attrs["data-eight-locks"], "8");
  assert.match(dynamicEl.innerHTML, /id="workshopSubmitPanel"/);

  const { renderEditorialAuditAttestationHtml } = await import("../../web/datos/authenticity_lab.js");
  const attNoFlag = renderEditorialAuditAttestationHtml({ uiLocale: "es" });
  assert.match(attNoFlag, /id="observatoryAuditTelemetryDetails"/, "Observatory 7K telemetry must render without ?plane=technical");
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

test("S_SE1_08_scriptureearth_bridge_banner_localization_and_r3_filter", async () => {
  const { renderScriptureEarthBridgeBannerHtml } = await import("../../web/mostrador/polyglot_picker_view.js");
  const { lookupSeBridgeForIso, SE_CAP_BITS } = await import("../../web/mostrador/se_bridge_core.js");
  const seIdx = {
    schema: "se-bridge-v1",
    items: {
      tuk: [2104, SE_CAP_BITS.SAB_TEXT | SE_CAP_BITS.APP | SE_CAP_BITS.MULTI_ROD],
      acm: [625, SE_CAP_BITS.VIDEO | SE_CAP_BITS.YOUVERSION | SE_CAP_BITS.GRN],
    },
  };
  const mTuk = lookupSeBridgeForIso(seIdx, "tuk", { uiLocale: "ru", regime: "R5", ooniSeStatus: "ok" });
  assert.ok(mTuk && mTuk.url === "https://scriptureearth.org/00rus.php?idx=2104");
  const html = renderScriptureEarthBridgeBannerHtml(mTuk, { uiLocale: "ru", langLabel: "Türkmen (tuk)" });
  assert.match(html, /target="_blank" rel="noopener noreferrer"/);
  assert.match(html, /https:\/\/scriptureearth\.org\/00rus\.php\?idx=2104/);
  assert.equal(lookupSeBridgeForIso(seIdx, "acm", { uiLocale: "ar", regime: "R3" }), null);
  assert.equal(renderScriptureEarthBridgeBannerHtml(null), "");
});

test("SLICE_H17A_01: auth audit dialog hydrates on whitespace-only host and geo selects auto-populate", async () => {
  const { bindChromeAndPlaneEvents } = await import("../../web/mostrador/chrome_and_plane_bindings.js");
  const listeners = new Map();
  const auditSummary = { innerHTML: "" };
  const auditDialog = { open: false, showModal() { this.open = true; }, close() { this.open = false; } };
  const auditBtn = { addEventListener(ev, fn) { listeners.set(ev, fn); } };
  const statusEl = { innerHTML: "   " };
  const els = new Map([
    ["btnOpenAboutGuidesVerify", auditBtn],
    ["authenticityAuditDialog", auditDialog],
    ["authenticityAuditSummaryNote", auditSummary],
    ["editorialAuditStatusPanel", statusEl],
  ]);
  bindChromeAndPlaneEvents({
    state: { lang: "es", uiLocale: "es" },
    targetDoc: { getElementById: (id) => els.get(id) || null, activeElement: null },
    getEl: (id) => els.get(id) || null,
    syncUrlFromState: () => {},
  });
  listeners.get("click")?.();
  assert.equal(auditDialog.open, true);
  assert.match(auditSummary.innerHTML, /Verificación Local|Authenticity/);

  const { mountCensusGeoExplorer } = await import("../../web/datos/census_geo_explorer.js");
  const regSel = { innerHTML: "", value: "", options: [], addEventListener() {} };
  const countrySel = { innerHTML: "", value: "", options: [], addEventListener() {} };
  const explorer = mountCensusGeoExplorer({
    state: { lang: "es", uiLocale: "es", regionCode: 1 },
    dataLayer: {
      async loadCatalog() { return { languages: [{ code: "es", iso639_3: "spa", macroRegionId: 1, country: "MX" }] }; },
      async loadAllRegionShards() { return [{ macro_region_id: 1, languages: [{ code: "es", iso639_3: "spa", subregion: "Mexico" }] }]; },
    },
    targetDoc: { getElementById: (id) => (id === "bibleSelectRegion" ? regSel : id === "bibleSelectCountry" ? countrySel : null) },
    getEl: (id) => (id === "bibleSelectRegion" ? regSel : id === "bibleSelectCountry" ? countrySel : null),
  });
  await explorer.hydrate();
  assert.match(regSel.innerHTML, /<option value="1"/);
});

test("SLICE_V3HIG_10B: contextual country Noah's Ark card lives in census_geo_explorer.js and L1 links to datos/#censo", async () => {
  const { renderCountryContextCardHtml } = await import("../../web/datos/census_geo_explorer.js");
  const cardHtml = renderCountryContextCardHtml({
    countryEntry: {
      iso2: "EG",
      name_es: "Egipto",
      name_en: "Egypt",
      population: 116538000,
      status: "vehicular_only",
      matched_bridge_iso3: "arb",
      primary_l1_iso3: ["arz"],
    },
    licensingTargets: [{ iso639_3: "arz", l1_speakers: 76000000 }],
    ooniSeStatus: "blocked",
    uiLocale: "es",
  });
  assert.match(cardHtml, /data-country-context-iso2="EG"/);
  assert.match(cardHtml, /Solo puente vehicular regional/);
  assert.match(cardHtml, /Licencia restrictiva: ARZ/);
  assert.match(cardHtml, /Espejo local recomendado/);
  assert.doesNotMatch(cardHtml, />OONI:/);
  assert.match(cardHtml, /datos\/\?territory=EG&amp;ui=es#cobertura/);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.match(indexHtml, /id="linkOpenCensusFromFunnel"[^>]*href="datos\/#censo"/);
  assert.doesNotMatch(indexHtml, /id="bibleGeoFunnel"/);
  assert.doesNotMatch(indexHtml, /id="corpusCountryContextCard"/);
});
