import { describe, it } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { gzipSync } from "node:zlib";

import { ensureSupportedLocaleAssetsLoaded, loadSeBridgeIndexSingleFlight } from "../../web/mostrador/language_capability_core.js";
import { STATUS, createDataLayer } from "../../web/mostrador/data_layer.js";
import { ensureVehicularBridgesLoaded, resolveRegionalBridgeLanguage21 } from "../../web/mostrador/bridge_and_chapter.js";
import { indexRegionShards, searchLanguages } from "../../web/mostrador/lang_funnel.js";
import { lookupSeBridgeForIso } from "../../web/mostrador/se_bridge_core.js";
import { bindCorpusPolyglotAndUiPreferences, renderScriptureEarthBridgeBannerHtml } from "../../web/mostrador/polyglot_picker_view.js";
import { renderProgressiveTwoStrataDiglossicBridge } from "../../web/mostrador/diglossic_chapter_renderer.js";
import { renderMostradorViewportFromState } from "../../web/mostrador/mostrador_viewport_dose1.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function diskJsonSource(requestedLog = []) {
  return {
    async getJson(rel) {
      requestedLog.push(rel);
      const p = path.join(REPO_ROOT, "web", rel);
      if (fs.existsSync(p)) {
        return JSON.parse(fs.readFileSync(p, "utf8"));
      }
      throw new Error(`Unexpected 404 for ${rel}`);
    },
    async getBytes() { return null; },
  };
}

describe("OLA-LC1 E2E Oracle: unhosted language journey (tzh, hch/Wixarika, amh)", () => {
  it("D6_LC_zero_404_specs_for_unhosted_catalog_languages_tzh_hch_amh", async () => {
    const requestedUrls = [];
    const instrumentedFetch = async (url) => {
      requestedUrls.push(String(url));
      const rel = String(url).replace(/^\.?\//, "");
      const diskPath = path.join(REPO_ROOT, "web", rel);
      if (!fs.existsSync(diskPath)) {
        throw new Error(`Unexpected speculative 404 fetch: ${url}`);
      }
      return { ok: true, json: async () => JSON.parse(fs.readFileSync(diskPath, "utf8")) };
    };

    const dlReqs = [];
    const layer = createDataLayer({ source: diskJsonSource(dlReqs), cacheLimit: 16 });
    for (const iso of ["tzh", "hch", "amh"]) {
      await ensureSupportedLocaleAssetsLoaded({
        loc: iso,
        uiCache: new Map(),
        felicesCache: new Map(),
        fetchImpl: instrumentedFetch,
      });
      const bn = await layer.loadBookNames(iso);
      const ui = await layer.loadUiCatalog(iso);
      assert.equal(bn, null);
      assert.equal(ui, null);
    }

    const forbidden = /(?:i18n|felices|book_names)\/(?:tzh|hch|amh)\.json/;
    for (const u of [...requestedUrls, ...dlReqs]) {
      assert.doesNotMatch(u, forbidden, `Speculative 404 request detected: ${u}`);
    }
  });

  it("D3_D5_D7_single_flight_amh_english_bridge_and_reader_se_banner_continuity", async () => {
    const seIndexPath = path.join(REPO_ROOT, "web/data/se_bridge_index.json");
    const vbPath = path.join(REPO_ROOT, "web/data/vehicular_bridges.json");
    const shards = Array.from({ length: 12 }, (_, idx) => {
      const f = path.join(REPO_ROOT, `web/shards/region_${String(idx + 1).padStart(2, "0")}.json`);
      return JSON.parse(fs.readFileSync(f, "utf8"));
    });
    const regionIdx = indexRegionShards(shards, { languages: [] });
    assert.ok(searchLanguages(regionIdx, "Wixarika").some((x) => x.iso639_3 === "hch"));

    let seFetches = 0;
    const seFetch = async () => {
      seFetches += 1;
      await new Promise((r) => setTimeout(r, 10));
      return { ok: true, json: async () => JSON.parse(fs.readFileSync(seIndexPath, "utf8")) };
    };
    const batch = await Promise.all(Array.from({ length: 6 }, () => loadSeBridgeIndexSingleFlight(seFetch)));
    assert.equal(seFetches, 1);
    const seIdx = batch[0];

    await ensureVehicularBridgesLoaded(async () => ({
      ok: true,
      json: async () => JSON.parse(fs.readFileSync(vbPath, "utf8")),
    }));
    const amhBridge = resolveRegionalBridgeLanguage21({ lang: "amh" });
    assert.equal(amhBridge.code, "en");
    assert.notEqual(amhBridge.code, "fr");

    const expectedIdx = { tzh: "179", hch: "60", amh: "639" };
    for (const iso of ["tzh", "hch", "amh"]) {
      const match = lookupSeBridgeForIso(seIdx, iso, { uiLocale: "es", regime: "R1", ooniSeStatus: "ok" });
      const banner = renderScriptureEarthBridgeBannerHtml(match, { uiLocale: "es", langLabel: iso.toUpperCase() });
      assert.match(banner, new RegExp(`https://scriptureearth\\.org/00spa\\.php\\?idx=${expectedIdx[iso]}`));

      const viewport = {
        attributes: {},
        innerHTML: "",
        setAttribute(k, v) { this.attributes[k] = String(v); },
        querySelector() { return null; },
      };
      renderMostradorViewportFromState({
        state: {
          book: "JHN",
          chapter: 1,
          verse: 1,
          lang: iso,
          uiLocale: "es",
          register: "normal",
          lastNavResult: { status: STATUS.UNAVAILABLE, reason: "pack_not_found", chapter: null },
          lastSeBridgeBannerHtml: banner,
          lastDiglossicBridgeHtml: "",
        },
        escapeHtml: (s) => String(s),
        getEl: (id) => (id === "bibleVerseViewport" ? viewport : null),
        targetDoc: null,
        i18nInstance: { locale: "es", t: (k) => k },
        force: true,
      });
      assert.match(viewport.innerHTML, /data-se-bridge-reader-banner="true"/);
      assert.match(viewport.innerHTML, new RegExp(`00spa\\.php\\?idx=${expectedIdx[iso]}`));
    }
  });

  it("D8_D9_D4_humanized_gmis_summary_css_containment_and_263_labels", async () => {
    const html = renderProgressiveTwoStrataDiglossicBridge({
      lang: "tzh",
      book: "JHN",
      chapter: 1,
      selectedVerse: 1,
      register: "normal",
      sovereignTier: "TIER_4_GMIS_CELF250",
      macroRegion: 1,
      bridgeVerses: { "1": "En el principio era el Verbo.", "3": "Todas las cosas por él fueron hechas." },
      gmisRows: [
        {
          verse: 1,
          c05_orig_text: "Ἐν ἀρχῇ",
          c08_morph_code: "PREP N-DSF",
          c13_nsm_65: "NSM_65:LN:67.65;CONCEPTICON:1505_BEGINNING|EVENT ACTION( )|SDBH:006642001001000|PRIM:TIEMPO CUANDO HAY LUZ[G0746]|CLICS3:START~BEGIN",
        },
        {
          verse: 3,
          c05_orig_text: "πάντα",
          c08_morph_code: "CONJ",
          c13_nsm_65: "FUNC:PREP|FUNC:CONJ|FUNC:REL",
        },
      ],
    });
    assert.match(html, /data-maternal-stratum="GMIS_SCAFFOLD"/);
    assert.match(html, /data-epistemic-honesty="ZERO_SYNTHETIC_BIBLE"/);
    const summaries = [...html.matchAll(/<summary[^>]*diglossic-foveal-summary[^>]*>([\s\S]*?)<\/summary>/g)].map((m) => m[1]);
    assert.equal(summaries.length, 2, "Both verse 1 and verse 3 summaries must render");
    assert.match(summaries[0], /Tiempo cuando hay luz/);
    assert.doesNotMatch(
      summaries[0],
      /(?:NSM_65:|CONCEPTICON:|SDBH:|LN:\d|MACULA:|PRIM:|CLICS3:|FUNC:|EVENT\s+ACTION|OBJECT\s+SUBSTANCE|BEGINNING)/i,
    );
    assert.match(summaries[1], /Borrador comunitario/);
    assert.doesNotMatch(summaries[1], /FUNC:/i);

    const drawer = {
      open: true,
      attrs: {},
      removeAttribute(k) { delete this.attrs[k]; },
      addEventListener() {},
    };
    const corpusBtn = {
      attrs: { "aria-expanded": "true" },
      setAttribute(k, v) { this.attrs[k] = String(v); },
    };
    let hostClickHandler = null;
    const windowHost = {
      addEventListener(ev, fn) { if (ev === "click") hostClickHandler = fn; },
    };
    let navigatedLang = null;
    const els = {
      languagePickerDialog: drawer,
      bibleLanguageAndRegisterDrawer: drawer,
      sovereignCorpusLangBtn: corpusBtn,
      polyglotRecycledListHost: windowHost,
    };
    bindCorpusPolyglotAndUiPreferences({
      state: { activeWork: "biblia", lang: "es", uiLocale: "es", register: "normal", _packs24HydratedFromManifest: true },
      dataLayer: null,
      targetDoc: {},
      getEl: (id) => els[id] || null,
      navigate: async ({ lang }) => { navigatedLang = lang; },
    });
    assert.equal(typeof hostClickHandler, "function");
    await hostClickHandler({ target: { getAttribute: (k) => (k === "data-corpus-lang" ? "tzh" : null) } });
    assert.equal(navigatedLang, "tzh");
    assert.equal(drawer.open, false);
    assert.equal(corpusBtn.attrs["aria-expanded"], "false");

    const css = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");
    assert.ok(gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length <= 12288);
    assert.match(css, /\.diglossic-parallel-row>\*[^}]*min-width:0/);
    assert.match(css, /overflow-wrap:anywhere/);

    const esJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/es.json"), "utf8"));
    const enJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/en.json"), "utf8"));
    assert.match(esJson.messages["corpus.verified.heading"], /\(262\)/);
    assert.match(enJson.messages["corpus.verified.heading"], /\(262\)/);
    assert.doesNotMatch(esJson.messages["corpus.verified.heading"], /\(100\)/);
  });
});
