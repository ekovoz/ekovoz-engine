import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  parseInitialRouteAndLocale,
  resolveDefaultCorpusLangForUi,
  serializeMostradorRouteQuery,
} from "../../web/mostrador/evangelios.js";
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

test("SLICE_R11_01: WORK_LIFECYCLE declara evangelios=draft y ?preview=1 solo desbloquea borradores explícitos", () => {
  assert.equal(Object.isFrozen(WORK_LIFECYCLE), true);
  assert.equal(WORK_LIFECYCLE.biblia, "public");
  assert.equal(WORK_LIFECYCLE.felices, "public");
  assert.equal(WORK_LIFECYCLE.evangelios, "draft");

  assert.deepEqual(parsePreviewWorksParam(""), []);
  assert.deepEqual(parsePreviewWorksParam("0"), []);
  assert.deepEqual(parsePreviewWorksParam("1"), ["evangelios"]);
  assert.deepEqual(parsePreviewWorksParam("true"), ["evangelios"]);
  assert.deepEqual(parsePreviewWorksParam("evangelios,unknown"), ["evangelios"]);

  assert.equal(isWorkVisible("biblia", {}), true);
  assert.equal(isWorkVisible("felices", {}), true);
  assert.equal(isWorkVisible("evangelios", {}), false);
  assert.equal(isWorkVisible("evangelios", { previewWorks: ["evangelios"] }), true);
  assert.equal(isWorkVisible("evangelios", { preview: "1" }), true);

  assert.equal(resolvePublicOrPreviewWork("evangelios", {}), "biblia");
  assert.equal(resolvePublicOrPreviewWork("evangelios", { previewWorks: ["evangelios"] }), "evangelios");
});

test("SLICE_R11_02: Router degrada ?work=evangelios sin ?preview=1 hacia biblia y permite ?preview=1", () => {
  const blocked = parseInitialRouteAndLocale({
    search: "?work=evangelios&week=s01&lang=es&ui=es",
  });
  assert.equal(blocked.work, "biblia");
  assert.equal(blocked.blockedDraftWork, "evangelios");
  assert.equal(blocked.degradedWeek, "s01");
  assert.equal(blocked.week, null);

  const allowed = parseInitialRouteAndLocale({
    search: "?work=evangelios&preview=1&week=s08&lang=es&ui=es",
  });
  assert.equal(allowed.work, "evangelios");
  assert.equal(allowed.blockedDraftWork, null);
  assert.equal(allowed.week, "s08");

  const serPublic = serializeMostradorRouteQuery({
    activeWork: "evangelios",
    evangeliosWeekId: "s08",
    lang: "es",
    uiLocale: "es",
    book: "MAT",
    chapter: 5,
    verse: 3,
  });
  assert.match(serPublic, /work=biblia/);
  assert.doesNotMatch(serPublic, /preview=/);

  const serPreview = serializeMostradorRouteQuery({
    activeWork: "evangelios",
    previewWorks: ["evangelios"],
    previewParam: "1",
    evangeliosWeekId: "s08",
    lang: "es",
    uiLocale: "es",
    book: "MAT",
    chapter: 5,
    verse: 3,
  });
  assert.match(serPreview, /work=evangelios/);
  assert.match(serPreview, /preview=1/);
  assert.match(serPreview, /week=s08/);
});

test("SLICE_R11_03: HTML estatico oculta #tabWorkEvangelios y accesos gn/quc sin ?preview=1", () => {
  assert.match(INDEX_HTML, /<button[^>]*id="tabWorkEvangelios"[^>]*\bhidden\b/);
  assert.match(INDEX_HTML, /<button[^>]*id="quickWorkLangGn"[^>]*\bhidden\b/);
  assert.match(INDEX_HTML, /<button[^>]*id="quickWorkLangQuc"[^>]*\bhidden\b/);
  assert.match(INDEX_HTML, /<option value="gn"[^>]*data-work-scope="evangelios"[^>]*\bhidden\b/);
  assert.match(INDEX_HTML, /id="evangeliosDraftPreviewBadge"[^>]*\bhidden\b/);

  const mkEl = (id, scoped = false) => ({
    id,
    hidden: false,
    disabled: false,
    textContent: "",
    attrs: scoped ? { "data-work-scope": "evangelios" } : {},
    setAttribute(k, v) {
      this.attrs[k] = String(v);
    },
    getAttribute(k) {
      return this.attrs[k] ?? null;
    },
  });

  const scopedNodes = [
    mkEl("quickWorkLangGn", true),
    mkEl("quickWorkLangQuc", true),
    mkEl("optGn", true),
  ];
  const nodeMap = new Map([
    ["bibleSovereignSection", mkEl("bibleSovereignSection")],
    ["felicesSovereignSection", mkEl("felicesSovereignSection")],
    ["evangeliosSovereignSection", mkEl("evangeliosSovereignSection")],
    ["tabWorkEvangelios", mkEl("tabWorkEvangelios")],
    ["evangeliosDraftPreviewBadge", mkEl("evangeliosDraftPreviewBadge")],
  ]);
  const mockDoc = {
    documentElement: mkEl("html"),
    body: mkEl("body"),
    getElementById: (id) => nodeMap.get(id) || null,
    querySelectorAll: (sel) => (sel === '[data-work-scope="evangelios"]' ? scopedNodes : []),
  };

  projectSurfaceLayoutFromState({ activeWork: "evangelios", previewWorks: [], uiLocale: "es" }, mockDoc);
  assert.equal(nodeMap.get("tabWorkEvangelios").hidden, true);
  assert.equal(nodeMap.get("evangeliosSovereignSection").hidden, true);
  assert.equal(nodeMap.get("bibleSovereignSection").hidden, false);
  assert.equal(nodeMap.get("evangeliosDraftPreviewBadge").hidden, true);
  assert.equal(scopedNodes.every((n) => n.hidden && n.disabled), true);

  projectSurfaceLayoutFromState({ activeWork: "evangelios", previewWorks: ["evangelios"], uiLocale: "es" }, mockDoc);
  assert.equal(nodeMap.get("tabWorkEvangelios").hidden, false);
  assert.equal(nodeMap.get("evangeliosSovereignSection").hidden, false);
  assert.equal(nodeMap.get("bibleSovereignSection").hidden, true);
  assert.equal(nodeMap.get("evangeliosDraftPreviewBadge").hidden, false);
  assert.match(nodeMap.get("evangeliosDraftPreviewBadge").textContent, /Borrador/i);
  assert.equal(scopedNodes.every((n) => !n.hidden && !n.disabled), true);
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

  const mkMockWin = (navigatorLanguages) => {
    const attrs = { lang: "en" };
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
});

test("SLICE_R11_04: SW sirve /data/evangelios/corpus.json bajo demanda sin inflar precache inicial y conserva /mostrador/evangelios.js", () => {
  assert.equal(CORE_ROUTER_ASSETS.includes("/data/evangelios/corpus.json"), false);
  assert.equal(CORE_ROUTER_ASSETS.includes("/mostrador/evangelios.js"), true);
  assert.equal(SW_SRC.includes('"/data/evangelios/corpus.json"'), false);
  assert.equal(SW_SRC.includes('"/mostrador/evangelios.js"'), true);
});

test("SLICE_EKO_EXIT_17: ui_capabilities intent_contracts max_hops<=2 and evangelios draft intact", async () => {
  const { resolveCapabilityIntentLayer, INTENT_CAPABILITY_CONTRACT } = await import(
    "../../web/mostrador/dom_projection_contracts.js"
  );
  assert.ok(INTENT_CAPABILITY_CONTRACT.exit_print.maxHops <= 2);
  assert.equal(resolveCapabilityIntentLayer("share").sheet, "share");
  assert.equal(WORK_LIFECYCLE.evangelios, "draft");
  const caps = fs.readFileSync(path.join(REPO_ROOT, "web/ui_capabilities.toml"), "utf8");
  assert.match(caps, /\[intent_contracts\][\s\S]*max_hops\s*=\s*2/);
});

test("SLICE_EKO_HIG3_12: computeSisterWorksCascade enforces R11 gate unless evangelios is in previewWorks", async () => {
  const { computeSisterWorksCascade } = await import("../../web/mostrador/mejorar_locks_pda.js");
  const publicCascade = computeSisterWorksCascade({ strongId: "H0430", previewWorks: [] });
  assert.equal(publicCascade.sisterWorks.some((w) => w.workId === "evangelios"), false);
  const previewCascade = computeSisterWorksCascade({ strongId: "H0430", previewWorks: ["evangelios"] });
  assert.equal(previewCascade.sisterWorks.some((w) => w.workId === "evangelios"), true);
  const { renderCascadeAndLadderHtml, renderWorkshopSubmitTrayHtml } = await import("../../web/mostrador/mejorar_renderers.js");
  assert.doesNotMatch(renderCascadeAndLadderHtml({ lang: "es", uiLocale: "es" }), /Evangelios/);
  assert.match(renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [] }), /id="workshopSubmitPanel"/);
  const { renderLocalizedFelicesPlateCardHtml } = await import("../../web/mostrador/felices_stage_controller.js");
  const faCard = renderLocalizedFelicesPlateCardHtml({ plateIndex: 2, lang: "fa", dir: "rtl", uiLocale: "es" });
  assert.match(faCard, /data-active-lang-pill="true"><bdi>[^<]*FA<\/bdi>/);
  const i18nSrc = fs.readFileSync(path.join(REPO_ROOT, "web/i18n_ui.js"), "utf8");
  assert.match(i18nSrc, /im\.hidden=false/);
});
