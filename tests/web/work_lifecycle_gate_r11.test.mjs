import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  parseInitialRouteAndLocale,
  resolveDefaultCorpusLangForUi,
  serializeMostradorRouteQuery,
} from "../../web/mostrador/url_route_lens.js";
import { bootBrowserMostrador } from "../../web/mostrador.js";
import {
  WORK_LIFECYCLE,
  isWorkVisible,
  parsePreviewWorksParam,
  resolvePublicOrPreviewWork,
} from "../../web/mostrador/projection_contract.js";
import { projectSurfaceLayoutFromState } from "../../web/mostrador/surface_compositor.js";
import { SHELL_CORE_ASSETS as CORE_ROUTER_ASSETS } from "../../web/mostrador/sw_routing_core.js";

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
  assert.match(SW_SRC, /work_shell_router\.js/);
  const routerMod = await import("../../web/mostrador/work_shell_router.js");
  assert.equal(routerMod.resolveWorkShellDescriptor("evangelios").drawerAdapter.printMode, "booklet-4n");
  assert.equal(routerMod.resolveWorkShellDescriptor("biblia").sectionId, "bibleSovereignSection");
});

test("SLICE_EKO_EXIT_17: ui_capabilities intent_contracts max_hops<=2 and evangelios public", async () => {
  const { resolveCapabilityIntentLayer, INTENT_CAPABILITY_CONTRACT } = await import(
    "../../web/mostrador/dom_projection_contracts.js"
  );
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
  const { renderCascadeAndLadderHtml, renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar_renderers.js");
  assert.match(renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es" }), /data-ladder-ref="JHN\.1\.1"/);
  assert.match(renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] }), /id="workshopSubmitPanel"/);
  const { renderLocalizedFelicesPlateCardHtml } = await import("../../web/mostrador/felices_stage_controller.js");
  const faCard = renderLocalizedFelicesPlateCardHtml({ plateIndex: 2, lang: "fa", dir: "rtl", uiLocale: "es" });
  assert.match(faCard, /data-active-lang-pill="true"><bdi>[^<]*FA<\/bdi>/);
  const i18nSrc = fs.readFileSync(path.join(REPO_ROOT, "web/i18n_ui.js"), "utf8");
  assert.match(i18nSrc, /im\.hidden=hideSpanishCover/);
});
