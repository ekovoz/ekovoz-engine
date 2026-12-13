import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { renderChapterPreviewHtml } from "../../web/mostrador/bridge_and_chapter.js";
import { createMostradorController } from "../../web/mostrador.js";
import { updateUI } from "../../web/i18n_ui.js";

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
    "bibleCoordinateCompassGrid", "sovereignCorpusLangBtn", "bibleLanguageAndRegisterDrawer",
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

  const shareSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_share.js"), "utf8");
  assert.equal(/sharePacksDetailsEl\?\.setAttribute\?\.\("hidden"/.test(shareSrc), false, "drawer_share.js must not hide #shareOfflinePacksDetails");

  const stageSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8");
  assert.match(stageSrc, /const isConcordanceTab = state\.activeCompassTab === "concordance"/, "stage_dom_bindings must enforce single active search results owner");

  const selectLangIdx = INDEX_HTML.indexOf('id="bibleSelectLang"');
  const selectLangSlice = INDEX_HTML.slice(selectLangIdx, INDEX_HTML.indexOf("</select>", selectLangIdx));
  assert.doesNotMatch(selectLangSlice, /<option\b/, "bibleSelectLang debe hidratarse dinámicamente sin 28 <option> fijas");
  assert.match(INDEX_HTML, /<dialog id="authenticityAuditDialog"[^>]*role="dialog"[^>]*aria-modal="true"/);
  assert.doesNotMatch(INDEX_HTML, /id="aboutGuidesVerifyDialog"/);

  const groupStart = INDEX_HTML.indexOf('class="felices-pdf-download-group"');
  const toggleCartaIdx = INDEX_HTML.indexOf('id="toggleCarta"');
  const linkBookletIdx = INDEX_HTML.indexOf('id="linkBooklet"');
  assert.ok(groupStart > 0 && toggleCartaIdx > groupStart && linkBookletIdx > toggleCartaIdx);
});
