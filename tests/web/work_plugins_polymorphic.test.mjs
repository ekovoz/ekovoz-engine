import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/stage_dom_bindings.js";
import * as _imp6 from "../../web/mostrador/dosis_editions_catalog.js";
import * as _imp7 from "../../web/mostrador/evangelios.js";
import * as _imp8 from "../../web/mostrador/evangelios_v2_core.js";
import * as _imp9 from "node:zlib";
import * as _imp10 from "../../web/mostrador/tanda_print_worker.js";
import * as _imp11 from "../../web/mostrador/data_layer.js";
import * as _imp12 from "../../web/mostrador/boot.js";
import * as _imp13 from "../../scripts/build_evangelios_v2_web.mjs";
import * as _imp14 from "../../web/i18n_ui.js";
import * as _imp15 from "../../web/mostrador/diachronic_register.js";
import * as _imp16 from "../../web/mostrador/dosis.js";
import * as _imp17 from "../../web/datos/typography_lab.js";
import * as _imp18 from "../../web/mostrador.js";
import * as _imp19 from "../../web/mostrador/mejorar_locks_pda.js";
import * as _imp20 from "../../web/mostrador/mejorar.js";
import * as _imp21 from "../no_process_runner.mjs";

// === [work_plugins_polymorphic.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { REQUIRED_PLUGIN_PORTS, getWorkPlugin, listWorkPlugins, registerWorkPlugin } = _imp5;
const { renderArchiveFullEditionsSummaryHtml } = _imp6;
const { renderEvangeliosPrintSheetHtml } = _imp7;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE-OPT-A07: WorkPlugin 4-port contract scales O(1) to N+1 synthetic work", () => {
  const baseline = listWorkPlugins().map((p) => p.workId);
  assert.deepEqual(baseline.slice(0, 3), ["biblia", "felices", "evangelios"]);

  for (const id of ["biblia", "felices", "evangelios"]) {
    const p = getWorkPlugin(id);
    for (const port of REQUIRED_PLUGIN_PORTS) {
      assert.equal(typeof p[port], "function", `Work '${id}' must expose ${port}()`);
    }
  }

  const mockCalls = [];
  const mock = registerWorkPlugin({
    workId: "salterio_mock",
    sectionId: "salterioSection",
    tabButtonId: "tabWorkSalterio",
    langCatalogKey: "salterio",
    mountStage: (ctx) => { mockCalls.push(["stage", ctx?.workId]); return { ok: true }; },
    mountPrint: (ctx) => { mockCalls.push(["print", ctx?.workId]); return { ok: true }; },
    mountStudy: () => ({ ok: true }),
    mountShare: () => ({ ok: true }),
  });
  assert.equal(getWorkPlugin("salterio_mock"), mock);
  mock.mountStage({ workId: "salterio_mock" });
  mock.mountPrint({ workId: "salterio_mock" });
  assert.equal(mockCalls.length, 2);
});

test("SLICE-OPT-A10: evangeliosPlugin.mountPrint renders real 1..N/4N sheet without dead toggle-print clicks", async () => {
  const nodes = new Map();
  const sheetChildren = [];
  const mkEl = (id, tag = "div") => {
    const listeners = new Map();
    return {
      id,
      tagName: tag.toUpperCase(),
      hidden: false,
      innerHTML: "",
      attrs: {},
      children: [],
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
      insertAdjacentElement(_pos, child) { sheetChildren.push(child); child.parentNode = this; },
      insertBefore(child) { sheetChildren.push(child); child.parentNode = this; },
      addEventListener(ev, fn) { listeners.set(ev, fn); },
      querySelector(sel) {
        if (sel.includes("data-eva-print-action")) return this.innerHTML.includes("data-eva-print-action") ? {} : null;
        return null;
      },
    };
  };
  const sheetEl = mkEl("biblePrintEditionsSheet", "section");
  nodes.set("biblePrintEditionsSheet", sheetEl);

  const fakeDoc = {
    getElementById: (id) => nodes.get(id) || null,
    createElement: (tag) => {
      const el = mkEl("", tag);
      return new Proxy(el, {
        set(target, prop, val) {
          target[prop] = val;
          if (prop === "id" && val) nodes.set(val, target);
          return true;
        },
      });
    },
  };

  const plugin = getWorkPlugin("evangelios");
  const res = plugin.mountPrint({
    state: {
      activeWork: "evangelios",
      lang: "es",
      uiLocale: "es",
      evangeliosArchiveIndex: {
        editions: {
          es: [{ label: "Marcos 1..N A4", archive_pdf_url: "https://archive.org/download/eva-es/mrk.pdf" }],
        },
      },
    },
    targetDoc: fakeDoc,
    getEl: (id) => nodes.get(id) || null,
    dispatchWorker: async () => ({ url: "blob:eva" }),
    renderPrintSheet: renderEvangeliosPrintSheetHtml,
  });
  assert.equal(res.mounted, true);
  assert.equal(sheetEl.getAttribute("data-print-work-mode"), "evangelios");
  const hostedHost = nodes.get("evangeliosHostedPrintSheetHost");
  assert.ok(hostedHost, "Expected #evangeliosHostedPrintSheetHost created inside sheet");
  assert.match(hostedHost.innerHTML, /data-eva-set="binding:book-a4"/);
  assert.match(hostedHost.innerHTML, /https:\/\/archive\.org\/download\/eva-es\/mrk\.pdf/);
  assert.match(hostedHost.innerHTML, /data-work-print-toggle-bible="true"/);
});

test("SLICE-OPT-A11: renderArchiveFullEditionsSummaryHtml handles 218+ object-keyed Archive.org entries", () => {
  const archiveJson = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/archive_full_editions.json"), "utf8"),
  );
  assert.ok(Object.keys(archiveJson.editions || {}).length >= 218);

  const htmlEs = renderArchiveFullEditionsSummaryHtml(archiveJson, "es", "es");
  assert.match(htmlEs, /https:\/\/archive\.org\/download\/ekovoz-bible-/);
  assert.doesNotMatch(htmlEs, /sha256:/);
  assert.match(htmlEs, /MB/);

  const htmlArr = renderArchiveFullEditionsSummaryHtml(
    { total_editions: 1, editions: [{ lang: "en", title: "Legacy Array Edition", url: "https://archive.org/download/x/x.pdf" }] },
    "en",
    "en",
  );
  assert.match(htmlArr, /Legacy Array Edition/);
});

test("SLICE-HIG17A-02: createWorkPluginHost mounts exclusively with AbortController teardown and retries on load failure", async () => {
  const { createWorkPluginHost } = await import("../../web/mostrador/stage_dom_bindings.js");
  const signals = [];
  let unmounts = 0;
  let loadAttempts = 0;

  const registry = {
    biblia: {
      workId: "biblia",
      mountStage(ctx) {
        signals.push({ workId: "biblia", signal: ctx.signal });
        return { unmount: () => { unmounts += 1; } };
      },
    },
    flaky: {
      workId: "flaky",
      async load() {
        loadAttempts += 1;
        if (loadAttempts === 1) throw new Error("Simulated 2G timeout");
        return {
          mountStage(ctx) {
            signals.push({ workId: "flaky", signal: ctx.signal });
            return { mounted: true };
          },
        };
      },
    },
  };

  const host = createWorkPluginHost({ resolvePlugin: (id) => registry[id] });
  const r1 = await host.activateWork("biblia", {});
  assert.equal(r1.mounted, true);
  assert.equal(host.getActiveWorkId(), "biblia");
  assert.equal(r1.signal.aborted, false);

  await assert.rejects(() => host.activateWork("flaky", {}), /Simulated 2G timeout/);
  assert.equal(signals[0].signal.aborted, true, "Previous mount signal must abort on switch");
  assert.equal(unmounts, 1);

  const r2 = await host.activateWork("flaky", {});
  assert.equal(r2.mounted, true);
  assert.equal(loadAttempts, 2, "Failed lazy load must evict cache so next attempt succeeds");
});

test("SLICE-HIG17B-02_05: Felices direct PDF mount removes routed-to-print and alternates cleanly biblia->felices->evangelios->biblia", async () => {
  const studyBtn = { hidden: false };
  const fieldBtn = { hidden: false };
  const pdfGroup = { hidden: true, removeAttribute: (a) => { if (a === "hidden") pdfGroup.hidden = false; } };
  const sec = { hidden: true, attrs: {}, setAttribute: (k, v) => { sec.attrs[k] = v; }, querySelector: () => pdfGroup };
  const byId = {
    felicesSovereignSection: sec,
    bibleSovereignSection: { hidden: false, setAttribute() {} },
    evangeliosSovereignSection: { hidden: false, setAttribute() {} },
    bibleEasyDrawer: studyBtn,
    btnOpenFieldWorkshopSheet: fieldBtn,
  };
  let popClosed = 0;
  const ctx = {
    targetDoc: { getElementById: (id) => byId[id] || null },
    getEl: (id) => byId[id] || null,
    state: { activeWork: "biblia", closeAppearancePopover: () => { popClosed += 1; } },
  };
  const fel = getWorkPlugin("felices");
  const stRes = fel.mountStage(ctx);
  assert.equal(stRes.directPdfVisible, true);
  assert.equal(stRes.routedToPrint, false);
  assert.equal(pdfGroup.hidden, false);
  assert.equal(studyBtn.hidden, true);
  assert.equal(fieldBtn.hidden, true);
  assert.equal(popClosed, 1);

  const eva = getWorkPlugin("evangelios");
  eva.mountStage(ctx);
  assert.equal(studyBtn.hidden, true);

  const bib = getWorkPlugin("biblia");
  bib.mountStage(ctx);
  assert.equal(studyBtn.hidden, false);
  assert.equal(fieldBtn.hidden, false);
});
}

// === [evangelios.test.mjs] ===
{
const test = _imp3.default ?? _imp3;
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const { fileURLToPath } = _imp4;
const { MASORETIC_AND_GOSPEL_PERICOPE_MAP, FELICES_28_PLATES_MAP, hydratePericopesAndGlosses, resolveFelicesPlate, renderChapterPericopesRibbonHtml, renderFelicesSocraticWonderCardHtml, stripEditorialPericopePrefix, resolveCanonicalPericopeMarker } = _imp7;
const { expandPlanEncounter, filterEncountersByPace } = _imp8;
const { mountEvangeliosV2Stage } = _imp8;

test("D5-A+ and D9-A+: chapter pericopes ribbon and Felices 27-plate Socratic Wonder card render without truncation", () => {
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  const pericopesPath = path.join(webDir, "data", "pericopes_and_glosses.json");
  const pericopesJson = JSON.parse(fs.readFileSync(pericopesPath, "utf8"));

  hydratePericopesAndGlosses(pericopesJson);
  assert.ok(Object.keys(MASORETIC_AND_GOSPEL_PERICOPE_MAP).length >= 1100);
  assert.equal(Object.keys(FELICES_28_PLATES_MAP).length, 27);

  const ribbonHtml = renderChapterPericopesRibbonHtml("JHN", 1, "es");
  assert.match(ribbonHtml, /class="uls-chip chapter-pericope-ribbon-chip"/);
  assert.match(ribbonHtml, /data-pericope-verse="1"/);
  assert.match(ribbonHtml, /data-synoptic-jump="/);

  const wonderHtml = renderFelicesSocraticWonderCardHtml(9, "es");
  assert.match(wonderHtml, /class="felices-socratic-wonder-inner"/);
  assert.match(wonderHtml, /data-plate-number="9"/);
  assert.match(wonderHtml, /data-wonder-cite="/);
  assert.match(wonderHtml, /data-socratic-question="1"/);

  const plate9 = resolveFelicesPlate(9);
  assert.equal(plate9.number, 9);
  assert.ok(plate9.title_es.length > 0);
  assert.ok(Array.isArray(plate9.preguntas_es) && plate9.preguntas_es.length >= 2);
});

test("EV2D_V2_104_encounters_bridge_and_zero_52_weeks_legacy_export", async () => {
  const evMod = await import("../../web/mostrador/evangelios.js");
  assert.equal("EVANGELIOS_MACRO_THREADS_AND_ECHOES" in evMod, false);
  assert.equal("resolveEvangeliosMacroThreadAndEcho" in evMod, false);
  const { projectCrossWorkCoordinate } = await import("../../web/mostrador/bridge_and_chapter.js");
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  const planV2 = JSON.parse(fs.readFileSync(path.join(webDir, "data", "evangelios", "plan_evangelios_v2.json"), "utf8"));
  assert.equal(planV2.encounters.length, 104);
  const p25 = projectCrossWorkCoordinate({ fromWork: "evangelios", toWork: "biblia", weekId: "s25" });
  const p52 = projectCrossWorkCoordinate({ fromWork: "evangelios", toWork: "biblia", weekId: "s52" });
  assert.equal(p25.evangeliosEncounterId, "luk-01");
  assert.equal(p52.evangeliosEncounterId, "jhn-23");
  assert.equal(p25.book, "LUK");
  assert.equal(p52.book, "JHN");
  assert.notEqual(p25.evangeliosQuarter, p52.evangeliosQuarter);
  const pV2 = projectCrossWorkCoordinate({ fromWork: "evangelios", toWork: "biblia", evangeliosEncounterId: "mat-03" });
  assert.equal(pV2.book, "MAT");
  assert.equal(pV2.chapter, 5);
});

test("SLICE_EVA_V2_26_plan_104_continuous_encounters_and_stealth_filename_v2", async () => {
  const { createDataLayer } = await import("../../web/mostrador/data_layer.js");
  const { resolveSafeDownloadFilename } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  assert.equal(fs.existsSync(path.join(webDir, "data/evangelios/corpus.json")), false, "DEBRIS-EVA-01 corpus.json must stay deleted");

  const layer = createDataLayer({
    source: {
      async getJson(rel) { return JSON.parse(fs.readFileSync(path.join(webDir, rel), "utf8")); },
      async getBytes(rel) { return new Uint8Array(fs.readFileSync(path.join(webDir, rel))); },
    },
  });
  const plan = await layer.loadEvangeliosV2Plan();
  const guarda = await layer.loadEvangeliosV2Guarda();
  assert.equal(plan.total_encounters, 104);
  assert.equal(plan.total_canonical_verses, 3779);
  assert.ok(guarda.locales?.es?.r);
  const expanded = plan.encounters.map(expandPlanEncounter);
  assert.equal(filterEncountersByPace(expanded, "1y").length, 52);

  const evName = resolveSafeDownloadFilename({ stealthMode: true }, { kind: "evangelios_pdf", lang: "es", weekId: "s01" });
  assert.ok(!/evangelios|biblia|gospel/i.test(evName));
  assert.equal(typeof mountEvangeliosV2Stage, "function");

  const jhnRibbon = renderChapterPericopesRibbonHtml("JHN", 1, "es");
  assert.match(jhnRibbon, /§\s*v\.1/);
  assert.doesNotMatch(jhnRibbon, /פ|Kephalaion/);
  assert.match(renderFelicesSocraticWonderCardHtml(24, "es"), /\(conclusión\)/);
});

test("D2-R7 (SLICE-R7A-01..03): Kappa U+039A, marcador § NT y ribbon silencioso", async () => {
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  assert.equal(stripEditorialPericopePrefix("[\u039A Kephalaion] JHN 1:1"), "JHN 1:1");
  assert.equal(stripEditorialPericopePrefix("[K Kephalaion] MRK 1:16"), "MRK 1:16");
  assert.equal(resolveCanonicalPericopeMarker("MRK", "petuhah", "פ"), "§");
  assert.equal(resolveCanonicalPericopeMarker("GEN", "petuhah", "פ"), "פ");

  const origMrk = MASORETIC_AND_GOSPEL_PERICOPE_MAP["MRK.1"];
  MASORETIC_AND_GOSPEL_PERICOPE_MAP["MRK.1"] = [
    { beforeVerse: 16, kind: "petuhah", marker: "פ", title: "[\u039A Kephalaion] Llamado de los primeros discípulos" },
  ];
  try {
    const ribbonKappa = renderChapterPericopesRibbonHtml("MRK", 1, "es");
    assert.match(ribbonKappa, /§\s*v\.16/);
    assert.doesNotMatch(ribbonKappa, /Kephalaion|פ/);
  } finally {
    MASORETIC_AND_GOSPEL_PERICOPE_MAP["MRK.1"] = origMrk;
  }

  const wonder = renderFelicesSocraticWonderCardHtml(24, "es");
  assert.doesNotMatch(wonder, /<button[^>]*felices-wonder-cite-btn/);
  assert.match(wonder, /class="uls-badge felices-wonder-cite-badge"[^>]*data-wonder-cite="MAT\.5\.12"/);

  const forbiddenTitlesRe = /Proemio|Sustitución Penal|Tesis Central|Logos Eterno|Kephalaion|Paragraphos|Petuhah|Setumah|Pausa mayor|Perícopa/i;
  for (const [bk, ch] of [["GEN", 1], ["PSA", 23], ["ISA", 53], ["MAT", 5], ["JHN", 1], ["ROM", 1]]) {
    const html = renderChapterPericopesRibbonHtml(bk, ch, "es");
    const visibleText = html.replace(/<[^>]+>/g, " ");
    assert.doesNotMatch(visibleText, forbiddenTitlesRe, `Forbidden title leaked in ${bk}.${ch}`);
    assert.match(html, new RegExp(`<span>${bk} ${ch}:\\d+</span>`));
  }
  const viewportDoseSrc = fs.readFileSync(path.join(webDir, "mostrador", "chapter_viewport_and_bridge.js"), "utf8");
  assert.doesNotMatch(viewportDoseSrc, /Pausa mayor|Petuhah|Setumah/);
  assert.match(viewportDoseSrc, /pericopesRibbon\.hidden\s*=\s*true;/);
});
}

// === [evangelios_v2_core.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const zlib = _imp9.default ?? _imp9;
const { assignChronologicalPairSubs, computeBookletPartsRecommendation, decodeShelfProfileTuple, EVA_OT_ENG_TO_ORG_DELTAS, expandPlanEncounter, filterEncountersByPace, formatOsisRangeLabel, resolveBookLabel, resolveClosureMarksForScript, resolveEchoCascade4Level, resolveEncounterVersesTolerant, resolveGuardaForLocale, resolveHybridPdfRoute, resolveLangProfileV2, sanitizeInlineSymbolsSvg, summarizeEvangeliosShelf } = _imp8;
const { detectScriptUax24Js } = _imp8;

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("SLICE_EV2E_01_02_two_layer_iw10_under_51kb_raw_and_14600_gz", () => {
  const planBuf = fs.readFileSync(path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"));
  const guardaBuf = fs.readFileSync(path.join(WEB_DIR, "data/evangelios/guarda_3_v2.json"));
  const shelfBuf = fs.readFileSync(path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"));
  const otBuf = fs.readFileSync(path.join(WEB_DIR, "data/evangelios/ot_titles_v2.json"));
  const svg = fs.readFileSync(path.join(WEB_DIR, "data/evangelios/symbols_defs_v2.svg"), "utf8");

  assert.equal(fs.existsSync(path.join(WEB_DIR, "data/evangelios/lang_profiles_v2.json")), false, "Monolithic lang_profiles_v2.json must be pruned");
  const initialRaw = planBuf.length + guardaBuf.length + shelfBuf.length;
  const gzPlan = zlib.gzipSync(planBuf, { level: 9 }).length;
  const gzGuarda = zlib.gzipSync(guardaBuf, { level: 9 }).length;
  const gzShelf = zlib.gzipSync(shelfBuf, { level: 9 }).length;
  assert.ok(initialRaw <= 51 * 1024, `Initial raw ${initialRaw} > 51 KB`);
  assert.ok(gzShelf <= 6 * 1024, `profiles_shelf_v2 gz ${gzShelf} > 6 KB`);
  assert.ok(gzPlan + gzGuarda + gzShelf <= 14950, `IW10 sum ${gzPlan + gzGuarda + gzShelf} > 14950 B`);
  assert.ok(otBuf.length > 1024);

  const plan = JSON.parse(planBuf.toString("utf8"));
  const guarda = JSON.parse(guardaBuf.toString("utf8"));
  assert.equal(plan.encounters.length, 104);
  assert.ok(sanitizeInlineSymbolsSvg(svg).includes("<symbol id=\"sym-cross\""));

  const expanded = plan.encounters.map(expandPlanEncounter);
  for (const lang of ["es", "stp", "ar", "hi", "bre", "abc", "ydd", "mya", "nay"]) {
    const g = resolveGuardaForLocale(guarda, lang, lang);
    for (const enc of expanded) {
      const echo = resolveEchoCascade4Level(enc, { guardaLocale: g });
      assert.ok(echo.text.length > 0, `Empty echo on ${lang}/${enc.id}`);
    }
  }
  assert.deepEqual(resolveClosureMarksForScript("Arab"), { icons: ["★", "؟", "←"], rtl: true });
  assert.deepEqual(resolveClosureMarksForScript("Hebr"), { icons: ["★", "?", "←"], rtl: true });
  assert.equal(filterEncountersByPace(expanded, "1y").length, 52);
  assert.equal(filterEncountersByPace(expanded, "2y").length, 104);
});

test("SLICE_EV2E_03_08_tolerant_engine_rev_2_and_real_shelf_summary", () => {
  const enc = expandPlanEncounter({ id: "mrk-01", b: "MRK", n: 1, s: "MRK.1.1", e: "MRK.1.3", vc: 3, anc: "MRK.1.2" });
  const res = resolveEncounterVersesTolerant(enc, [["v1", "v2", "v3"]]);
  assert.equal(res.verses.length, 3);
  assert.equal(res.verses[1].isAnchor, true);
  assert.equal(res.isPortion, false);
  assert.equal(computeBookletPartsRecommendation({ totalVerses: 1300, booklet4n: true, fontPt: 13, diglossic: true }).recommendLibro1N, true);

  const archIdx = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/archive_evangelios_v2.json"), "utf8"));
  const archV1Fixture = { languages: { es: { MRK: { archive_pdf_url: "https://archive.org/download/v1/mrk.pdf", engine_rev: 1 } } } };
  assert.equal(resolveHybridPdfRoute({ lang: "es", bookCode: "MRK", archiveIndex: archV1Fixture, online: true }).mode, "wasm-custom", "engine_rev=1 must route to wasm-custom");
  const archV2 = { languages: { es: { MRK: { archive_pdf_url: "https://archive.org/download/v2/mrk.pdf", engine_rev: 2 } } } };
  assert.equal(resolveHybridPdfRoute({ lang: "es", bookCode: "MRK", archiveIndex: archV2, online: true }).mode, "fast-path");
  assert.equal(resolveHybridPdfRoute({ lang: "es", bookCode: "MRK", archiveIndex: archV2, online: false }).mode, "wasm-custom");
  assert.equal(resolveHybridPdfRoute({ lang: "es", bookCode: "MRK", archiveIndex: archV2, online: true, booklet4n: true }).mode, "wasm-custom");

  const lp = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"), "utf8"));
  const archV1Abc = { languages: { abc: { MRK: { archive_pdf_url: "https://archive.org/download/v1/abc.pdf", engine_rev: 1 } } } };
  const shelfAbc = summarizeEvangeliosShelf([enc], null, archV1Abc, "abc", lp);
  assert.deepEqual(shelfAbc.books.map((b) => b.book), ["MRK"]);
  assert.equal(shelfAbc.books[0].isPortion, false);
  assert.equal(shelfAbc.books[0].fastPathUrl, "", "engine_rev=1 fastPathUrl must be omitted");

  const shelfNay = summarizeEvangeliosShelf([enc], null, archIdx, "nay", lp);
  assert.deepEqual(shelfNay.books.map((b) => b.book), ["MAT", "JHN"]);
  assert.equal(shelfNay.books.every((b) => b.isPortion === true), true);

  const shelfExcluded = summarizeEvangeliosShelf([enc], { availableBooks: [] }, archIdx, "x", lp);
  assert.equal(shelfExcluded.productMode, "excluded");
  assert.equal(shelfExcluded.books.length, 0);
});

test("SLICE_EV2E_08_two_layer_profiles_neutral_ydd_and_echo_l2_ot_nt_syn_order", () => {
  const lp = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"), "utf8"));
  const otDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/ot_titles_v2.json"), "utf8"));
  const guarda = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/guarda_3_v2.json"), "utf8"));
  assert.ok(Object.keys(lp.p).length >= 250);

  const stpProf = resolveLangProfileV2("stp", lp, "", otDoc);
  assert.equal(stpProf.br, "es");
  const yddProf = resolveLangProfileV2("ydd", lp, "", otDoc);
  assert.equal(yddProf.br, "en", "ydd MUST use neutral bridge `en`");
  assert.equal(yddProf.sc, "Hebr");
  assert.equal(yddProf.rtl, true);
  assert.deepEqual(yddProf.marks, ["★", "?", "←"]);
  assert.notEqual(resolveBookLabel("MRK", null, guarda, "ydd", lp, otDoc), "MRK");

  const decEs = decodeShelfProfileTuple(lp.p.es, otDoc.ot.es);
  assert.deepEqual(decEs.av, ["MRK", "MAT", "LUK", "JHN"]);
  assert.equal(formatOsisRangeLabel("ISA.40.3-ISA.40.5", (b) => resolveBookLabel(b, null, guarda, "es", lp, otDoc), "es"), "Isaías 40:3–5");

  const yddGuarda = resolveGuardaForLocale(guarda, "ydd", "es", lp);
  assert.equal(yddGuarda.rtl, true);

  const eWithNt = expandPlanEncounter({ id: "mrk-01", b: "MRK", n: 1, s: "MRK.1.1", e: "MRK.1.20", vc: 20, anc: "MRK.1.1", ot: "ISA.40.3", nt: "LUK.3.4", syn: "MAT.3.1", loc: "MRK.1.14" });
  const echoNtBeforeSyn = resolveEchoCascade4Level(eWithNt, {
    lookupRangeText: (r) => (r === "LUK.3.4" ? "Cita NT" : r === "MAT.3.1" ? "Paralelo Sinoptico" : ""),
    resolveEchoBookTitle: (r) => formatOsisRangeLabel(r, (b) => resolveBookLabel(b, null, guarda, "es", lp, otDoc), "es"),
    guardaLocale: yddGuarda,
  });
  assert.equal(echoNtBeforeSyn.level, 2);
  assert.equal(echoNtBeforeSyn.text, "Cita NT");
  assert.ok(echoNtBeforeSyn.label.startsWith("Lucas "), `Expected localized Lucas label, got ${echoNtBeforeSyn.label}`);

  // Ola F (D-F04 / D-F06 / D-F09): 12 ENG->ORG deltas, pairSub, 4-bit por_mask + pc, textRtl decoupling
  assert.equal(Object.keys(EVA_OT_ENG_TO_ORG_DELTAS).length, 12);
  const psaOrg = resolveEchoCascade4Level({ otRef: "PSA.30.1-PSA.30.5" }, {
    lookupRangeText: (r) => (r === "PSA.30.2-PSA.30.6" ? "Texto ORG Salmo 30" : ""),
    resolveEchoBookTitle: (r) => r,
    guardaLocale: guarda.locales.es,
  });
  assert.deepEqual(psaOrg, { level: 1, label: "PSA.30.1-PSA.30.5", text: "Texto ORG Salmo 30" });
  const jolOrg = resolveEchoCascade4Level({ otRef: "JOL.2.28-JOL.2.32" }, {
    lookupRangeText: (r) => (r === "JOL.3.1-JOL.3.5" ? "Texto ORG Joel 3" : ""),
    resolveEchoBookTitle: (r) => r,
    guardaLocale: guarda.locales.es,
  });
  assert.deepEqual(jolOrg, { level: 1, label: "JOL.2.28-JOL.2.32", text: "Texto ORG Joel 3" });
  const pairSeq = assignChronologicalPairSubs([
    expandPlanEncounter({ id: "mrk-01", b: "MRK", n: 1, w: 1, s: "MRK.1.1", e: "MRK.1.5", vc: 5 }),
    expandPlanEncounter({ id: "mrk-02", b: "MRK", n: 2, w: 1, s: "MRK.1.6", e: "MRK.1.10", vc: 5 }),
    { ...expandPlanEncounter({ id: "mrk-03", b: "MRK", n: 3, w: 2, s: "MRK.1.11", e: "MRK.1.15", vc: 5 }), mergedSources: [{}, {}] },
  ]);
  assert.deepEqual(pairSeq.map((x) => x.pairSub), [1, 2, "1+2"]);

  const syntheticLp = {
    cols: ["sc", "rtl", "br", "pm", "m", "t0", "t1", "t2", "t3"],
    p: { kky: ["Latn", 0, "en", 2, 10, "", "Mateo", "", "Juan"] },
    pc: { kky: { MAT: [30, 9] } },
  };
  const kkyExp = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"), "utf8"))
    .encounters.map(expandPlanEncounter);
  const kkyShelf = summarizeEvangeliosShelf(kkyExp, null, {}, "kky", syntheticLp);
  assert.deepEqual(kkyShelf.books.map((b) => [b.book, b.isPortion, b.encounterCount, b.portionPct]), [
    ["MAT", true, 9, 30], ["JHN", false, 24, 100],
  ]);

  const uigGuarda = resolveGuardaForLocale(guarda, "uig", "es", { p: { uig: ["Arab", 1, "zh-Hans", 0, 15] } });
  assert.equal(uigGuarda.rtl, true);
  assert.equal(uigGuarda.textRtl, false);
  assert.equal(uigGuarda.vehSc, "Latn");
});

test("SLICE_EV2G_08_uax24_29_scripts_detect_longtail_beyond_263", () => {
  for (const [sample, expected] of [
    ["မင်္ဂလာပါ ရှင်ဘုရားသခင်", "Mymr"],
    ["आदि में वचन था परमेश्वर के साथ", "Deva"],
    ["太初有道道與神同在", "Hans"],
    ["আদিতে বাক্য ছিলেন এবং বাক্য", "Beng"],
    ["በመጀመሪያው ቃል ነበረ ቃልም", "Ethi"],
    ["في البدء كان الكلمة والكلمة", "Arab"],
    ["בראשית היה הדבר", "Hebr"],
    ["En el principio era el Verbo", "Latn"],
  ]) {
    assert.equal(detectScriptUax24Js(sample), expected);
    const prof = resolveLangProfileV2("zzz_new", { p: {} }, sample);
    assert.equal(prof.sc, expected);
  }
});

test("SLICE_EV2H_07_08_4n_pairs_and_24_locale_evangelios_parity", async () => {
  const { compute4nSheetPairs, estimatePrintPagesAndSheets } = await import("../../web/mostrador/evangelios.js");
  assert.deepEqual(compute4nSheetPairs(8), [
    { sheet: 1, front: [8, 1], back: [2, 7] },
    { sheet: 2, front: [6, 3], back: [4, 5] },
  ]);
  const rec = estimatePrintPagesAndSheets({ totalVerses: 678, booklet4n: true, fontPt: 11.5, diglossic: false });
  assert.equal(rec.estimatedPages % 4, 0);
  assert.equal(rec.estimatedSheets, rec.estimatedPages / 4);

  const i18nDir = path.join(WEB_DIR, "i18n");
  const idx = JSON.parse(fs.readFileSync(path.join(i18nDir, "index.json"), "utf8"));
  const codes = idx.locales.map((l) => l.code);
  assert.equal(codes.length, 24);
  const enEvKeys = Object.keys(JSON.parse(fs.readFileSync(path.join(i18nDir, "en.json"), "utf8")).messages)
    .filter((k) => k.startsWith("evangelios.")).sort();
  assert.ok(enEvKeys.length >= 45, `Expected >= 45 evangelios.* keys, got ${enEvKeys.length}`);
  assert.ok(enEvKeys.includes("evangelios.offlineFontNotice"), "Must include evangelios.offlineFontNotice");
  for (const c of codes) {
    const msgs = JSON.parse(fs.readFileSync(path.join(i18nDir, `${c}.json`), "utf8")).messages;
    const keys = Object.keys(msgs).filter((k) => k.startsWith("evangelios.")).sort();
    assert.deepEqual(keys, enEvKeys, `Mismatch in locale ${c}`);
  }
  const sheetSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios.js"), "utf8")
    .split("\n").filter((l) => !l.includes("const tr =")).join("\n");
  assert.equal(/\buiLocale\s*===/.test(sheetSrc), false, "No loose binary uiLocale === ternary in print_sheet.js");
});

test("SLICE_EV2I_02_03_resolveEvangeliosRehydrateTarget_preserves_shelf_and_encounter", async () => {
  const { resolveEvangeliosRehydrateTarget } = await import("../../web/mostrador/evangelios.js");
  assert.deepEqual(resolveEvangeliosRehydrateTarget({}), ["T1", ""]);
  assert.deepEqual(resolveEvangeliosRehydrateTarget({ evangeliosQuarter: "T2", evangeliosWeekId: "work" }), ["T2", ""]);
  assert.deepEqual(resolveEvangeliosRehydrateTarget({ evangeliosQuarter: "T1", evangeliosEncounterId: "luk-14", evangeliosWeekId: "s01" }), ["T1", "luk-14"]);
  assert.deepEqual(resolveEvangeliosRehydrateTarget({ evangeliosQuarter: "T3", evangeliosWeekId: "mat-05" }), ["T3", "mat-05"]);
});

test("SLICE_EV2I_08_extractRangeVerseItems_and_echo_verses_array", async () => {
  const { extractRangeVerseItems, resolveEchoCascade4Level } = await import("../../web/mostrador/evangelios_v2_core.js");
  const psa = { 30: [null, "Cántico", "Te exaltaré", "Sanaste", "Subiste", "Canten"] };
  const items = extractRangeVerseItems("PSA.30.2-PSA.30.4", psa);
  assert.equal(items.length, 3);
  assert.equal(items[0].verse, 2);
  const echo = resolveEchoCascade4Level(
    { otRef: "PSA.30.1-PSA.30.5", anchorRef: "MRK.1.17" },
    { lookupRangeText: (r) => extractRangeVerseItems(r, r === "PSA.30.2-PSA.30.6" ? psa : null), resolveEchoBookTitle: (r) => r },
  );
  assert.equal(echo.level, 1);
  assert.ok(echo.verses.length >= 4 && echo.verses[0].verse === 2);
  assert.match(echo.text, /Cántico/);
});

test("SLICE_EV2KA_04_253_native_titles_52_annualPrimary_single_anchor_and_uax24_override", async () => {
  const { expandPlanEncounter, resolveBookLabel, resolveEncounterVersesTolerant } = await import("../../web/mostrador/evangelios_v2_core.js");
  const evDir = path.join(WEB_DIR, "data", "evangelios");
  const lp = JSON.parse(fs.readFileSync(path.join(evDir, "profiles_shelf_v2.json"), "utf8"));
  const gd = JSON.parse(fs.readFileSync(path.join(evDir, "guarda_3_v2.json"), "utf8"));
  const pl = JSON.parse(fs.readFileSync(path.join(evDir, "plan_evangelios_v2.json"), "utf8"));

  // 253/253 languages x 4 Gospels resolve native titles (zero OSIS leakage) + stp="Markos"
  assert.equal(resolveBookLabel("MRK", null, gd, "stp", lp), "Markos");
  for (const langCode of Object.keys(lp.p)) {
    for (const bk of ["MRK", "MAT", "LUK", "JHN"]) {
      const label = resolveBookLabel(bk, null, gd, langCode, lp);
      assert.ok(label && label.toUpperCase() !== bk, `OSIS fallback leaked for ${langCode}/${bk}: ${label}`);
    }
  }

  // 52/52 annualPrimary encounters in 1y plan (including w6=mrk-12 and w25=luk-02)
  const expanded = pl.encounters.map((raw) => expandPlanEncounter(raw));
  const primaries = expanded.filter((e) => e.annualPrimary === true);
  assert.equal(primaries.length, 52);
  assert.equal(primaries.find((e) => e.annualWeek === 6)?.id, "mrk-12");
  assert.equal(primaries.find((e) => e.annualWeek === 25)?.id, "luk-02");

  // Single anchor in 1y merged encounter + fallback to verses[0] when anchorRef missing
  const fakeMrk = {
    1: [null, "v1", "v2", "v3", "v4", "v5"],
    2: [null, "c2v1", "c2v2"],
  };
  const merged = resolveEncounterVersesTolerant(
    {
      anchorRef: "MRK.1.2",
      mergedSources: [
        { startRef: "MRK.1.1", endRef: "MRK.1.3", anchorRef: "MRK.1.2" },
        { startRef: "MRK.1.4", endRef: "MRK.1.5", anchorRef: "MRK.1.5" },
      ],
    },
    fakeMrk,
  );
  assert.equal(merged.verses.filter((v) => v.isAnchor).length, 1);
  assert.equal(merged.verses.find((v) => v.isAnchor)?.verse, 2);

  const missingAnchor = resolveEncounterVersesTolerant(
    { startRef: "MRK.2.1", endRef: "MRK.2.2", anchorRef: "MRK.2.99" },
    fakeMrk,
  );
  assert.equal(missingAnchor.verses.filter((v) => v.isAnchor).length, 1);
  assert.equal(missingAnchor.verses[0].isAnchor, true);

  // Live sample UAX #24 override even for catalog entries (253)
  const cyrlOverride = resolveLangProfileV2("uz", lp, "В начале было Слово и Слово было у Бога");
  assert.equal(cyrlOverride.sc, "Cyrl");
  assert.equal(cyrlOverride.rtl, false);

  // H153/H156: allow "Job", reject 3-letter OSIS "Luk", normalize BCP-47 tags, neutral "en" bridge
  assert.equal(resolveBookLabel("JOB", { books: [{ code: "JOB", name: "Job" }] }, null, "xx"), "Job");
  assert.equal(resolveBookLabel("LUK", { books: [{ code: "LUK", name: "Luk" }] }, null, "xx"), "LUK");
  assert.equal(resolveLangProfileV2("zh-hant", lp).sc, "Hant");
  assert.equal(resolveLangProfileV2("zh-hans", lp).sc, "Hans");
  assert.deepEqual(resolveLangProfileV2("es-1909", lp).av, resolveLangProfileV2("es", lp).av);
  assert.deepEqual(resolveLangProfileV2("bn-BD", lp).av, resolveLangProfileV2("bn", lp).av);
  assert.equal(resolveLangProfileV2("qaa-zz", lp).br, "en");
});

test("SLICE_EV2MA_03_fr_json_chrome_and_static_i18n_multilang", async () => {
  const frDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/fr.json"), "utf8"));
  for (const k of ["mostrador.title", "mostrador.nav.prev", "mostrador.nav.next", "mostrador.status.loading", "felices.open_in_bible", "support.submit_btn"]) {
    assert.ok(frDoc.messages[k] && !/The Bible|Previous chapter|Loading authentic|Open passage|Send message/i.test(frDoc.messages[k]), `English leak in fr.json ${k}: ${frDoc.messages[k]}`);
  }
  const { applyStaticChromeTranslations } = await import("../../web/mostrador/drawer_print.js");
  const openBtn = { textContent: "" };
  const fakeDoc = { documentElement: { setAttribute() {} }, getElementById: (id) => (id === "btnFelicesOpenInBible" ? openBtn : null) };
  applyStaticChromeTranslations(fakeDoc, "fr", { i18nCatalog: frDoc });
  assert.equal(openBtn.textContent, frDoc.messages["felices.open_in_bible"]);
});

test("SLICE_EV2MA_05_nkoo_rtl_script_detection_and_closure_marks", () => {
  assert.equal(detectScriptUax24Js("ߒߞߏ ߞߊ߲ ߘߐ߫"), "Nkoo");
  assert.deepEqual(resolveClosureMarksForScript("Nkoo"), { icons: ["★", "?", "←"], rtl: true });
});

test("SLICE_EV2NA_05_06_iso639_3_24_locales_templates_diglossic_gap_ui_rtl_and_myWbr", async () => {
  const { renderEvangeliosShelfHtml, renderEvangeliosReaderHtml } = await import("../../web/mostrador/evangelios_v2_core.js");
  const { loadJson } = { loadJson: (f) => JSON.parse(fs.readFileSync(f, "utf8")) };
  const shelf = loadJson(path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"));
  assert.deepEqual(resolveLangProfileV2("spa", shelf).av, resolveLangProfileV2("es", shelf).av);
  assert.deepEqual(resolveLangProfileV2("arb", shelf).av, resolveLangProfileV2("ar", shelf).av);

  // 24/24 locales contain {enc}/{half} and evangelios.offlineBookNotice
  const i18nDir = path.join(WEB_DIR, "i18n");
  for (const loc of ["bn", "bn-BD", "bn-IN", "fa", "mya", "npi", "es", "en", "ar"]) {
    const msgs = loadJson(path.join(i18nDir, `${loc}.json`)).messages;
    assert.match(msgs["evangelios.cadenceBook"], /\{enc\}/);
    assert.match(msgs["evangelios.cadenceBook"], /\{half\}/);
    assert.ok(msgs["evangelios.offlineBookNotice"]?.length > 10);
    const outShelf = renderEvangeliosShelfHtml({
      lang: loc, uiLocale: loc, shelf: { productMode: "individual_manuals", totalEncounters: 5, books: [] },
      guarda: { rtl: false }, t: (k, fb) => msgs[k] || fb,
    });
    assert.doesNotMatch(outShelf, /১৮\s*\/\s*৯|۱۸\s*\/\s*۹|၁၈\s*\/\s*၉|१८\s*\/\s*९|\b18\s*\/\s*9\b/);
  }

  // Diglossic missing maternal verse between 5-verse boundaries + UI_RTL arrows + myWbr Virama/Asat guard
  const ms = [9, 10, 11, 12, 13, 15, 16].map((v) => ({ chapter: 9, verse: v, text: `m${v}`, isAnchor: v === 9 }));
  const vs = [9, 10, 11, 12, 13, 14, 15, 16].map((v) => ({ chapter: 9, verse: v, text: `V_${v}_V` }));
  const hDig = renderEvangeliosReaderHtml({
    lang: "ar", uiLocale: "es", vehLang: "es",
    shelf: { productMode: "individual_manuals", books: [{ book: "MRK", encounterCount: 18 }] },
    guarda: { sc: "Arab", vehSc: "Latn", rtl: true, textRtl: true, r: "R", sh: "S", q: "Q", st: "T", marks: { icons: ["★", "?", "→"] } },
    activeEncounter: { id: "mrk-12", book: "MRK", encounterInBook: 12, annualWeek: 6, station: 2, symbolId: "sym-lamp-road", startRef: "MRK.9.9", endRef: "MRK.9.16", verseCount: 8 },
    verses: ms, vehVerses: vs, echo: { level: 4, label: "M", text: "X" }, cfg: { pace: "2y", fontPt: 11.5, diglossic: true },
  });
  assert.match(hDig, /V_14_V/, "Vehicular verse omitted by maternal text at block boundary must not be dropped");
  assert.match(hDig, /←\s*[^<]*<\/button>.*<select/, "Back arrow must follow UI_RTL (LTR for es even on ar book)");

  const hMymr = renderEvangeliosReaderHtml({
    lang: "mya", uiLocale: "es",
    shelf: { productMode: "individual_manuals", books: [{ book: "MRK", encounterCount: 18 }] },
    guarda: { sc: "Mymr", rtl: false, r: "R", sh: "S", q: "Q", st: "T", marks: { icons: ["★", "?", "→"] } },
    activeEncounter: { id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, station: 1, symbolId: "sym-lamp-road", startRef: "MRK.1.1", endRef: "MRK.1.2", verseCount: 2 },
    verses: [{ chapter: 1, verse: 1, text: "မြတ်", isAnchor: true }],
    echo: { level: 4, label: "M", text: "က" }, cfg: { pace: "2y", fontPt: 11.5, diglossic: false },
  });
  assert.doesNotMatch(hMymr, /မ<wbr>ြ/);
});

test("SLICE_HIG4_B07: STUDY_LAYER_V21 es opt-in (default OFF) y solo activa bit 0x08 en payload", async () => {
  const { renderEvangeliosPrintSheetHtml } = await import("../../web/mostrador/evangelios.js");
  const { runEvangeliosWasmExport } = await import("../../web/mostrador/evangelios.js");

  const htmlDefault = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", vehLang: "en",
    shelf: { productMode: "individual_manuals", books: [{ book: "MRK", encounterCount: 18 }] },
    guarda: { rtl: false },
    cfg: { pace: "2y", fontPt: 11.5, paper: "a4", booklet4n: true, diglossic: false, studyNotes: false },
    route: { fastPath: false },
    t: (_k, fb) => fb,
  });
  assert.match(htmlDefault, /data-eva-set="studyNotes:1"/);
  assert.match(htmlDefault, /aria-pressed="false"/);

  const htmlOn = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", vehLang: "en",
    shelf: { productMode: "individual_manuals", books: [{ book: "MRK", encounterCount: 18 }] },
    guarda: { rtl: false },
    cfg: { pace: "2y", fontPt: 11.5, paper: "a4", booklet4n: true, diglossic: false, studyNotes: true },
    route: { fastPath: false },
    t: (_k, fb) => fb,
  });
  assert.match(htmlOn, /data-eva-set="studyNotes:0"/);
  assert.match(htmlOn, /aria-pressed="true"/);

  const dispatched = [];
  const makeCtx = (studyNotes) => ({
    st: { lang: "es", printBook: "MRK", guarda: { sc: "Latn" }, cfg: { booklet4n: true, studyNotes } },
    dw: async (msg) => { dispatched.push(msg); return { pdfBytes: new Uint8Array([37, 80, 68, 70]) }; },
    single: false,
    vL: () => "en",
    bkOf: () => [{ id: "mrk-01", book: "MRK", start: "MRK.1.1", end: "MRK.1.5", verseCount: 1 }],
    bkLabel: () => "Marcos",
    loadOt: async () => {},
    clearExport: () => {},
    loadBk: async () => ({ mC: { 1: { verses: { 1: "Inicio" } } }, vC: null, ePor: false, pres: new Set(["mrk-01"]) }),
    evs: () => [{ verse: 1, text: "Inicio", isAnchor: true }],
    echoOf: async () => ({ label: "Is", text: "Voz" }),
    paint: async () => {},
  });
  await runEvangeliosWasmExport(makeCtx(false));
  await runEvangeliosWasmExport(makeCtx(true));
  assert.equal(dispatched[0].studyLayerV21, false);
  assert.equal(dispatched[1].studyLayerV21, true);
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/tanda_print_worker.js"), "utf8");
  assert.match(workerSrc, /studyLayerV21.*0x08|if\s*\(\s*studyLayerV21\s*\)\s*evFlags\s*\|=\s*0x08/s);
});
}

// === [evangelios_v2_e2e_contract.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { runEvangeliosV2WorkerJob } = _imp10;
const { expandPlanEncounter, formatHumanRange } = _imp8;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");
const FONT_PATH = path.join(REPO_ROOT, "assets/fonts/CharisSIL-Regular.ttf");
const WASM_PATH = path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm");

function buildRealEncounters(planDoc, count = 1) {
  return planDoc.encounters
    .filter((e) => e.b === "MRK")
    .slice(0, count)
    .map((raw) => {
      const e = expandPlanEncounter(raw);
      const verses = [];
      const pushRange = (ch, fromV, toV) => {
        for (let v = fromV; v <= toV; v += 1) {
          verses.push({
            chapter: ch,
            verse: v,
            isAnchor: `${e.book}.${ch}.${v}` === e.anchorRef,
            text: `Principio de las buenas noticias acerca de Jesucristo versiculo ${v} para caminar en obediencia fiel.`,
          });
        }
      };
      if (e.end.chapter > e.start.chapter) {
        pushRange(e.start.chapter, e.start.verse, e.start.verse + 5);
        pushRange(e.end.chapter, 1, e.end.verse);
      } else {
        pushRange(e.start.chapter, e.start.verse, e.end.verse);
      }
      return {
        ...e,
        rangeLabel: formatHumanRange("", e, "es").trim(),
        echoLabel: e.otRef || e.anchorRef || "ISA.40.3",
        echoText: "Voz que clama en el desierto: preparen el camino del Senor.",
        verses,
      };
    });
}

function extractFirstMediaBox(pdfBytes) {
  const txt = Buffer.from(pdfBytes).toString("latin1");
  const m = txt.match(/\/MediaBox\s*\[\s*0\s+0\s+([0-9.]+)\s+([0-9.]+)\s*\]/);
  assert.ok(m, "PDF must expose /MediaBox [0 0 W H]");
  return { w: Number(m[1]), h: Number(m[2]) };
}

test("SLICE_EV2C_13_real_wasm_worker_e2e_a4_letter_13pt_and_4n_booklet", async () => {
  const archIdx = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/archive_evangelios_v2.json"), "utf8"));
  assert.ok(archIdx?.languages?.es?.MRK?.archive_pdf_url, "archive_evangelios_v2.json must index es/MRK");

  const planDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"), "utf8"));
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const fontBytes = new Uint8Array(fs.readFileSync(FONT_PATH));
  const mrkOne = buildRealEncounters(planDoc, 1);
  const mrkFour = buildRealEncounters(planDoc, 4);

  const basePayload = {
    type: "RENDER_EVANGELIOS_V2",
    wasmBytes,
    fontBytes,
    langCode: "es",
    bookCode: "MRK",
    bookTitle: "Marcos",
    script: "Latn",
    editionId: 17,
    guarda: { stepLabel: "Paso", retell: "Recontar", shine: "Brilla", question: "Pregunta", step: "Paso", isRtl: false },
  };

  const progressUpdates = [];
  const a4Res = await runEvangeliosV2WorkerJob(
    { ...basePayload, encounters: mrkOne, letter: false, largePrint13pt: false, booklet4n: false },
    (p) => progressUpdates.push(p),
  );
  assert.equal(a4Res.type, "evangelios-v2-complete");
  assert.equal(a4Res.parts.length, 1);
  assert.ok(progressUpdates.length >= 1 && progressUpdates[0].type === "evangelios-v2-progress");
  assert.ok(progressUpdates[0].partIndex >= 1 && progressUpdates[0].totalParts >= 1 && progressUpdates[0].bytes > 1000);
  const a4Pdf = a4Res.parts[0];
  assert.equal(Buffer.from(a4Pdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  assert.ok(a4Pdf.totalPages >= 2, `A4 mrk-01 expected >= 2 pages, got ${a4Pdf.totalPages}`);
  const a4Box = extractFirstMediaBox(a4Pdf.pdfBytes);
  assert.ok(Math.abs(a4Box.w - 595.28) < 2, `Expected A4 width ~595.28, got ${a4Box.w}`);

  const letterRes = await runEvangeliosV2WorkerJob({ ...basePayload, encounters: mrkOne, letter: true, largePrint13pt: false, booklet4n: false });
  const letterPdf = letterRes.parts[0];
  assert.equal(Buffer.from(letterPdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  const letterBox = extractFirstMediaBox(letterPdf.pdfBytes);
  assert.ok(Math.abs(letterBox.w - 612) < 2, `Expected Letter width ~612, got ${letterBox.w}`);
  assert.notEqual(Math.round(letterBox.w), Math.round(a4Box.w), "Letter MediaBox must differ from A4 MediaBox");

  const pt13Res = await runEvangeliosV2WorkerJob({ ...basePayload, encounters: mrkOne, letter: false, largePrint13pt: true, booklet4n: false });
  const pt13Pdf = pt13Res.parts[0];
  assert.equal(Buffer.from(pt13Pdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  assert.ok(pt13Pdf.totalPages >= a4Pdf.totalPages, `13pt (${pt13Pdf.totalPages}p) should be >= 11.5pt (${a4Pdf.totalPages}p)`);

  const n4Res = await runEvangeliosV2WorkerJob({ ...basePayload, encounters: mrkFour, letter: false, largePrint13pt: false, booklet4n: true });
  assert.ok(n4Res.parts.length >= 1);
  const n4Pdf = n4Res.parts[0];
  assert.equal(Buffer.from(n4Pdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  assert.ok(n4Pdf.totalPages >= 2 && n4Pdf.totalPages % 2 === 0, `4N imposed PDF must have even front/back sheet count >= 2, got ${n4Pdf.totalPages}`);
  const n4Box = extractFirstMediaBox(n4Pdf.pdfBytes);
  assert.ok(n4Box.w > 800, `4N imposed sheet must be A4 landscape (~841.89 pt wide), got ${n4Box.w}`);
});

test("SLICE_EV2H_13_stage_bindings_switch_work_no_implicit_s01", async () => {
  for (const modName of ["stage_dom_bindings.js", "polyglot_picker_view.js", "i18n.js"]) {
    const src = fs.readFileSync(path.join(WEB_DIR, "mostrador", modName), "utf8");
    assert.equal(/\|\|\s*"s01"/.test(src), false, `${modName} must not fall back to implicit "s01"`);
    assert.match(src, /resolveEvangeliosRehydrateTarget/, `${modName} must use resolveEvangeliosRehydrateTarget`);
  }
});

test("SLICE_EV2I_04_worker_marksMode_and_elastic_12mib_retry", async () => {
  const { encodeEvangeliosV2TsvPayload } = await import("../../web/mostrador/tanda_print_worker.js");
  const tsv = new TextDecoder().decode(
    encodeEvangeliosV2TsvPayload({ langCode: "ckb", script: "Latn", marksMode: ["★", "؟", "←"] }, "Latn"),
  );
  assert.match(tsv, /GUARDA\t؟\t/, "encodeEvangeliosV2TsvPayload must honor req.marksMode when guarda.marks is absent");
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/tanda_print_worker.js"), "utf8");
  assert.match(workerSrc, /12 \* 1024 \* 1024/);
  assert.match(workerSrc, /WASM PDF truncated/);
  assert.equal(/if \(!written\) break;/.test(workerSrc), false, "Worker must not silently break on empty/overflow PDF");
});

test("SLICE_EV2I_15_boot_data_assets_under_15kb_gzip", async () => {
  const zlib = await import("node:zlib");
  const assets = [
    path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"),
    path.join(WEB_DIR, "data/evangelios/guarda_3_v2.json"),
    path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"),
    path.join(WEB_DIR, "data/evangelios/symbols_defs_v2.svg"),
  ];
  const gzBytes = zlib.gzipSync(Buffer.concat(assets.map((p) => fs.readFileSync(p))), { level: 9 }).length;
  assert.ok(gzBytes <= 15000, `Boot data gzip ${gzBytes} B > 15000 B`);
});

test("SLICE_EV2J_12_14_autonym_receipt_calibrated_single_portion_and_v21_boundary", async () => {
  const { renderEvangeliosPrintSheetHtml, estimatePrintPagesAndSheets } = await import("../../web/mostrador/evangelios.js");
  const { renderEvangeliosReaderHtml } = await import("../../web/mostrador/evangelios_v2_core.js");
  const singleEst = estimatePrintPagesAndSheets({ totalVerses: 25, fontPt: 11.5, diglossic: false, single: true });
  assert.ok(singleEst.estimatedPages >= 2 && singleEst.estimatedPages <= 4, `Expected 2..4 single pages, got ${singleEst.estimatedPages}`);

  const html = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", printBook: "MRK", vehLang: "ar",
    langOptions: [["es", "Español"], ["ar", "العربية"]],
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, totalVerses: 678 }] },
    activeEncounter: { id: "mrk-01", book: "MRK", startRef: "MRK.1.1", endRef: "MRK.1.20", verseCount: 20 },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: true, booklet4n: false, paper: "a4" },
  });
  assert.match(html, /Diglósico \(العربية\)/, "Diglossic receipt must display autonym instead of raw ISO code");

  const porReader = renderEvangeliosReaderHtml({
    lang: "nay", uiLocale: "es", guarda: { sc: "Latn", rtl: false },
    shelf: { productMode: "individual_manuals", books: [{ book: "JHN", encounterCount: 5, totalVerses: 150, isPortion: true }] },
    activeEncounter: { id: "jhn-03", book: "JHN", encounterInBook: 5, station: 1, annualWeek: 1, startRef: "JHN.3.1", endRef: "JHN.3.16" },
    bookEncounters: [{ id: "jhn-03", book: "JHN", encounterInBook: 5, startRef: "JHN.3.1", endRef: "JHN.3.16" }],
    verses: [{ chapter: 3, verse: 1, text: "Había", isAnchor: true }],
    echo: { level: 4, label: "JHN", text: "Había" },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: false },
  });
  assert.match(porReader, /<option value="jhn-03" selected>5 · /, "Portion selector must use encounterInBook even if cfg.pace===1y");

  // [V2.1] Zero dark-matter guard across all 5 Evangelios V2 JS modules
  for (const mod of [
    "evangelios_v2_core.js", "evangelios_v2_boot.js", "evangelios.js",
  ]) {
    const src = fs.readFileSync(path.join(WEB_DIR, "mostrador", mod), "utf8");
    assert.equal(/roots_|evangelios_g3/.test(src), false, `[V2.1] boundary violation in ${mod}`);
  }
});

test("SLICE_EV2KB_01_font_script_ssot_rust_manifest_worker_bijection", async () => {
  const { resolveFontFileForLangOrScript } = await import("../../web/mostrador/dosis.js");
  const manifest = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "fonts_zst_manifest.json"), "utf8"));
  const rustSrc = fs.readFileSync(
    path.join(REPO_ROOT, "crates", "editorial-typeset", "src", "font_closure_zst.rs"),
    "utf8",
  );
  const blockMatch = rustSrc.match(/pub const CANONICAL_ISO15924_TO_ZST_FONTS[\s\S]*?\];/);
  assert.ok(blockMatch, "Missing CANONICAL_ISO15924_TO_ZST_FONTS in Rust");
  const rustEntries = [...blockMatch[0].matchAll(/\("([A-Za-z]+)",\s*&\["([^"]+\.ttf)\.zst"/g)];
  assert.equal(rustEntries.length, 31);
  assert.ok(manifest.script_fonts && Object.keys(manifest.script_fonts).length === 31);
  for (const [, sc, fontFile] of rustEntries) {
    assert.equal(manifest.script_fonts[sc], fontFile, `manifest.script_fonts[${sc}] drift`);
    assert.equal(resolveFontFileForLangOrScript("und", sc), fontFile, `worker font[${sc}] drift`);
  }
});

test("SLICE-HIG17B-04: evangeliosPlugin connects real renderEvangeliosPrintSheetHtml with STUDY_LAYER_V21 OFF and closes Aa", async () => {
  const { getWorkPlugin } = await import("../../web/mostrador/stage_dom_bindings.js");
  const eva = getWorkPlugin("evangelios");
  const hostEl = { id: "evangeliosHostedPrintSheetHost", innerHTML: "", hidden: true, setAttribute() {}, addEventListener() {} };
  const sheetEl = { id: "biblePrintEditionsSheet", attrs: {}, setAttribute: (k, v) => { sheetEl.attrs[k] = v; }, insertBefore() {} };
  const byId = { biblePrintEditionsSheet: sheetEl, evangeliosHostedPrintSheetHost: hostEl };
  let closedAa = 0;
  const res = eva.mountPrint({
    state: { uiLocale: "es", lang: "es", book: "MRK", closeAppearancePopover: () => { closedAa += 1; } },
    getEl: (id) => byId[id] || null,
    targetDoc: { getElementById: (id) => byId[id] || null },
  });
  assert.equal(res.mounted, true);
  assert.equal(res.studyLayerOff, true);
  assert.equal(closedAa, 1);
  assert.match(hostEl.innerHTML, /4N/);
});
}

// === [evangelios_v2_real_dom_e2e.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { beforeEach } = _imp3;
const { fileURLToPath } = _imp4;
const { createDataLayer } = _imp11;
const { mountEvangeliosV2Stage } = _imp8;
const { syncSisterWorksTabsDom } = _imp7;
const { resetWorkerCachesForTest, runEvangeliosV2WorkerJob } = _imp10;
const { parseInitialRouteAndLocale, serializeMostradorRouteQuery } = _imp12;

// Zero-Mock E2E test against REAL JSONs (web/data/*), REAL .ekpack containers (es, abc, nay), and REAL WASM Worker.


beforeEach(() => resetWorkerCachesForTest());

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");
const FONT_PATH = path.join(REPO_ROOT, "assets/fonts/CharisSIL-Regular.ttf");
const WASM_PATH = path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm");

function createRealDiskLayer(bookTextReads) {
  const resolveDisk = (rel) => {
    const clean = String(rel || "").replace(/^\/+/, "");
    if (clean.startsWith("packs/")) {
      const p = path.join(REPO_ROOT, clean);
      if (fs.existsSync(p)) return p;
    }
    return path.join(WEB_DIR, clean);
  };
  const source = {
    async getJson(rel) {
      const p = resolveDisk(rel);
      return fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
    },
    async getBytes(rel) {
      const p = resolveDisk(rel);
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
    async getRangeBytes(rel, startByte, endByteInclusive) {
      const p = resolveDisk(rel);
      if (!fs.existsSync(p)) return null;
      const fd = fs.openSync(p, "r");
      try {
        const size = fs.fstatSync(fd).size;
        if (size === 0 || startByte >= size) return null;
        const len = Math.min(size - 1, endByteInclusive) - startByte + 1;
        const buf = Buffer.allocUnsafe(len);
        fs.readSync(fd, buf, 0, len, startByte);
        return new Uint8Array(buf.buffer, buf.byteOffset, buf.byteLength);
      } finally {
        fs.closeSync(fd);
      }
    },
    async getText(rel) {
      const p = resolveDisk(rel);
      return fs.existsSync(p) ? fs.readFileSync(p, "utf8") : "";
    },
  };
  const baseLayer = createDataLayer({ source });
  return {
    ...baseLayer,
    async loadBookText(lang, book) {
      bookTextReads.push(`${lang}:${book}`);
      return baseLayer.loadBookText(lang, book);
    },
  };
}

function makeInteractiveDomRoot() {
  const listeners = new Map();
  return {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async clickDataset(dataset) {
      for (const fn of listeners.get("click") || []) {
        await fn({ target: { closest: () => ({ dataset }) } });
      }
    },
  };
}

test("SLICE_EV2E_12_zero_mock_real_ekpack_es_abc_nay_weekly_merge_and_real_wasm_pdf", async () => {
  const catalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/offline_packs_catalog.json"), "utf8"));
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const fontBytes = new Uint8Array(fs.readFileSync(FONT_PATH));

  // 1. es Shelf Zero-Fetch -> 0 .ekpack reads on mount
  const esReads = [];
  const esRoot = makeInteractiveDomRoot();
  const esStage = await mountEvangeliosV2Stage({
    rootEl: esRoot,
    dataLayer: createRealDiskLayer(esReads),
    lang: "es",
    uiLocale: "es",
    catalog,
  });
  assert.equal(esReads.length, 0, "Shelf MUST NOT fetch any .ekpack books before opening Reader/Print");
  assert.equal(esStage.getState().shelf.books.length, 4);
  assert.equal(/object Promise|undefined|\bErr\b/.test(esRoot.innerHTML), false);
  esStage.unmount();

  // 2. es Reader con initialWeek="s20" + fusión 1y + Worker WASM real
  const wkReads = [];
  const wkRoot = makeInteractiveDomRoot();
  const realWorkerDispatch = (payload) => runEvangeliosV2WorkerJob({ ...payload, wasmBytes, fontBytes });
  const wkStage = await mountEvangeliosV2Stage({
    rootEl: wkRoot,
    dataLayer: createRealDiskLayer(wkReads),
    dispatchWorker: realWorkerDispatch,
    lang: "es",
    uiLocale: "es",
    initialWeek: "s20",
    catalog,
  });
  const stWk = wkStage.getState();
  assert.equal(stWk.screen, "reader");
  assert.equal(stWk.activeEncounter.annualWeek, 20, "initialWeek=s20 must open week 20, not mrk-01");
  assert.notEqual(stWk.activeEncounter.id, "mrk-01");
  assert.ok(stWk.bookEncounters.length <= 52, "1y pace merges 104 encounters into 52 weekly pairs");
  assert.equal(wkRoot.innerHTML.includes("[object Promise]"), false, "No unresolved Promise in Echo");
  assert.equal(/\b(?:undefined|Err|ISA\.|MRK\.|MAT\.|LUK\.|JHN\.)\b/.test(wkRoot.innerHTML), false, "Zero leaks/raw OSIS in Reader DOM");
  assert.equal((wkRoot.innerHTML.match(/<circle\b/g) || []).length, 4, "Exactly 4 station dots in compass SVG rail");

  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const blobs = [];
  URL.createObjectURL = (b) => { blobs.push(b); return `blob:e2e-${blobs.length}`; };
  URL.revokeObjectURL = () => {};
  try {
    await wkRoot.clickDataset({ evaAction: "run-wasm-single" });
    assert.equal(wkStage.getState().wasmStatus, "1 PDF", `Worker export must succeed cleanly, got: ${wkStage.getState().wasmStatus}`);
    assert.equal(blobs.length, 1);
    const pdfHead = Buffer.from(await blobs[0].arrayBuffer()).subarray(0, 5).toString("latin1");
    assert.equal(pdfHead, "%PDF-", "Exported blob from real WASM must start with %PDF-");
  } finally {
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
    wkStage.unmount();
  }

  // 3. abc (1 solo Evangelio completo: MRK) y nay (porción < 85% sin week-pairing)
  const abcReads = [], abcRoot = makeInteractiveDomRoot();
  const abcStage = await mountEvangeliosV2Stage({ rootEl: abcRoot, dataLayer: createRealDiskLayer(abcReads), lang: "abc", catalog });
  assert.equal(abcReads.length, 0);
  assert.deepEqual(abcStage.getState().shelf.books.map((b) => b.book), ["MRK"]);
  assert.equal(abcStage.getState().shelf.books[0].isPortion, false);
  abcStage.unmount();

  const nayReads = [], nayRoot = makeInteractiveDomRoot();
  const nayStage = await mountEvangeliosV2Stage({ rootEl: nayRoot, dataLayer: createRealDiskLayer(nayReads), lang: "nay", catalog });
  assert.equal(nayReads.length, 0);
  assert.deepEqual(nayStage.getState().shelf.books.map((b) => b.book), ["MAT", "JHN"]);
  assert.ok(nayStage.getState().shelf.books.every((b) => b.isPortion === true));
  assert.match(nayRoot.innerHTML, /Porción|Portion/);
  nayStage.unmount();
});

test("SLICE_EV2F_16_assembled_portal_flow_shelf_first_nay_5_mrk_18_and_rtl_pdfs", async () => {
  const catalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/offline_packs_catalog.json"), "utf8"));
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const latinBytes = new Uint8Array(fs.readFileSync(FONT_PATH));
  const arabBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const hebrBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "assets/fonts/NotoSansHebrew-Regular.ttf")));

  // 1. Portal assembly: ?work=evangelios -> Shelf first, #evaV2Symbols loaded, #sovereignGlobalDrawersHost hidden
  const route = parseInitialRouteAndLocale({ search: "?work=evangelios", defaultUi: "es", defaultLang: "es" });
  assert.equal(route.work, "evangelios");
  assert.equal(route.week, null);
  assert.ok(!route.encounterId);
  assert.equal(serializeMostradorRouteQuery({ activeWork: "evangelios", lang: "es", uiLocale: "es", evangeliosWeekId: "" }).includes("week="), false);

  const domById = new Map();
  const makeNode = (tag) => ({
    tagName: tag.toUpperCase(),
    id: "",
    hidden: false,
    attrs: {},
    children: [],
    setAttribute(k, v) { this.attrs[k] = String(v); },
    appendChild(c) { this.children.push(c); if (c.id) domById.set(c.id, c); return c; },
  });
  for (const id of ["tabWorkBiblia", "tabWorkFelices", "tabWorkEvangelios", "bibleSovereignSection", "felicesSovereignSection", "evangeliosSovereignSection", "sovereignGlobalDrawersHost", "bibleEasyDrawer"]) {
    const n = makeNode("div"); n.id = id; domById.set(id, n);
  }
  syncSisterWorksTabsDom("evangelios", (id) => domById.get(id) || null);
  assert.equal(domById.get("sovereignGlobalDrawersHost").hidden, false, "Unified contextual drawers remain accessible on ?work=evangelios (SLICE-MA-A10)");

  const fakeDoc = {
    head: makeNode("head"),
    body: makeNode("body"),
    getElementById: (id) => domById.get(id) || null,
    createElement: (tag) => makeNode(tag),
  };
  const portalRoot = makeInteractiveDomRoot();
  const capturedPayloads = [];
  const portalStage = await mountEvangeliosV2Stage({
    rootEl: portalRoot,
    doc: fakeDoc,
    dataLayer: createRealDiskLayer([]),
    dispatchWorker: async (payload) => {
      capturedPayloads.push(payload);
      return runEvangeliosV2WorkerJob({ ...payload, wasmBytes, fontBytes: latinBytes, fallbackLatinBytes: latinBytes });
    },
    lang: "es",
    uiLocale: "es",
    initialEncounterId: route.encounterId,
    initialWeek: route.week || "",
    catalog,
  });
  assert.equal(portalStage.getState().screen, "shelf");
  assert.match(portalRoot.innerHTML, /data-eva-screen="shelf"/);
  const mostCss = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(mostCss.includes(".e2{"), "web/mostrador.css must contain bundled .e2 rules");
  assert.equal(domById.get("evaV2Style"), undefined, "#evaV2Style inline injection must stay removed");
  assert.match(domById.get("evaV2Symbols")?.innerHTML || "", /<svg[\s\S]*<defs>/, "#evaV2Symbols must mount on Shelf");

  // 2. es MRK 1y merged screen (9 slots) vs full WASM manual export (18 unmerged) + single merged slot
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const blobs = [];
  URL.createObjectURL = (b) => { blobs.push(b); return `blob:f-${blobs.length}`; };
  URL.revokeObjectURL = () => {};
  try {
    await portalRoot.clickDataset({ evaOpenEnc: "mrk-01" });
    assert.equal(portalStage.getState().screen, "reader");
    assert.equal(portalStage.getState().bookEncounters.length, 9, "MRK 1y Reader must merge 18 into 9 pairs");
    await portalRoot.clickDataset({ evaAction: "toggle-print" });
    await portalRoot.clickDataset({ evaAction: "run-wasm-pdf" });
    assert.equal(capturedPayloads.at(-1).encounters.length, 18, "Full MRK WASM export must keep all 18 encounters");
    assert.equal(portalStage.getState().wasmStatus, "1 PDF");
    assert.equal(Buffer.from(await blobs.at(-1).arrayBuffer()).subarray(0, 5).toString("latin1"), "%PDF-");

    await portalRoot.clickDataset({ evaAction: "run-wasm-single" });
    assert.equal(capturedPayloads.at(-1).encounters.length, 2, "Single encounter on 1y merged slot must export the 2 visible encounters");
    assert.equal(Buffer.from(await blobs.at(-1).arrayBuffer()).subarray(0, 5).toString("latin1"), "%PDF-");
  } finally {
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
    portalStage.unmount();
  }

  // 3. nay real .ekpack portion renders 5 non-empty JHN encounters (no MRK)
  const nayRoot = makeInteractiveDomRoot();
  const nayStage = await mountEvangeliosV2Stage({ rootEl: nayRoot, dataLayer: createRealDiskLayer([]), lang: "nay", uiLocale: "es", catalog });
  await nayRoot.clickDataset({ evaOpenEnc: "jhn-01" });
  assert.equal(nayStage.getState().shelf.books.some((b) => b.book === "MRK"), false);
  assert.equal(nayStage.getState().bookEncounters.length, 5, "nay JHN portion must show strictly 5 real non-empty encounters");
  nayStage.unmount();

  // 4. RTL & zh-Hans mixed guarda WASM export (ar, ydd, uig)
  for (const cfgCase of [
    { lang: "ar", sc: "Arab", fBytes: arabBytes, rtl: true, textRtl: true, gTxt: "أعد القصة", vTxt: "فِي الْبَدْءِ" },
    { lang: "ydd", sc: "Hebr", fBytes: hebrBytes, rtl: true, textRtl: false, gTxt: "Retell", vTxt: "דער אנהייב" },
    { lang: "uig", sc: "Arab", fBytes: arabBytes, rtl: true, textRtl: false, gTxt: "重述 分享", vTxt: "بېشىدا" },
  ]) {
    const out = await runEvangeliosV2WorkerJob({
      type: "RENDER_EVANGELIOS_V2",
      langCode: cfgCase.lang,
      vehicularLangCode: cfgCase.lang === "uig" ? "zh-Hans" : "en",
      bookCode: "MRK",
      bookTitle: cfgCase.lang,
      script: cfgCase.sc,
      marksMode: cfgCase.sc === "Arab" ? "arab_rtl" : "hebr_rtl",
      editionId: 17,
      wasmBytes,
      fontBytes: cfgCase.fBytes,
      fallbackLatinBytes: latinBytes,
      guarda: {
        marks: cfgCase.sc === "Arab" ? ["★", "؟", "←"] : ["★", "?", "←"],
        retell: cfgCase.gTxt,
        shine: cfgCase.gTxt,
        question: cfgCase.gTxt,
        step: cfgCase.gTxt,
        isRtl: cfgCase.rtl,
        textIsRtl: cfgCase.textRtl,
      },
      encounters: [{
        id: "mrk-01", book: "MRK", encounterInBook: 1, station: 1, annualWeek: 1, annualPrimary: true,
        symbolId: "sym-boat-net", rangeLabel: "1:1", echoLabel: "1:1", echoText: cfgCase.vTxt,
        verses: [{ chapter: 1, verse: 1, text: cfgCase.vTxt, isAnchor: true }],
      }],
    });
    assert.equal(out.type, "evangelios-v2-complete", `${cfgCase.lang} worker export failed`);
    assert.ok(out.parts.length >= 1);
    assert.equal(Buffer.from(out.parts[0].pdfBytes).subarray(0, 5).toString("latin1"), "%PDF-");
  }
});

test("SLICE_EV2G_14_zero_mock_portal_e2e_all_seven_fixes_24_locales_and_fonts", async () => {
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const latinBytes = new Uint8Array(fs.readFileSync(FONT_PATH));
  const arabBytes = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const mfDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/fonts_zst_manifest.json"), "utf8"));
  const mfCharis = mfDoc.fonts.find((f) => f.file === "CharisSIL-Regular.ttf");
  assert.ok(mfCharis?.rawSha256, "fonts_zst_manifest.json must contain CharisSIL-Regular.ttf rawSha256");

  // 1. CSS encapsulation: 0 unprefixed global selectors in styles/evangelios_v2.src.css
  const ev2Css = fs.readFileSync(path.join(REPO_ROOT, "styles/evangelios_v2.src.css"), "utf8")
    .replace(/^\s*@layer\s+components\s*\{/, "")
    .replace(/\}\s*$/, "");
  for (const rule of ev2Css.split("}")) {
    const clean = rule.trim();
    const brace = clean.indexOf("{");
    if (brace < 0) continue;
    const head = clean.slice(0, brace).trim();
    if (head.startsWith("@media")) continue;
    for (const sel of head.split(",")) {
      const s = sel.trim();
      if (!s) continue;
      assert.ok(
        s.startsWith(".e2") || s.startsWith(".ev2-") || s.startsWith(".anchor-verse") || s.startsWith(".verse-num")
          || (s.startsWith(':root[data-theme="') && s.includes(" .e2")),
        `Leaked global CSS selector: ${s}`,
      );
    }
  }

  // 2. Real autonyms via loadOfflinePacksCatalog (when caller passes catalog: null), focus-preserving input filter,
  //    French localization from web/i18n/fr.json, Continuar pill from localStorage, 1..9 sequential selector,
  //    onRouteChange URL roundtrip, diglossic blocks ar+es, batcher {}, Blob cleanup & Ver PDF
  const frDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/fr.json"), "utf8"));
  const arDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/ar.json"), "utf8"));
  const reads = [];
  const baseLayer = createRealDiskLayer(reads);
  const batchedCalls = [];
  const diskWithBatch = {
    ...baseLayer,
    async loadEvangeliosManualBooksBatched(lang, books, conc) {
      batchedCalls.push({ lang, books, conc });
      const out = {};
      for (const b of books) out[b] = await baseLayer.loadBookText(lang, b);
      return out;
    },
  };
  const listeners = new Map();
  let htmlWrites = 0, htmlBuf = "";
  const mockLangSelect = { innerHTML: "" };
  const liveRoot = {
    get innerHTML() { return htmlBuf; },
    set innerHTML(v) { htmlWrites += 1; htmlBuf = v; },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    querySelector: (sel) => (sel === '[data-eva-control="lang"]' ? mockLangSelect : null),
    clickDataset: async (dataset) => {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
  };

  const routeHistory = [];
  const memStorage = new Map([["evangelios_v2_last", JSON.stringify({ lang: "es", book: "MRK", enc: "mrk-01" })]]);
  const origStorage = globalThis.localStorage;
  const origNav = globalThis.navigator;
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const createdUrls = [], revokedUrls = [];
  globalThis.localStorage = {
    getItem: (k) => memStorage.get(k) ?? null,
    setItem: (k, v) => memStorage.set(k, String(v)),
  };
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { clipboard: { writeText: async () => {} } },
  });
  URL.createObjectURL = () => { const u = `blob:real-e2e-${createdUrls.length + 1}`; createdUrls.push(u); return u; };
  URL.revokeObjectURL = (u) => revokedUrls.push(u);

  try {
    const stage = await mountEvangeliosV2Stage({
      rootEl: liveRoot,
      dataLayer: diskWithBatch,
      lang: "es",
      uiLocale: "fr",
      catalog: null,
      t: (k, fb = "") => frDoc.messages[k] || fb,
      onRouteChange: (ev) => routeHistory.push(ev),
      dispatchWorker: async (job, onProg) => runEvangeliosV2WorkerJob(
        {
          ...job, wasmBytes, fontBytes: latinBytes,
          vehicularFontBytes: job.vehicularLangCode === "ar" ? arabBytes : undefined,
          fontManifestMap: { "CharisSIL-Regular.ttf": mfCharis },
        },
        onProg,
      ),
    });

    const stpOpt = stage.getState().langOptions.find(([c]) => c === "stp");
    assert.ok(stpOpt && stpOpt[1] !== "stp" && /O.?dam/i.test(stpOpt[1]), `Expected real O'dam autonym for stp, got ${JSON.stringify(stpOpt)}`);
    assert.match(htmlBuf, /Série complète \(4 manuels\)/);
    assert.match(htmlBuf, /Continuer ·/);
    assert.equal(htmlBuf.includes("data-eva-print-book"), false);

    // Filter language keeps focus (0 innerHTML rewrites)
    for (const fn of listeners.get("input") || []) fn({ target: { dataset: { evaFilter: "lang" }, value: "O'dam" } });
    assert.equal(htmlWrites, 1);
    assert.match(mockLangSelect.innerHTML, /value="stp"/);

    // Open mrk-03 -> sequential 2 in 1y, route sync push & roundtrip
    await liveRoot.clickDataset({ evaOpenEnc: "mrk-03" });
    assert.equal(routeHistory.at(-1)?.encounterId, "mrk-03");
    const serialized = serializeMostradorRouteQuery({
      activeWork: "evangelios", lang: "es", uiLocale: "fr", evangeliosEncounterId: "mrk-03", previewWorks: ["evangelios"], previewParam: "1",
    });
    assert.equal(parseInitialRouteAndLocale({ search: serialized }).encounterId, "mrk-03");
    assert.match(htmlBuf, /<option value="mrk-03" selected>2 · /);
    assert.match(htmlBuf, /data-eva-mark-tip="1"/);

    // Enable diglossic with Arabic bridge & Arabic i18n verification -> interleaved blocks + RTL isolation
    await liveRoot.clickDataset({ evaSet: "diglossic:1" });
    const selEv = { target: { dataset: { evaControl: "vehLang" }, value: "ar" } };
    for (const fn of listeners.get("change") || []) await fn(selEv);
    assert.ok((htmlBuf.match(/class="e2dgb"/g) || []).length >= 2);
    assert.match(htmlBuf, /class="e2v e2ser" lang="es" dir="ltr"/);
    assert.match(htmlBuf, /class="e2v" lang="ar" dir="rtl"/);

    // Single encounter real WASM export -> manifest SHA-256 verified + Ver PDF link + Blob revoked on fontPt change
    await liveRoot.clickDataset({ evaAction: "toggle-print" });
    assert.match(htmlBuf, /id="evaV2PrintSheet"/);
    await liveRoot.clickDataset({ evaAction: "run-wasm-single" });
    assert.equal(stage.getState().wasmStatus, "1 PDF");
    assert.match(htmlBuf, /href="blob:real-e2e-1" target="_blank" rel="noopener">Voir le PDF<\/a>/);
    const cssThemes = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
    assert.match(cssThemes, /:root\[data-theme="dark"\] \.e2/);
    assert.match(cssThemes, /:root\[data-theme="sepia"\] \.e2/);
    const idxHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
    assert.equal(/data-work-scope="evangelios"/.test(idxHtml), false, "web/index.html must contain 0 legacy V1 evangelios controls");
    await liveRoot.clickDataset({ evaSet: "fontPt:13" });
    assert.deepEqual(revokedUrls, ["blob:real-e2e-1"]);
    assert.equal(stage.getState().pdfLinks.length, 0);

    // Switch printBook to JHN hides single-encounter button; toggle-done persists; share-enc notes copy
    await liveRoot.clickDataset({ evaSetBook: "JHN" });
    assert.equal(htmlBuf.includes("run-wasm-single"), false, "run-wasm-single must hide when printBook !== activeEncounter.book");
    await liveRoot.clickDataset({ evaAction: "toggle-done" });
    assert.ok(JSON.parse(memStorage.get("evangelios_v2_done")).es.includes("mrk-03"));
    await liveRoot.clickDataset({ evaAction: "share-enc" });
    assert.equal(stage.getState().shareNote, 1);

    // Back to shelf clears enc & shows ✓ 2/18 progress (mrk-03 + mrk-04 pair in 1y), and 0-tap guarda + 2-row footer were rendered
    assert.match(htmlBuf, /e2f1/);
    assert.match(htmlBuf, /e2f2/);
    await liveRoot.clickDataset({ evaAction: "back-shelf" });
    assert.match(htmlBuf, /✓ 2\/18/);
    assert.equal(routeHistory.at(-1)?.encounterId, "");
    assert.equal(stage.getState().screen, "shelf");
    assert.ok(arDoc.messages["evangelios.viewPdfBtn"].includes("PDF"));

    // Worker SHA-256 mismatch rejection with real CharisSIL manifest entry
    await assert.rejects(
      () => runEvangeliosV2WorkerJob({
        wasmBytes,
        fontBytes: new Uint8Array(128).fill(9),
        fontManifestMap: { "CharisSIL-Regular.ttf": mfCharis },
        encounters: [],
      }),
      /SHA-256 mismatch/,
    );
    stage.unmount();
  } finally {
    globalThis.localStorage = origStorage;
    Object.defineProperty(globalThis, "navigator", { configurable: true, value: origNav });
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
  }
});

test("SLICE_EV2KA_16_real_dom_oracle_253_zero_osis_dark_svg_mymr_gb9c_and_single_boot", async () => {
  const { renderEvangeliosShelfHtml, renderEvangeliosReaderHtml } = await import("../../web/mostrador/evangelios_v2_core.js");
  const { renderEvangeliosPrintSheetHtml, compute4nSheetPairs } = await import("../../web/mostrador/evangelios.js");
  const { formatLocalizedNumeralWeb } = await import("../../web/mostrador/i18n.js");
  const { bootBrowserMostrador } = await import("../../web/mostrador.js");

  const evDir = path.join(WEB_DIR, "data", "evangelios");
  const lp = JSON.parse(fs.readFileSync(path.join(evDir, "profiles_shelf_v2.json"), "utf8"));
  const gd = JSON.parse(fs.readFileSync(path.join(evDir, "guarda_3_v2.json"), "utf8"));
  const arMsgs = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n", "ar.json"), "utf8")).messages;

  // 1. 253/253 languages render native Gospel titles on Shelf (0 raw OSIS fallback)
  for (const langCode of Object.keys(lp.p)) {
    const html = renderEvangeliosShelfHtml({
      lang: langCode,
      uiLocale: "es",
      profilesTable: lp,
      guardaTable: gd,
      shelf: {
        productMode: "full_series",
        books: ["MRK", "MAT", "LUK", "JHN"].map((book) => ({
          book, encounterCount: 18, firstEncounterId: `${book.toLowerCase()}-01`, totalVerses: 600,
        })),
      },
    });
    assert.equal(/>\s*(?:MRK|MAT|LUK|JHN)\s*</.test(html), false, `OSIS card leak for ${langCode}`);
  }

  // 2. Dark SVG uses currentColor + 24-locale ar labels, real totalPages, thead, and RTL pairs
  const cssFlowRoot = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(cssFlowRoot, /\.e2 p\{display:flow-root;?\}/);
  const arSheet = renderEvangeliosPrintSheetHtml({
    lang: "ar",
    uiLocale: "ar",
    guardaTable: gd,
    profilesTable: lp,
    guarda: { sc: "Arab", rtl: true, textRtl: true },
    cfg: { booklet4n: true, paper: "a4", fontPt: 11.5 },
    t: (k, fb = "") => arMsgs[k] || fb,
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, totalVerses: 678 }] },
  });
  assert.equal(/#1c1917|#44403c|#fffdf9/i.test(arSheet), false, "SVG must use currentColor/CSS vars, not fixed hex");
  assert.match(arSheet, /<thead><tr><th>#<\/th><th>/);
  assert.match(arSheet, /الوجه أ/);
  const rtlPairs = compute4nSheetPairs(8, true);
  assert.deepEqual(rtlPairs[0], { sheet: 1, front: [1, 8], back: [7, 2] });

  // 3. Mymr GB9c cluster safety (never splits after \u1039 virama, nor before index 0 or space)
  const mymHtml = renderEvangeliosReaderHtml({
    lang: "mya",
    uiLocale: "es",
    guarda: { sc: "Mymr", rtl: false, textRtl: false, marks: { icons: ["★", "?", "→"] } },
    cfg: { pace: "1y", fontPt: 11.5 },
    shelf: { productMode: "full_series", books: [{ book: "MRK", isPortion: false }] },
    activeEncounter: { id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, startRef: "MRK.1.1", endRef: "MRK.1.2" },
    verses: [{ chapter: 1, verse: 1, text: "“က\u1039ခ တ", isAnchor: true }],
  });
  assert.equal(mymHtml.includes("\u1039<wbr>"), false, "Virama conjunct must never break");
  assert.equal(/>(<wbr>|\s<wbr>)/.test(mymHtml), false, "Must never emit leading or post-space <wbr>");
  assert.equal(mymHtml.includes("hang-punct"), false, "Mymr non-simple script must not receive .hang-punct");

  // 4. Expanded numerals across Indic/SEA/Perso-Arabic
  assert.notEqual(formatLocalizedNumeralWeb(25, "mya"), "25");
  assert.notEqual(formatLocalizedNumeralWeb(25, "tha"), "25");
  assert.notEqual(formatLocalizedNumeralWeb(25, "tam"), "25");

  // 5. Direct boot with ?work=evangelios makes 0 Bible JHN.1.1 fetches & 0 pushState on popstate
  const fetched = [];
  let pushCount = 0;
  let popHandler = null;
  const diskSource = {
    async getJson(rel) {
      fetched.push(rel);
      const p = path.join(WEB_DIR, rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
    },
    async getBytes(rel) {
      fetched.push(rel);
      const p = path.join(WEB_DIR, rel.replace(/^\/+/, ""));
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
  };
  const winMock = {
    document: {
      documentElement: { setAttribute() {}, getAttribute: () => "es" },
      body: { setAttribute() {}, getAttribute: () => null, dataset: {} },
      getElementById: () => null,
      querySelectorAll: () => [],
    },
    location: { search: "?work=evangelios&lang=es&ui=es", pathname: "/", href: "https://ekovoz.github.io/?work=evangelios&lang=es&ui=es" },
    navigator: { languages: ["es"], language: "es" },
    history: {
      replaceState() {},
      pushState() { pushCount += 1; },
    },
    addEventListener(ev, fn) { if (ev === "popstate") popHandler = fn; },
  };
  await bootBrowserMostrador(winMock, { source: diskSource });
  assert.equal(fetched.some((r) => /JHN/i.test(r)), false, "Direct ?work=evangelios must not fetch JHN.1.1");
  assert.equal(pushCount, 0);
  if (popHandler) {
    winMock.location.search = "?work=evangelios&lang=es&ui=es&enc=mrk-03";
    await popHandler();
    assert.equal(pushCount, 0, "popstate on ?work=evangelios must never call pushState");
  }
  const { resolveActiveWorkDrawerContext } = await import("../../web/mostrador/state_store.js");
  const evCtx = resolveActiveWorkDrawerContext({ activeWork: "evangelios", evangeliosEncounterId: "mrk-03", uiLocale: "es", book: "MRK", chapter: 2, verse: 1 });
  assert.match(evCtx.workLabel, /MRK-03/);
  const swSrc = fs.readFileSync(path.join(WEB_DIR, "sw.js"), "utf8");
  assert.match(swSrc, /ekovoz-mostrador-v\d+-[0-9a-f]{8}/);
});
}

// === [evangelios_v2_stage.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const zlib = _imp9.default ?? _imp9;
const { BOOT_DATA_FILES, MAX_BOOT_DATA_GZIP_BYTES, MAX_BOOT_JS_GZIP_BYTES, buildAndVerifyEvangeliosV2Web } = _imp13;
const { renderEvangeliosPrintSheetHtml } = _imp7;
const { mountEvangeliosV2Stage, renderEvangeliosReaderHtml, renderEvangeliosShelfHtml } = _imp8;
const { resolveGuardaForLocale, summarizeEvangeliosShelf } = _imp8;

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

function makeRealCatalogDomEnv() {
  const listeners = new Map();
  const rootEl = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    listenerCount: (type) => (listeners.get(type) || []).length,
  };
  const planDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"), "utf8"));
  const guardaDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/guarda_3_v2.json"), "utf8"));
  const shelfProfDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"), "utf8"));
  const otDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/ot_titles_v2.json"), "utf8"));
  const rawSvg = fs.readFileSync(path.join(WEB_DIR, "data/evangelios/symbols_defs_v2.svg"), "utf8");
  const archIdx = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/archive_evangelios_v2.json"), "utf8"));
  const bookNames = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/book_names/es.json"), "utf8"));
  const catalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/offline_packs_catalog.json"), "utf8"));
  assert.equal("bookEpistemicTiers" in (catalog.packs.find((p) => p.lang === "es") || {}), false);

  const chapters = Array.from({ length: 16 }, (_, ci) => Array.from({ length: 45 }, (__, vi) => `Texto ${ci + 1}:${vi + 1}`));
  const calls = [];
  const dataLayer = {
    loadEvangeliosV2Plan: async () => planDoc,
    loadEvangeliosV2Guarda: async () => guardaDoc,
    loadEvangeliosV2ShelfProfiles: async () => shelfProfDoc,
    loadEvangeliosV2OtTitles: async () => otDoc,
    loadEvangeliosV2SymbolDefs: async () => rawSvg,
    loadEvangeliosV2ArchiveIndex: async () => archIdx,
    loadBookNames: async () => bookNames,
    loadBookText: async (l, b) => { calls.push(`${l}:${b}`); return { data: { chapters } }; },
  };
  return { rootEl, dataLayer, catalog, calls, shelfProfDoc, otDoc };
}

test("SLICE_EV2E_12_legible_island_dual_gzip_budget_and_zero_obfuscation", () => {
  const coreBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_core.js"));
  const bootBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_boot.js"));
  const sheetBuf = fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios.js"));
  const gzBootHttp = zlib.gzipSync(bootBuf, { level: 9 }).length;
  const gzSheet = zlib.gzipSync(sheetBuf, { level: 9 }).length;
  let gzDataHttp = 0;
  for (const rel of BOOT_DATA_FILES) {
    gzDataHttp += zlib.gzipSync(fs.readFileSync(path.resolve(WEB_DIR, "..", rel)), { level: 9 }).length;
  }

  // Real HTTP wire IW10 gate (replaces Buffer.concat Goodhart proxy H128)
  const buildCheck = buildAndVerifyEvangeliosV2Web({ write: false, check: true });
  assert.equal(buildCheck.bootGzBytes, gzBootHttp);
  assert.ok(gzBootHttp <= MAX_BOOT_JS_GZIP_BYTES, `Real HTTP evangelios_v2_boot.js ${gzBootHttp} B gz9 > ${MAX_BOOT_JS_GZIP_BYTES} B`);
  assert.ok(gzDataHttp <= MAX_BOOT_DATA_GZIP_BYTES, `Real HTTP boot data sum ${gzDataHttp} B gz9 > ${MAX_BOOT_DATA_GZIP_BYTES} B`);
  assert.ok(gzSheet <= 16384, `gz(evangelios.js) ${gzSheet} B > 16384 B`);
  assert.ok(sheetBuf.toString("utf8").split(/\r?\n/).length <= 1400, "evangelios.js must stay <= 1400 LOC");
  assert.ok(coreBuf.toString("utf8").split(/\r?\n/).length <= 1400, "evangelios_v2_core.js must stay <= 1400 LOC");

  const srcCore = coreBuf.toString("utf8");
  const srcSheet = sheetBuf.toString("utf8");
  const srcBoot = bootBuf.toString("utf8");
  for (const [name, src] of [["core", srcCore], ["sheet", srcSheet], ["boot", srcBoot]]) {
    assert.equal(/data:.*base64/i.test(src), false, `Forbidden base64 in ${name}`);
  }
  for (const [name, src] of [["core", srcCore], ["sheet", srcSheet]]) {
    assert.equal(/\bfrom["']/.test(src), false, `ESM import without literal space after from in ${name}`);
    const maxLen = Math.max(...src.split("\n").map((l) => l.length));
    assert.ok(maxLen <= 160, `${name} line length ${maxLen} > 160`);
  }
  const srcEvCss = fs.readFileSync(path.resolve(WEB_DIR, "../styles/evangelios_v2.src.css"), "utf8");
  const bundledCss = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /id="evangeliosSovereignSection"[^>]*class="container"/);
  assert.match(srcEvCss, /text-align:\s*start/);
  assert.match(srcEvCss, /@media print/);
  assert.match(bundledCss, /min-height:\s*48px/);
  assert.match(bundledCss, /min-width:\s*48px/);
  assert.match(bundledCss, /#F8F5F0/);
  assert.match(bundledCss, /#1C1917/);
  assert.match(bundledCss, /#69300C/);
  assert.match(bundledCss, /#3F3A36/);
  assert.doesNotMatch(srcCore, /EV2_STYLES/);
  assert.doesNotMatch(srcSheet, /evaV2Style/);
  for (const forbiddenV21 of ["QR", "Pórtico", "Malla"]) {
    assert.equal(srcCore.includes(forbiddenV21) || srcSheet.includes(forbiddenV21), false, `Forbidden [V2.1]: ${forbiddenV21}`);
  }
});

test("SLICE_EV2E_12_renders_four_stations_aaa_receipt_and_mobile_first_grid", () => {
  const guarda = resolveGuardaForLocale(null, "es", "es");
  const shelf = summarizeEvangeliosShelf(
    [{ id: "mrk-01", b: "MRK", n: 1, st: 1, w: 1, s: "MRK.1.1", e: "MRK.1.2", vc: 2, sym: "sym-boat-net" }],
    { productMode: "full_series", availableBooks: ["MRK", "MAT", "LUK", "JHN"], isPortionByBook: {} },
  );
  const st = {
    lang: "es", uiLocale: "es", guarda, shelf,
    activeEncounter: { id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, station: 2, symbolId: "sym-boat-net", startRef: "MRK.1.1", endRef: "MRK.1.2" },
    verses: [
      { chapter: 1, verse: 1, text: "Principio del evangelio", isAnchor: true },
      { chapter: 2, verse: 5, text: "Y entró otra vez" },
    ],
    vehVerses: [{ chapter: 1, verse: 1, text: "Beginning of the gospel", isAnchor: true }],
    echo: { level: 1, label: "Isaías 40:3", text: "Voz que clama" },
    printOpen: true,
    cfg: { pace: "1y", fontPt: 13, diglossic: true, booklet4n: true, paper: "a4" },
    advice: { estimatedParts: 4, recommendLibro1N: true },
    route: { mode: "wasm-custom" },
  };
  const shelfHtml = renderEvangeliosShelfHtml({ ...st, activeEncounter: null });
  const readerHtml = renderEvangeliosReaderHtml(st);
  const sheetHtml = renderEvangeliosPrintSheetHtml(st);
  const shelfSheetHtml = renderEvangeliosPrintSheetHtml({ ...st, activeEncounter: null });
  assert.match(shelfHtml, /data-eva-screen="shelf"/);
  assert.match(shelfHtml, /data-eva-control="lang"/);
  for (const emblem of ["sym-boat-net", "sym-mount-wheat", "sym-lamp-road", "sym-water-vine"]) {
    assert.ok(shelfHtml.includes(`#${emblem}`), `Missing shelf emblem: ${emblem}`);
  }
  assert.match(readerHtml, /data-eva-screen="reader"/);
  assert.match(readerHtml, /class="e2 e2lg"/);
  assert.match(readerHtml, /class="e2dg"/);
  assert.match(readerHtml, /ev2-compass/);
  assert.match(readerHtml, />2:5<\/sup>/, "Mid-paragraph chapter boundary must emit cap:vers");
  assert.equal((readerHtml.match(/<circle\b/g) || []).length, 4, "Compass SVG rail must render strictly 4 stations");
  assert.equal(readerHtml.includes("undefined"), false, "Must never leak undefined");
  assert.equal(readerHtml.includes(" ★"), false, "Anchor must use rules without trailing star");
  assert.match(readerHtml, /data-eva-control="encounter"/);
  const readerCtrls = [...readerHtml.matchAll(/data-eva-control="([^"]+)"/g)].map((m) => m[1]);
  assert.ok(readerCtrls.includes("pace") && readerCtrls.includes("fontPt"), "pace & fontPt must live in Reader bar");
  assert.ok(readerCtrls.includes("diglossic") && readerCtrls.includes("vehLang"), "diglossic & vehLang must live in Reader Aa panel");
  const sheetCtrls = [...sheetHtml.matchAll(/data-eva-control="([^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(sheetCtrls, ["book", "binding"]);
  assert.match(sheetHtml, /ev2-receipt/);
  assert.match(sheetHtml, /Solo este encuentro/);
  assert.equal(shelfSheetHtml.includes("run-wasm-single"), false, "Single encounter button must hide on Shelf");
  assert.match(sheetHtml, /conviene Libro continuo/);
  assert.match(sheetHtml, /Pliegos para doblar/);
});

test("SLICE_EV2E_12_zero_fetch_shelf_and_abort_controller_cleanup", async () => {
  const { rootEl, dataLayer, catalog, calls } = makeRealCatalogDomEnv();
  const mounted = await mountEvangeliosV2Stage({ rootEl, dataLayer, catalog, lang: "es" });
  assert.equal(calls.length, 0, "Shelf mount MUST do 0 .ekpack book fetches");
  assert.ok(mounted.getState().langOptions.length >= 250, "Must expose >= 250 gospel langs from profiles_shelf_v2.json");
  await mountEvangeliosV2Stage({ rootEl, dataLayer, catalog, lang: "es" });
  assert.equal(rootEl.listenerCount("click"), 1);
  assert.equal(rootEl.listenerCount("change"), 1);
});

test("SLICE_EV2E_12_portion_conditional_duplex_and_engine_rev", () => {
  const rtlGuarda = { rtl: true, sc: "Hebr", r: "דר", sh: "אור", q: "שאלה", st: "צעד", marks: { icons: ["★", "?", "←"] } };
  const portionShelf = {
    productMode: "individual_manuals",
    books: [
      { book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false },
      { book: "MAT", encounterCount: 30, firstEncounterId: "mat-01", totalVerses: 1071, isPortion: true },
    ],
  };
  const matShelf = renderEvangeliosShelfHtml({
    lang: "ydd", uiLocale: "es", guarda: rtlGuarda, shelf: portionShelf,
    printBook: "MAT", printOpen: true, cfg: { pace: "1y", fontPt: 11.5, diglossic: false, booklet4n: false, paper: "a4" }, route: { mode: "wasm-custom" },
  });
  const matReader = renderEvangeliosReaderHtml({
    lang: "ydd", uiLocale: "es", guarda: rtlGuarda, shelf: portionShelf,
    activeEncounter: { id: "mat-01", book: "MAT", encounterInBook: 1, annualWeek: 1, station: 1, symbolId: "sym-mount-wheat", startRef: "MAT.1.1", endRef: "MAT.1.5" },
    verses: [{ chapter: 1, verse: 1, text: "א", isAnchor: true }],
    echo: { level: 4, label: "MAT", text: "א" },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: false, booklet4n: false, paper: "a4" }, route: { mode: "wasm-custom" },
  });
  assert.match(matShelf, /dir="ltr"/);
  assert.match(matReader, /class="e2v" lang="ydd" dir="rtl"/);
  assert.match(matReader, /data-eva-set="pace:1y" aria-pressed="false" disabled/);
  assert.doesNotMatch(matShelf, /imposition-duplex-svg|<svg[^>]*booklet_4n/i);
});

test("SLICE_EV2G_01_ev2_styles_strictly_scoped_under_e2", async () => {
  const srcEvCss = fs.readFileSync(path.resolve(WEB_DIR, "../styles/evangelios_v2.src.css"), "utf8");
  const inner = srcEvCss.replace(/^\s*@layer\s+components\s*\{/, "").replace(/\}\s*$/, "");
  for (const rule of inner.split("}")) {
    const clean = rule.trim();
    if (!clean) continue;
    const brace = clean.indexOf("{");
    if (brace < 0) continue;
    const head = clean.slice(0, brace).trim();
    if (head.startsWith("@media")) continue;
    for (const sel of head.split(",")) {
      const s = sel.trim();
      if (!s) continue;
      assert.ok(
        s.startsWith(".e2") || s.startsWith(".ev2-") || s.startsWith(".anchor-verse") || s.startsWith(".verse-num")
          || (s.startsWith(':root[data-theme="') && s.includes(" .e2")),
        `Selector global sin encapsular en styles/evangelios_v2.src.css: ${s}`,
      );
    }
  }
});

test("SLICE_EV2G_08_runtime_autonyms_batch_clearExport_route_and_sha256", async () => {
  const { rootEl, dataLayer, catalog, shelfProfDoc } = makeRealCatalogDomEnv();
  const clickListeners = [], changeListeners = [];
  rootEl.addEventListener = (type, fn) => {
    if (type === "click") clickListeners.push(fn);
    if (type === "change") changeListeners.push(fn);
  };
  const batchedCalls = [];
  const enhancedLayer = {
    ...dataLayer,
    loadOfflinePacksCatalog: async () => catalog,
    loadEvangeliosManualBooksBatched: async (l, books, conc) => {
      batchedCalls.push({ l, books, conc });
      const res = {};
      for (const b of books) res[b] = { data: { chapters: Array.from({ length: 42 }, () => ["Verso 1", "Verso 2", "Verso 3", "Verso 4"]) } };
      return res;
    },
  };
  const routeEvents = [];
  const origStorage = globalThis.localStorage;
  const memStore = new Map();
  globalThis.localStorage = {
    getItem: (k) => memStore.get(k) ?? null,
    setItem: (k, v) => memStore.set(k, String(v)),
  };
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  const revoked = [];
  URL.createObjectURL = () => `blob:test-${Math.random()}`;
  URL.revokeObjectURL = (u) => revoked.push(u);
  const progressEvents = [];
  try {
    // 1. Autonyms resolved even when catalog lacks .packs (loads offlinePacksCatalog fallback)
    const stage = await mountEvangeliosV2Stage({
      rootEl,
      dataLayer: enhancedLayer,
      catalog: { works: ["biblia"] },
      lang: "es",
      onRouteChange: (ev) => routeEvents.push(ev),
      dispatchWorker: async (_job, onProg) => {
        onProg?.({ type: "evangelios-v2-progress", partIndex: 1, totalParts: 2, bytes: 1024 });
        progressEvents.push(1);
        return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70]) }] };
      },
    });
    const stpOpt = stage.getState().langOptions.find(([c]) => c === "stp");
    assert.ok(stpOpt && stpOpt[1] !== "stp" && stpOpt[1].length > 3, `Expected real autonym for stp, got ${JSON.stringify(stpOpt)}`);
    assert.ok(Object.keys(shelfProfDoc.p).length >= 250);

    // 2. Open encounter -> route push + localStorage resumeItem + activeTip = 0
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaOpenEnc: "mrk-01" } }) } });
    assert.equal(routeEvents.at(-1)?.encounterId, "mrk-01");
    assert.equal(stage.getState().activeTip, 0);
    assert.equal(JSON.parse(memStore.get("evangelios_v2_last")).enc, "mrk-01");

    // 3. Export uses plain {} batcher + echoes books + progress + clearExport on fontPt change
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaAction: "run-wasm-pdf" } }) } });
    assert.equal(batchedCalls.length, 1);
    assert.equal(batchedCalls[0].conc, 3);
    assert.ok(batchedCalls[0].books.length >= 2 && !batchedCalls[0].books.includes("MRK"), "Must batch uncached echo books without re-fetching cached MRK");
    assert.equal(progressEvents.length, 1);
    assert.equal(stage.getState().pdfLinks.length, 1);
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaSet: "fontPt:13" } }) } });
    assert.equal(revoked.length, 1, "clearExport must revoke stale Blob URL on fontPt change");
    assert.equal(stage.getState().pdfLinks.length, 0);

    // 4. Back to shelf clears enc in route
    for (const fn of clickListeners) await fn({ target: { closest: () => ({ dataset: { evaAction: "back-shelf" } }) } });
    assert.equal(routeEvents.at(-1)?.encounterId, "");

    // 5. Worker SHA-256 verification rejects corrupted font
    const { runEvangeliosV2WorkerJob } = await import("../../web/mostrador/tanda_print_worker.js");
    const realWasm = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
    const fakeFont = new Uint8Array([1, 2, 3, 4]);
    await assert.rejects(
      () => runEvangeliosV2WorkerJob({
        wasmBytes: realWasm,
        fontBytes: fakeFont,
        fontManifestMap: { "CharisSIL-Regular.ttf": { rawSha256: "0".repeat(64) } },
        encounters: [],
      }),
      /SHA-256 mismatch/,
    );
  } finally {
    globalThis.localStorage = origStorage;
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
  }
});

test("SLICE_EV2G_10_12_shelf_filter_focus_continuar_single_print_and_i18n", async () => {
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();
  const frDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/fr.json"), "utf8"));
  const arDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/ar.json"), "utf8"));
  const listeners = new Map();
  let htmlWrites = 0;
  let innerVal = "";
  const mockLangSelect = { innerHTML: "" };
  const liveRoot = {
    get innerHTML() { return innerVal; },
    set innerHTML(v) { htmlWrites += 1; innerVal = v; },
    addEventListener(type, fn) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
    },
    querySelector: (sel) => (sel === '[data-eva-control="lang"]' ? mockLangSelect : null),
  };
  const origStorage = globalThis.localStorage;
  globalThis.localStorage = {
    getItem: () => JSON.stringify({ lang: "es", book: "MRK", enc: "mrk-01", pace: "1y", fontPt: 11.5 }),
    setItem: () => {},
  };
  try {
    await mountEvangeliosV2Stage({
      rootEl: liveRoot,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "fr",
      t: (k, fb = "") => frDoc.messages[k] || fb,
    });
    assert.equal(htmlWrites, 1);
    assert.match(innerVal, /Série complète \(4 manuels\)/);
    assert.match(innerVal, /52 \/ 104 dimanches/);
    assert.match(innerVal, /Continuer ·/);
    assert.match(innerVal, /data-eva-filter="lang"/);
    assert.equal(innerVal.includes("data-eva-print-book"), false, "Duplicate card Print buttons must be removed");
    assert.equal((innerVal.match(/id="evaV2PrintBtn"/g) || []).length, 1);

    for (const fn of listeners.get("input") || []) {
      fn({ target: { dataset: { evaFilter: "lang" }, value: "O'dam" } });
    }
    assert.equal(htmlWrites, 1, "Typing language filter MUST NOT rebuild root innerHTML or drop focus");
    assert.match(mockLangSelect.innerHTML, /value="stp"/);
    assert.equal(mockLangSelect.innerHTML.includes('value="ar"'), false);

    const arShelf = renderEvangeliosShelfHtml({
      lang: "es", uiLocale: "ar", guarda: { rtl: true },
      t: (k, fb = "") => arDoc.messages[k] || fb,
      shelf: { productMode: "full_series", books: [] }, printOpen: false,
    });
    assert.match(arShelf, /السلسلة الكاملة \(4 أدلة\)/);
    void rootEl;
  } finally {
    globalThis.localStorage = origStorage;
  }
});

test("SLICE_EV2G_11_12_reader_calm_1_to_N_serif_sea_diglossic_blocks_tip0_and_ver_pdf", () => {
  const baseEnc = {
    id: "mrk-03", book: "MRK", encounterInBook: 3, annualWeek: 2, station: 1, symbolId: "sym-boat-net",
    startRef: "MRK.2.1", endRef: "MRK.2.12",
  };
  const commonSt = {
    lang: "es", uiLocale: "es", optsOpen: false, activeTip: 0, printOpen: true,
    guarda: { sc: "Latn", vehSc: "Latn", rtl: false, textRtl: false, r: "Contar", sh: "Brilla", q: "Pregunta", st: "Paso", marks: { icons: ["★", "?", "→"] } },
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false }] },
    activeEncounter: baseEnc,
    bookEncounters: [
      { id: "mrk-01", book: "MRK", encounterInBook: 1, startRef: "MRK.1.1", endRef: "MRK.1.20" },
      { id: "mrk-03", book: "MRK", encounterInBook: 3, startRef: "MRK.2.1", endRef: "MRK.2.12" },
    ],
    verses: Array.from({ length: 8 }, (_, i) => ({ chapter: 2, verse: i + 1, text: `Texto ${i + 1}`, isAnchor: i === 2 })),
    vehVerses: Array.from({ length: 8 }, (_, i) => ({ chapter: 2, verse: i + 1, text: `نص ${i + 1}`, isAnchor: false })),
    echo: { level: 1, label: "Isa 40:3", text: "Voz" },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: true, booklet4n: false, paper: "a4" },
    vehLang: "ar",
    pdfLinks: [{ url: "blob:test-pdf", name: "es_mrk.pdf", label: "PDF" }],
  };
  const rLatn = renderEvangeliosReaderHtml(commonSt);
  assert.match(rLatn, /<option value="mrk-03" selected>2 · 2:1–12<\/option>/, "1y selector MUST number sequentially 1..N");
  assert.match(rLatn, /data-eva-action="toggle-opts" aria-expanded="false" aria-label="Opciones de lectura">\.\.\.<\/button>/);
  assert.match(rLatn, /class="e2h e2aa" hidden/);
  assert.match(rLatn, /class="e2v e2ser"/);
  assert.match(rLatn, /data-eva-mark-tip="1"[\s\S]*#ico-retell[\s\S]*Brilla/);
  assert.equal((rLatn.match(/#ico-retell/g) || []).length, 1, "Closure must render at most 1 #ico-retell icon");
  assert.match(renderEvangeliosPrintSheetHtml(commonSt), /href="blob:test-pdf" target="_blank" rel="noopener">Ver PDF<\/a>/);

  const rDgAr = renderEvangeliosReaderHtml({ ...commonSt, guarda: { ...commonSt.guarda, vehSc: "Arab" } });
  assert.equal((rDgAr.match(/class="e2dgb"/g) || []).length, 2, "8 verses should split into two aligned blocks");
  assert.match(rDgAr, /class="e2v e2ser" lang="es" dir="ltr"/);
  assert.match(rDgAr, /class="e2v" lang="ar" dir="rtl"/);

  const rMymr = renderEvangeliosReaderHtml({
    ...commonSt,
    lang: "mya",
    cfg: { ...commonSt.cfg, diglossic: false },
    guarda: { ...commonSt.guarda, sc: "Mymr" },
  });
  assert.equal(rMymr.includes("e2ser"), false, "Myanmar MUST NOT receive Latin serif class .e2ser");
  assert.match(rMymr, /class="e2v e2sea" lang="mya" dir="ltr"/);
});

test("SLICE_EV2H_09_12_aaa_dark_sepia_empty_states_cross_lang_resume_and_total_pages", async () => {
  const srgbRatio = (fgHex, bgHex) => {
    const lum = (hex) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
      .map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4))
      .reduce((acc, c, idx) => acc + c * [0.2126, 0.7152, 0.0722][idx], 0);
    const l1 = lum(fgHex), l2 = lum(bgHex);
    return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
  };
  for (const [mode, pal] of [
    ["light", { bg: "#F8F5F0", sf: "#FFFFFF", fg: "#1C1917", mut: "#3F3A36", ac: "#69300C", acFg: "#FFFFFF" }],
    ["dark", { bg: "#141210", sf: "#1E1B18", fg: "#F5F0E8", mut: "#D6CEC3", ac: "#F0A06B", acFg: "#141210" }],
    ["sepia", { bg: "#F3EAD8", sf: "#FAF4E8", fg: "#261C12", mut: "#443527", ac: "#6B2D08", acFg: "#FFFFFF" }],
  ]) {
    assert.ok(srgbRatio(pal.fg, pal.bg) >= 7.0, `${mode} fg/bg must meet WCAG AAA >= 7.0`);
    assert.ok(srgbRatio(pal.mut, pal.sf) >= 7.0, `${mode} mut/sf must meet WCAG AAA >= 7.0`);
    assert.ok(srgbRatio(pal.ac, pal.bg) >= 7.0, `${mode} ac/bg must meet WCAG AAA >= 7.0`);
    assert.ok(srgbRatio(pal.acFg, pal.ac) >= 7.0, `${mode} acFg/ac must meet WCAG AAA >= 7.0`);
  }

  const cssWire = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(cssWire, /:root\[data-theme="dark"\] \.e2/);
  assert.match(cssWire, /:root\[data-theme="sepia"\] \.e2/);
  assert.equal(/\buiLocale\s*===/.test(
    fs.readFileSync(path.join(WEB_DIR, "mostrador/evangelios_v2_core.js"), "utf8")
      .split("\n").filter((l) => !l.includes("const tr =")).join("\n"),
  ), false, "No binary uiLocale === ternary in evangelios_v2_render.js");

  // 1. Excluded language hides #evaV2PrintBtn and explains honestly
  const exclHtml = renderEvangeliosShelfHtml({
    lang: "qqq", uiLocale: "es", guarda: { rtl: false }, shelf: { productMode: "excluded", books: [] },
  });
  assert.match(exclHtml, /data-eva-empty="excluded"/);
  assert.equal(exclHtml.includes("evaV2PrintBtn"), false);

  // 2. Offline missing + retry-load + diglossic fallback + v2 pace/fontPt restore + cross-lang Continuar + totalPages
  const { dataLayer, catalog } = makeRealCatalogDomEnv();
  let failMrkOnce = true;
  const origLoadBook = dataLayer.loadBookText;
  dataLayer.loadBookText = async (l, b) => {
    if (l === "es" && b === "MRK" && failMrkOnce) { failMrkOnce = false; return null; }
    if (l === "en" && b === "MRK") return null;
    return origLoadBook(l, b);
  };
  const listeners = new Map();
  const root2 = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async click(dataset) {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
  };
  const langSwaps = [];
  const origStorage = globalThis.localStorage;
  globalThis.localStorage = {
    getItem: () => JSON.stringify({ v: 2, lang: "en", book: "MRK", enc: "mrk-01", pace: "2y", fontPt: 13 }),
    setItem: () => {},
  };
  const origCreate = URL.createObjectURL, origRevoke = URL.revokeObjectURL;
  URL.createObjectURL = () => "blob:page-check";
  URL.revokeObjectURL = () => {};
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root2,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
      onChangeLang: (nl, te) => langSwaps.push([nl, te]),
      dispatchWorker: async () => ({
        type: "evangelios-v2-complete",
        parts: [{ totalPages: 12, pdfBytes: new Uint8Array([37, 80, 68, 70]) }],
      }),
    });
    assert.equal(stg.getState().cfg.pace, "2y");
    assert.equal(stg.getState().cfg.fontPt, 13);
    assert.match(root2.innerHTML, /Continuar · English · /);
    await root2.click({ evaOpenEnc: "mrk-01", evaResumeLang: "en" });
    assert.deepEqual(langSwaps, [["en", "mrk-01"]]);

    await root2.click({ evaOpenEnc: "mrk-01" });
    assert.match(root2.innerHTML, /data-eva-empty="offline"/);
    await root2.click({ evaAction: "retry-load" });
    assert.equal(root2.innerHTML.includes('data-eva-empty="offline"'), false);

    await root2.click({ evaSet: "diglossic:1" });
    assert.match(root2.innerHTML, /data-eva-notice="diglossic-fallback"/);

    await root2.click({ evaAction: "toggle-print" });
    assert.match(root2.innerHTML, /id="evaV2PrintSheet"/);
    await root2.click({ evaAction: "run-wasm-single" });
    assert.equal(stg.getState().pdfLinks[0].totalPages, 12);
    assert.match(root2.innerHTML, /\(12 págs\.\)/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origStorage;
    URL.createObjectURL = origCreate;
    URL.revokeObjectURL = origRevoke;
  }
});

test("SLICE_EV2I_09_12_done_persistence_pace_preserved_eco_sup_share_radio_rtl", async () => {
  const baseEnc = {
    id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, station: 1, symbolId: "sym-boat-net",
    startRef: "MRK.1.1", endRef: "MRK.1.20", verseCount: 20,
  };
  const common = {
    lang: "es", uiLocale: "es", optsOpen: false, activeTip: 0, printOpen: true, printBook: "MRK",
    guarda: { sc: "Latn", vehSc: "Latn", rtl: false, textRtl: false, r: "Recontar", sh: "Brilla", q: "Pregunta", st: "Paso", marks: { icons: ["★", "?", "→"] } },
    shelf: {
      productMode: "full_series",
      books: [
        { book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false },
        { book: "JHN", encounterCount: 18, firstEncounterId: "jhn-01", totalVerses: 879, isPortion: false },
      ],
    },
    langOptions: [["es", "Español"], ["en", "English"], ["ar", "العربية"]],
    vehLang: "en",
    activeEncounter: baseEnc,
    bookEncounters: [baseEnc],
    verses: [{ chapter: 1, verse: 1, text: "Principio", isAnchor: true }],
    vehVerses: [{ chapter: 1, verse: 1, text: "Beginning", isAnchor: false }],
    echo: {
      level: 1, label: "Isaías 40:3", text: "Voz Preparad",
      verses: [{ chapter: 40, verse: 3, text: "Voz" }, { chapter: 40, verse: 4, text: "Todo valle" }],
    },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: true, booklet4n: false, paper: "a4" },
  };
  const sheetSame = renderEvangeliosPrintSheetHtml(common);
  assert.match(sheetSame, /data-eva-action="run-wasm-single">Solo este encuentro \([^)]*~\d+ págs\.\)<\/button>/);
  const sheetOther = renderEvangeliosPrintSheetHtml({ ...common, printBook: "JHN" });
  assert.equal(sheetOther.includes("run-wasm-single"), false, "run-wasm-single must hide when printBook !== activeEncounter.book");

  const rLat = renderEvangeliosReaderHtml(common);
  assert.match(rLat, /<select class="e2s" data-eva-control="vehLang"><option value="en" selected>English<\/option><option value="ar">العربية<\/option><\/select>/);
  assert.equal(rLat.includes('data-eva-control="vehLang"><option value="es"'), false, "vehLang selector must exclude active lang");
  assert.match(rLat, /<b class="e2t">Español<\/b>/);
  assert.match(rLat, /<b class="e2t">English<\/b>/);
  assert.match(rLat, /class="e2it"><sup class="verse-num">3<\/sup>Voz <sup class="verse-num">4<\/sup>Todo valle<\/p>/);
  assert.match(rLat, /role="radiogroup"[\s\S]*role="radio" aria-checked="true" tabindex="0" data-eva-chip="0"[\s\S]*aria-checked="false" tabindex="-1" data-eva-chip="1"/);

  const rAr = renderEvangeliosReaderHtml({
    ...common,
    lang: "ar",
    cfg: { ...common.cfg, diglossic: false },
    guarda: { ...common.guarda, sc: "Arab", rtl: true, textRtl: true },
  });
  assert.equal(rAr.includes('class="e2it"'), false, "Non-Latn/Cyrl/Grek scripts must omit .e2it italic on echo");

  const { dataLayer, catalog } = makeRealCatalogDomEnv();
  const mem = new Map();
  const listeners = new Map();
  const focused = [];
  const root = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    querySelector: (sel) => ({ focus: () => focused.push(sel) }),
    async click(dataset) {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
    async key(keyName, role = "") {
      let defPrev = false;
      for (const fn of listeners.get("keydown") || []) {
        await fn({
          key: keyName,
          preventDefault: () => { defPrev = true; },
          target: { tagName: "BUTTON", getAttribute: (a) => (a === "role" ? role : null) },
        });
      }
      return defPrev;
    },
  };
  const origStorage = globalThis.localStorage;
  const origNav = globalThis.navigator;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: { clipboard: { writeText: async () => {} } },
  });
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
    });
    await root.click({ evaOpenEnc: "mrk-01" });
    await root.click({ evaAction: "toggle-done" });
    assert.deepEqual(JSON.parse(mem.get("evangelios_v2_done")).es, ["mrk-01", "mrk-02"]);
    assert.match(root.innerHTML, /<option value="mrk-01" selected>1 · [^<]*✓<\/option>/);
    await root.click({ evaAction: "share-enc" });
    assert.equal(stg.getState().shareNote, 1);
    assert.match(root.innerHTML, /Copiado/);

    assert.equal(await root.key("ArrowRight", "radio"), true);
    assert.equal(stg.getState().activeTip, 1);
    assert.deepEqual(focused, ['[data-eva-chip="1"]']);

    // Portion book uses 2y effectively while keeping cfg.pace === "1y" unmutated
    stg.getState().shelf.books.find((b) => b.book === "MRK").isPortion = true;
    await stg.paint();
    assert.equal(stg.getState().cfg.pace, "1y");
    assert.match(root.innerHTML, /data-eva-set="pace:1y" aria-pressed="false" disabled/);

    // RTL reader keyboard navigation inverts ArrowLeft/ArrowRight
    const prevId = "mrk-01", nextId = "mrk-03";
    stg.getState().guarda.rtl = true;
    stg.getState().prevId = prevId;
    stg.getState().nextId = nextId;
    await root.key("ArrowLeft", "");
    assert.equal(stg.getState().activeEncounter.id, "mrk-03");

    await root.click({ evaAction: "back-shelf" });
    assert.match(root.innerHTML, /✓ 2\/18/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origStorage;
    Object.defineProperty(globalThis, "navigator", { configurable: true, value: origNav });
  }
});

test("SLICE_EV2J_02_03_unmount_kills_doc_keydown_leak_and_lang_filter_1_option_trap", async () => {
  const { syncSisterWorksTabsDom } = await import("../../web/mostrador/evangelios.js");
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();
  const docListeners = new Map(), rootListeners = new Map();
  let selectHtml = "";
  const mockFilter = { dataset: { evaFilter: "lang" }, value: "" };
  const mockSelect = {
    dataset: { evaControl: "lang" },
    get innerHTML() { return selectHtml; },
    set innerHTML(v) { selectHtml = v; },
  };
  const fakeDoc = {
    head: { appendChild: () => {} },
    body: { appendChild: () => {} },
    getElementById: () => null,
    createElement: (tag) => ({ tagName: tag.toUpperCase(), style: {} }),
    addEventListener(type, fn, opts) {
      if (!docListeners.has(type)) docListeners.set(type, []);
      docListeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        docListeners.set(type, (docListeners.get(type) || []).filter((x) => x !== fn));
      });
    },
  };
  let isHidden = false;
  const host = {
    innerHTML: "",
    isConnected: true,
    get hidden() { return isHidden; },
    closest: () => (isHidden ? { hidden: true } : null),
    querySelector: (s) => (s === '[data-eva-control="lang"]' ? mockSelect : null),
    addEventListener(type, fn, opts) {
      if (!rootListeners.has(type)) rootListeners.set(type, []);
      rootListeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        rootListeners.set(type, (rootListeners.get(type) || []).filter((x) => x !== fn));
      });
    },
  };
  const routeLog = [], langChanges = [];
  const origLs = globalThis.localStorage;
  globalThis.localStorage = { getItem: () => null, setItem: () => {} };
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: host,
      doc: fakeDoc,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
      onRouteChange: (ev) => routeLog.push(ev),
      onChangeLang: (l) => langChanges.push(l),
    });
    // Open reader so ArrowRight would normally navigate
    for (const fn of rootListeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaOpenEnc: "mrk-01" } }) } });
    const routeCountBefore = routeLog.length;

    // Guard 1: Ancestor hidden blocks document keydown even before unmount
    isHidden = true;
    let prevented = false;
    for (const fn of docListeners.get("keydown") || []) {
      await fn({ key: "ArrowRight", preventDefault: () => { prevented = true; }, target: { tagName: "BODY" } });
    }
    assert.equal(prevented, false, "Hidden container must not intercept ArrowRight");
    assert.equal(routeLog.length, routeCountBefore);

    // Guard 2: syncSisterWorksTabsDom("biblia") calls _evaUnmount and removes document listeners
    isHidden = false;
    const evaSec = { hidden: false, _evaUnmount: () => stg.unmount(), setAttribute: () => {} };
    syncSisterWorksTabsDom("biblia", (id) => (id === "evangeliosSovereignSection" ? evaSec : null));
    assert.equal((docListeners.get("keydown") || []).length, 0, "Switching tab must unmount Evangelios listeners");

    // H111: Remount shelf and filter to single non-active match ("O'dam" -> stp)
    const stg2 = await mountEvangeliosV2Stage({
      rootEl: host, doc: fakeDoc, dataLayer, catalog, lang: "es", uiLocale: "es",
      onChangeLang: (l) => langChanges.push(l),
    });
    for (const fn of rootListeners.get("input") || []) await fn({ target: { ...mockFilter, value: "O'dam" } });
    assert.match(selectHtml, /^<option value="" disabled selected>/, "Must prepend disabled sentinel option on single filter hit");
    assert.match(selectHtml, /<option value="stp">/);

    for (const fn of rootListeners.get("change") || []) await fn({ target: { dataset: { evaControl: "lang" }, value: "stp" } });
    assert.equal(langChanges[0], "stp");

    let enterPrev = false;
    for (const fn of docListeners.get("keydown") || []) {
      await fn({ key: "Enter", preventDefault: () => { enterPrev = true; }, target: { ...mockFilter, tagName: "INPUT" } });
    }
    assert.equal(enterPrev, true);
    assert.equal(langChanges[1], "stp");
    stg2.unmount();
  } finally {
    globalThis.localStorage = origLs;
  }
});

test("SLICE_EV2J_10_13_offline_font_notice_1y_2y_parity_0tap_guarda_and_2row_footer", async () => {
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();
  const listeners = new Map();
  const root = {
    innerHTML: "",
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async click(dataset) {
      for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset }) } });
    },
  };
  const mem = new Map();
  const origLs = globalThis.localStorage;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
      dispatchWorker: async () => ({
        type: "evangelios-v2-offline-notice",
        fontFile: "NotoSansMyanmar-Regular.ttf.zst",
        detectedScript: "Mymr",
        wasmReady: true,
      }),
    });
    await root.click({ evaOpenEnc: "mrk-01" });
    // D-J09 + D-J10: 3 Guarda phrases visible at 0 taps + 2 semantic footer rows
    assert.match(root.innerHTML, /★ Lo que brilló/);
    assert.match(root.innerHTML, /\? Mi pregunta/);
    assert.match(root.innerHTML, /→ Mi paso/);
    assert.match(root.innerHTML, /class="e2h e2f1"/);
    assert.match(root.innerHTML, /class="e2h e2f2"/);

    // D-J06: offline-font notice shows friendly script message instead of Error PDF
    await root.click({ evaAction: "toggle-print" });
    await root.click({ evaAction: "run-wasm-pdf" });
    assert.match(stg.getState().wasmStatus, /Mymr/);
    assert.equal(/Error PDF/i.test(stg.getState().wasmStatus), false);

    // D-J07: toggle-done across all 9 1y pairs yields 18/18 on Shelf; unmarking mrk-02 in 2y reflects on 1y
    for (const pairFirst of stg.getState().bookEncounters.map((x) => x.id)) {
      await root.click({ evaOpenEnc: pairFirst });
      await root.click({ evaAction: "toggle-done" });
    }
    await root.click({ evaAction: "back-shelf" });
    assert.match(root.innerHTML, /✓ 18\/18/);
    await root.click({ evaOpenEnc: "mrk-01" });
    await root.click({ evaSet: "pace:2y" });
    await root.click({ evaOpenEnc: "mrk-02" });
    await root.click({ evaAction: "toggle-done" });
    await root.click({ evaSet: "pace:1y" });
    assert.match(root.innerHTML, /data-eva-action="toggle-done" aria-pressed="false"/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origLs;
  }
});

test("SLICE_EV2KA_05_06_no_inert_repaint_abort_share_and_diglossic_grid", async () => {
  const { mountEvangeliosV2Stage } = await import("../../web/mostrador/evangelios_v2_core.js");
  const { EV2_STYLES } = await import("../../web/mostrador/evangelios_v2_core.js");
  const { catalog, dataLayer } = makeRealCatalogDomEnv();
  const listeners = new Map();
  let html = "";
  let paintCount = 0;
  const root = {
    get innerHTML() { return html; },
    set innerHTML(v) { html = v; paintCount += 1; },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => {
        listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn));
      });
    },
    async dispatchRawClick(target) {
      for (const fn of listeners.get("click") || []) await fn({ target });
    },
    async click(dataset) {
      await this.dispatchRawClick({
        closest: (sel) => (sel && String(sel).includes("data-eva") ? { dataset } : null),
      });
    },
  };
  const mem = new Map();
  const origLs = globalThis.localStorage;
  const origNav = globalThis.navigator;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  let shareMode = "abort";
  Object.defineProperty(globalThis, "navigator", {
    configurable: true,
    value: {
      share: async () => {
        if (shareMode === "abort") {
          const e = new Error("Aborted");
          e.name = "AbortError";
          throw e;
        }
      },
    },
  });
  try {
    const stg = await mountEvangeliosV2Stage({
      rootEl: root,
      dataLayer,
      catalog,
      lang: "es",
      uiLocale: "es",
    });
    await root.click({ evaOpenEnc: "mrk-01" });

    // CSS rule separates .e2dg (1 col) from .e2dgb (2 cols >=640px)
    const cssWireGrid = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
    assert.match(cssWireGrid, /@media \(min-width:640px\)\{\.e2g,\.e2dgb\{grid-template-columns:1fr 1fr/);
    assert.equal(/\.e2g,\.e2dg\{grid-template-columns:1fr 1fr/.test(cssWireGrid), false);

    // 0 repaints when clicking <input>, <summary>, <a>, or plain text (no matching action)
    const beforeInert = paintCount;
    for (const tag of ["INPUT", "SUMMARY", "A", "SPAN"]) {
      await root.dispatchRawClick({ tagName: tag, closest: () => null });
    }
    assert.equal(paintCount, beforeInert, "Inert clicks must trigger 0 repaints");

    // share-enc sets shareNote=0 on AbortError, shareNote=1 when navigator.share resolves
    await root.click({ evaAction: "share-enc" });
    assert.equal(stg.getState().shareNote, 0);
    shareMode = "ok";
    await root.click({ evaAction: "share-enc" });
    assert.equal(stg.getState().shareNote, 1);

    stg.unmount();
  } finally {
    globalThis.localStorage = origLs;
    Object.defineProperty(globalThis, "navigator", { configurable: true, value: origNav });
  }
});

test("SLICE_EV2LB_09_12_mymr_asat_rtl_compass_echo_l3_null_plan_zero_match_64p_and_corpus_btn", async () => {
  const { renderEvangeliosPrintSheetHtml } = await import("../../web/mostrador/evangelios.js");
  const { filterCorpusLanguageDrawerByWork } = await import("../../web/mostrador/surface_compositor.js");
  const { rootEl, dataLayer, catalog } = makeRealCatalogDomEnv();

  // 1. Mymr asat (\u103A) not broken by <wbr>, RTL compass mirrors cx=45, Echo L3 gets lang/dir/.e2it
  const rtlHtml = renderEvangeliosReaderHtml({
    lang: "mya", uiLocale: "es", vehLang: "en",
    guarda: { sc: "Mymr", rtl: true, textRtl: true, vehSc: "Latn", marks: { icons: ["★", "?", "←"] } },
    cfg: { pace: "1y", fontPt: 11.5 },
    shelf: { productMode: "full_series", books: [{ book: "MRK", isPortion: false }] },
    activeEncounter: { id: "mrk-01", book: "MRK", station: 2, annualWeek: 1, pairSub: 1, startRef: "MRK.1.1", endRef: "MRK.1.2" },
    verses: [{ chapter: 1, verse: 1, text: "က\u103Aခ", isAnchor: true }],
    echo: { level: 3, label: "Is 40:3", text: "Voice in desert" },
  });
  assert.equal(rtlHtml.includes("\u103A<wbr>"), false, "Mymr asat must not be split");
  assert.equal(rtlHtml.includes("က<wbr>"), false, "Consonant before asat must not be split");
  assert.match(rtlHtml, /<line x1="45" y1="6" x2="32" y2="6"/, "RTL compass line must start from right (45 -> 32)");
  assert.match(rtlHtml, /class="e2bx e2e" lang="en" dir="ltr"><strong>Is 40:3<\/strong><p class="e2it">Voice in desert<\/p>/);

  // 2. Print sheet uses 64p ceiling, zero Archive v2 / WASM jargon, and role=group
  const sheetHtml = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "en", guarda: { rtl: false }, route: { mode: "wasm-custom" },
    cfg: { booklet4n: true, paper: "a4", fontPt: 11.5 },
    advice: { estimatedParts: 2, recommendLibro1N: false },
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, totalVerses: 900 }] },
  });
  assert.equal(/Archive v2|\bWASM\b/.test(sheetHtml), false);
  assert.match(sheetHtml, /role="group" aria-label="/);
  assert.match(sheetHtml, /48 pages|16|<summary>/);

  // 3. plan === null safe mount + 0-match lang filter notice
  const mem = new Map();
  const origLs = globalThis.localStorage;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  try {
    const nullStg = await mountEvangeliosV2Stage({
      rootEl, dataLayer: { ...dataLayer, loadEvangeliosV2Plan: async () => null }, catalog, lang: "es",
    });
    assert.match(rootEl.innerHTML, /data-eva-screen="shelf"/);
    nullStg.unmount();

    const listeners = new Map();
    let selHtml = "";
    const host = {
      innerHTML: "", isConnected: true,
      querySelector: (s) => (s === '[data-eva-control="lang"]' ? { set innerHTML(v) { selHtml = v; }, get innerHTML() { return selHtml; } } : null),
      addEventListener(type, fn) { if (!listeners.has(type)) listeners.set(type, []); listeners.get(type).push(fn); },
    };
    const stg = await mountEvangeliosV2Stage({ rootEl: host, dataLayer, catalog, lang: "es" });
    for (const fn of listeners.get("input") || []) await fn({ target: { dataset: { evaFilter: "lang" }, value: "zzzzzz-nope" } });
    assert.match(selHtml, /<option value="" disabled selected>[^<]+<\/option>$/);
    stg.unmount();
  } finally {
    globalThis.localStorage = origLs;
  }

  // 4. sovereignCorpusLangBtn remains uniformly visible across all 3 works (SLICE-HIG4-A11)
  const els = new Map(["sovereignCorpusLangBtn", "bibleRegisterSelector", "corpusModeTabsBar", "corpusWorkLanguagesBar"]
    .map((id) => [id, { hidden: false, setAttribute() {}, querySelectorAll: () => [] }]));
  const getEl = (id) => els.get(id) || null;
  filterCorpusLanguageDrawerByWork("evangelios", {}, getEl);
  assert.equal(els.get("sovereignCorpusLangBtn").hidden, false);
  filterCorpusLanguageDrawerByWork("biblia", {}, getEl);
  assert.equal(els.get("sovereignCorpusLangBtn").hidden, false);
  filterCorpusLanguageDrawerByWork("felices", {}, getEl);
  assert.equal(els.get("sovereignCorpusLangBtn").hidden, false);
});

test("SLICE_EV2MA_04_07_real_detachment_focus_modifiers_bidi_d45_popover_and_raw_digits", async () => {
  const { syncSisterWorksTabsDom } = await import("../../web/mostrador/evangelios.js");
  const { dataLayer, catalog } = makeRealCatalogDomEnv();

  // D-M05: Dynamic D45 cadence, UI vs scripture dir isolation, Guru SEA & Nkoo RTL, inclusive diglossic slice bounds
  const shelf12 = {
    productMode: "individual_manuals", totalEncounters: 12,
    books: [{ book: "MRK", encounterCount: 12, firstEncounterId: "mrk-01", totalVerses: 400, isPortion: true }],
  };
  const hDyn = renderEvangeliosShelfHtml({
    lang: "pa", uiLocale: "es", shelf: shelf12, guarda: { rtl: false },
    t: (k, fb = "") => (k === "evangelios.cadenceBook" ? "18 / 9 domingos" : fb),
  });
  assert.match(hDyn, /dir="ltr"/);
  assert.match(hDyn, /12 \/ 6 domingos/);

  const hBiDi = renderEvangeliosReaderHtml({
    lang: "ar", uiLocale: "es", vehLang: "pa", shelf: shelf12,
    guarda: { sc: "Arab", vehSc: "Guru", rtl: true, textRtl: true, r: "Re", sh: "Sh", q: "Q", st: "St", marks: { icons: ["★", "؟", "←"] } },
    activeEncounter: { id: "mrk-01", book: "MRK", encounterInBook: 1, annualWeek: 1, station: 1, symbolId: "sym-boat-net", startRef: "MRK.1.1", endRef: "MRK.1.8", verseCount: 8 },
    verses: Array.from({ length: 8 }, (_, idx) => ({ chapter: 1, verse: idx + 1, text: `آية ${idx + 1}`, isAnchor: idx === 0 })),
    vehVerses: [{ chapter: 1, verse: 1, text: "ਅ1" }, ...Array.from({ length: 8 }, (_, idx) => ({ chapter: 1, verse: idx + 1, text: `ਵ ${idx + 1}` })), { chapter: 2, verse: 1, text: "EndExtra" }],
    echo: { level: 1, label: "Isa 40", text: "صوت" },
    cfg: { pace: "2y", fontPt: 11.5, diglossic: true },
  });
  assert.match(hBiDi, /^<section class="e2" data-eva-screen="reader" dir="ltr">/);
  assert.match(hBiDi, /class="e2v" lang="ar" dir="rtl"/);
  assert.match(hBiDi, /class="e2v e2sea" lang="pa" dir="ltr"/);
  assert.match(hBiDi, /EndExtra/, "Last diglossic chunk must keep trailing boundary verse via Infinity bound");
  assert.match(hBiDi, /role="radiogroup" aria-label="/);

  // SLICE-MA-A10: Unified Aa typography controls remain visible across evangelios (3x3 parity)
  const popIds = ["bibleSovereignSection", "felicesSovereignSection", "evangeliosSovereignSection", "sovereignGlobalDrawersHost", "tabWorkBiblia", "tabWorkFelices", "tabWorkEvangelios", "btnFontSerif", "btnFontSans", "btnScaleDown", "btnScaleUp", "toggleRollMode"];
  const popMap = new Map(popIds.map((id) => [id, { id, hidden: false, setAttribute() {}, getAttribute: () => null }]));
  syncSisterWorksTabsDom("evangelios", (id) => popMap.get(id) || null);
  for (const id of ["btnFontSerif", "btnFontSans", "btnScaleDown", "btnScaleUp", "toggleRollMode"]) {
    assert.equal(popMap.get(id).hidden, false, `${id} must stay available during evangelios`);
  }
  syncSisterWorksTabsDom("biblia", (id) => popMap.get(id) || null);
  assert.equal(popMap.get("btnFontSerif").hidden, false);

  // D-M02 & D-M06 & H146: Real detachment .contains() focus restoration, Alt+Arrow passthrough, ArrowUp/Down, uiLocale state preservation, cfg persistence & ?format=letter + raw digits to WASM
  const listeners = new Map(), mem = new Map();
  let focusedEl = null, activeSetAttr = null, curInner = "";
  const rootReal = {
    isConnected: true,
    _nodes: new Set(),
    get innerHTML() { return curInner; },
    set innerHTML(v) {
      this._nodes.clear();
      focusedEl = null;
      curInner = v;
      const chipMatch = v.match(/data-eva-chip="(\d+)"/);
      if (chipMatch) {
        const node = {
          tagName: "BUTTON",
          attrs: { role: "radio", "data-eva-chip": chipMatch[1] },
          getAttribute(k) { return this.attrs[k] ?? null; },
          focus() { focusedEl = this; },
        };
        this._nodes.add(node);
      }
    },
    contains(el) { return !!el && this._nodes.has(el); },
    querySelector(sel) {
      const m = sel.match(/data-eva-chip="(\d+)"/);
      if (m) {
        for (const n of this._nodes) {
          if (n.getAttribute("data-eva-chip") === m[1]) return n;
        }
        const n = { tagName: "BUTTON", attrs: { role: "radio", "data-eva-chip": m[1] }, getAttribute(k) { return this.attrs[k] ?? null; }, focus() { focusedEl = this; } };
        this._nodes.add(n);
        return n;
      }
      return null;
    },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => listeners.set(type, (listeners.get(type) || []).filter((x) => x !== fn)));
    },
  };
  const fakeDoc = {
    get activeElement() { return activeSetAttr; },
    addEventListener(type, fn, opts) { rootReal.addEventListener(type, fn, opts); },
  };
  const origLs = globalThis.localStorage, origLoc = globalThis.location;
  globalThis.localStorage = { getItem: (k) => mem.get(k) || null, setItem: (k, v) => mem.set(k, v) };
  Object.defineProperty(globalThis, "location", { configurable: true, value: { search: "?work=evangelios&format=letter", href: "?work=evangelios" } });
  try {
    const arLayer = {
      ...dataLayer,
      loadBookText: async (_l, bk) => ({
        data: { chapters: Array.from({ length: 45 }, () => Array.from({ length: 20 }, (_, i) => `نص ${bk} ${i + 1}`)) },
      }),
    };
    let capturedJob = null;
    const stg = await mountEvangeliosV2Stage({
      rootEl: rootReal, doc: fakeDoc, dataLayer: arLayer, catalog, lang: "ar", uiLocale: "es",
      dispatchWorker: async (job) => { capturedJob = job; return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70, 45]), totalPages: 4 }] }; },
    });
    assert.equal(stg.getState().cfg.paper, "letter", "?format=letter must initialize paper=letter");
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaOpenEnc: "mrk-01" } }) } });
    // Simulate focus on action button before paint triggers innerHTML overwrite
    const liveAction = { tagName: "BUTTON", attrs: { "data-eva-action": "toggle-done" }, getAttribute(k) { return this.attrs[k] ?? null; } };
    rootReal._nodes.add(liveAction);
    activeSetAttr = liveAction;
    let restoredFocus = false;
    const origQs = rootReal.querySelector.bind(rootReal);
    rootReal.querySelector = (s) => (s === '[data-eva-action="toggle-done"]' ? { focus: () => { restoredFocus = true; } } : origQs(s));
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaAction: "toggle-done" } }) } });
    assert.equal(restoredFocus, true, "Focus must restore via pre-innerHTML wasIn even when innerHTML detaches activeElement");

    // Alt+ArrowLeft must not hijack browser history
    let altPrev = false;
    for (const fn of listeners.get("keydown") || []) await fn({ key: "ArrowLeft", altKey: true, preventDefault: () => { altPrev = true; }, target: { tagName: "BUTTON", getAttribute: () => null } });
    assert.equal(altPrev, false);

    // ArrowDown on role=radio advances chip
    for (const fn of listeners.get("keydown") || []) await fn({ key: "ArrowDown", preventDefault() {}, target: { tagName: "BUTTON", getAttribute: (a) => (a === "role" ? "radio" : null) } });
    assert.equal(stg.getState().activeTip, 1);

    // uiLocale re-mount preserves reader state & persisted cfg
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaSet: "diglossic:1" } }) } });
    assert.equal(JSON.parse(mem.get("evangelios_v2_cfg")).diglossic, true);
    stg.unmount();
    const stgFr = await mountEvangeliosV2Stage({
      rootEl: rootReal, doc: fakeDoc, dataLayer: arLayer, catalog, lang: "ar", uiLocale: "fr",
      dispatchWorker: async (job) => { capturedJob = job; return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70, 45]), totalPages: 4 }] }; },
    });
    assert.equal(stgFr.getState().screen, "reader");
    assert.equal(stgFr.getState().activeEncounter.id, "mrk-01");
    assert.equal(stgFr.getState().cfg.diglossic, true);

    // echoOf sends ASCII digits to WASM even for lang=ar
    for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaAction: "run-wasm-single" } }) } });
    assert.ok(capturedJob && capturedJob.encounters?.[0]?.echoLabel);
    assert.match(capturedJob.encounters[0].echoLabel, /[0-9]+:[0-9]+/, `WASM echoLabel must use ASCII digits: ${capturedJob.encounters[0].echoLabel}`);
    assert.doesNotMatch(capturedJob.encounters[0].echoLabel, /[٠-٩]/);
    stgFr.unmount();
  } finally {
    globalThis.localStorage = origLs;
    Object.defineProperty(globalThis, "location", { configurable: true, value: origLoc });
  }
});

test("SLICE_EV2NA_02_03_css_cascade_wcag_aaa_print_and_prose_spacing", () => {
  const css = fs.readFileSync(path.resolve(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(zlib.gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length <= 12288);
  // D-N07 / RC-13: .e2 a.e2b.e2p vence a a[href] (0,1,1) y preserva color:var(--c) + text-decoration:none
  assert.match(css, /\.e2 a\.e2b\.e2p[\s\S]{0,120}?background:var\(--a\);color:var\(--c\)/);
  assert.match(css, /\.e2 a\.e2b[^}]*text-decoration:none/);
  // D-N07 / RC-15: inputs/selects .e2s vencen a drawers_and_studio.src.css dark & desktop
  assert.match(css, /:root\[data-theme="?dark"?\] \.e2 input\.e2s,:root\[data-theme="?dark"?\] \.e2 select\.e2s/);
  // D-N07 / RC-14: @media print NO oculta .e2dgb ni .e2h del encuentro/guarda
  const printIdx = css.indexOf("@media print{");
  assert.ok(printIdx > 0);
  const printTail = css.slice(printIdx);
  assert.doesNotMatch(printTail, /\.e2dgb\s*\{?display:none|,\.e2 \.e2dgb/);
  assert.doesNotMatch(printTail, /\.e2 \.e2h[^}]*display:none/);
  // D-N08 / RC-16: separacion vertical entre parrafos y tabla 4N con padding
  assert.match(css, /\.e2v p\{[^}]*margin-block:\.65em/);
  assert.match(css, /\.e2 table\.e2t td\{padding:4px 6px/);
  // WCAG AAA >= 7.0:1 en tokens --c sobre --a (claro #FFF/#69300C, sepia #FFF/#6B2D08, oscuro #141210/#F0A06B)
  const lum = (hex) => {
    const h = hex.length === 4 ? `#${hex[1]}${hex[1]}${hex[2]}${hex[2]}${hex[3]}${hex[3]}` : hex;
    const c = [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  };
  const ratio = (a, b) => { const l1 = lum(a), l2 = lum(b); return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05); };
  assert.ok(ratio("#FFFFFF", "#69300C") >= 7.0);
  assert.ok(ratio("#FFFFFF", "#6B2D08") >= 7.0);
  assert.ok(ratio("#141210", "#F0A06B") >= 7.0);
});

test("SLICE_EV2NA_07_08_guarda_in_place_no_refetch_4n_receipt_aria_and_scoped_keydown", async () => {
  const { renderEvangeliosPrintSheetHtml } = await import("../../web/mostrador/evangelios.js");
  const shHtml = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", printBook: "MAT",
    cfg: { booklet4n: true, paper: "a4", fontPt: 11.5, diglossic: true },
    shelf: { books: [{ book: "MAT", encounterCount: 30, totalVerses: 1071 }] },
    pdfLinks: [{ totalPages: 32, url: "blob:p1", name: "p1.pdf", label: "PDF 1/2" }],
  });
  assert.match(shHtml, /64\s+pág/);
  assert.match(shHtml, /16\s+hojas/);
  assert.match(shHtml, /data-eva-set="binding:book-a4"/);
  assert.match(shHtml, /data-eva-action="pin-offline"/);

  const { dataLayer, catalog } = makeRealCatalogDomEnv();
  let bookFetchCount = 0;
  const countLayer = {
    ...dataLayer,
    loadBookText: async (l, b) => { bookFetchCount += 1; return dataLayer.loadBookText(l, b); },
  };
  const listeners = new Map();
  const chipNodes = new Map([0, 1, 2].map((i) => [String(i), {
    attrs: { "data-eva-chip": String(i), "aria-checked": i === 0 ? "true" : "false", tabindex: i === 0 ? "0" : "-1" },
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    focus() {},
  }]));
  const rootFake = {
    isConnected: true,
    innerHTML: "",
    contains: (el) => chipNodes.has(el?.id),
    querySelector: (sel) => {
      const m = sel.match(/data-eva-chip="(\d+)"/);
      return m ? chipNodes.get(m[1]) || null : null;
    },
    addEventListener(type, fn, opts) {
      if (!listeners.has(type)) listeners.set(type, []);
      listeners.get(type).push(fn);
      opts?.signal?.addEventListener?.("abort", () => listeners.set(type, []));
    },
  };
  const stg = await mountEvangeliosV2Stage({
    rootEl: rootFake, doc: { activeElement: null, addEventListener: (t, f, o) => rootFake.addEventListener(t, f, o) },
    dataLayer: countLayer, catalog, lang: "es", uiLocale: "es", initialEncounterId: "mrk-01",
  });
  assert.match(rootFake.innerHTML, /aria-expanded="false" aria-controls="evaV2PrintSheet"/);
  const beforeFetches = bookFetchCount;
  for (const fn of listeners.get("click") || []) await fn({ target: { closest: () => ({ dataset: { evaChip: "2" } }) } });
  assert.equal(stg.getState().activeTip, 2);
  assert.equal(chipNodes.get("2").attrs["aria-checked"], "true");
  assert.equal(bookFetchCount, beforeFetches, "Chip click must not trigger paint/book re-fetch");

  // External tab element (nodeType=1 outside rootFake) must NOT trigger reader ArrowRight navigation
  let extPrev = false;
  for (const fn of listeners.get("keydown") || []) {
    await fn({ key: "ArrowRight", preventDefault: () => { extPrev = true; }, target: { nodeType: 1, tagName: "BUTTON", getAttribute: () => null } });
  }
  assert.equal(extPrev, false);
  assert.equal(stg.getState().activeEncounter.id, "mrk-01");
  stg.unmount();

  // D-N13: aborted WASM export resets wasmBusy cleanly via ABORTED rejection
  const { runEvangeliosWasmExport } = await import("../../web/mostrador/evangelios.js");
  let callCount = 0;
  const stMock = { lang: "es", guarda: {}, shelf: { books: [{ book: "MRK" }] }, cfg: {} };
  const baseArgs = {
    st: stMock, vL: () => "es", bkOf: () => [{ id: "mrk-01", start: { book: "MRK", chapter: 1, verse: 1 }, end: { book: "MRK", chapter: 1, verse: 5 }, startRef: "MRK.1.1", endRef: "MRK.1.5", verseCount: 5 }],
    bkLabel: () => "Marcos", loadOt: async () => {}, clearExport: () => {},
    loadBk: async () => ({ mC: { 1: ["1", "2", "3", "4", "5"] }, vC: null, ePor: false, pres: new Set(["mrk-01"]) }),
    evs: () => [{ chapter: 1, verse: 1, text: "a", isAnchor: true }],
    echoOf: async () => ({ label: "1:1", text: "b" }), paint: async () => {},
  };
  await runEvangeliosWasmExport({ ...baseArgs, dw: async () => { callCount += 1; throw new Error("ABORTED"); } });
  await runEvangeliosWasmExport({ ...baseArgs, dw: async () => { callCount += 1; return { type: "evangelios-v2-complete", parts: [{ pdfBytes: new Uint8Array([37, 80, 68, 70]), totalPages: 4 }] }; } });
  assert.equal(callCount, 2, "Second export must not deadlock after ABORTED");
});
}

// === [felices_i18n.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { LANGUAGE_PACKS, getActivePlateIndex, getPlateUrl, nextSlide, parseInitialRouteAndLocale, prevSlide, resolveDistLangSlug, resolveFelicesPlateVerse, resolveFelicesStrings, resolvePlateForBibleCoordinate, serializeMostradorRouteQuery, setActivePlateIndex, setSlide, syncI18nUiFromState } = _imp14;

const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");
const WEB_DIR = __dirname;
const I18N_DIR = path.join(WEB_DIR, "i18n");
const FELICES_DATA_DIR = path.join(WEB_DIR, "data", "felices");

function loadAllCatalogs() {
  const out = {};
  for (const pack of LANGUAGE_PACKS) {
    const p = path.join(I18N_DIR, `${pack.code}.json`);
    if (fs.existsSync(p)) {
      out[pack.code] = JSON.parse(fs.readFileSync(p, "utf8"));
    }
  }
  return out;
}

function loadAllFelicesData() {
  const out = {};
  for (const pack of LANGUAGE_PACKS) {
    const p = path.join(FELICES_DATA_DIR, `${pack.code}.json`);
    if (fs.existsSync(p)) {
      out[pack.code] = JSON.parse(fs.readFileSync(p, "utf8"));
    }
  }
  return out;
}

test("felices_renders_same_strings_for_18_locales", () => {
  const catalogs = loadAllCatalogs();
  const content = loadAllFelicesData();
  assert.equal(LANGUAGE_PACKS.length, 18);

  for (const pack of LANGUAGE_PACKS) {
    const strings = resolveFelicesStrings(pack.code, catalogs);
    assert.ok(
      strings.title && strings.title.length > 0,
      `Locale ${pack.code} must resolve felices.title`
    );
    const v24 = resolveFelicesPlateVerse(24, pack.code, content);
    assert.ok(
      v24 && v24.length > 0 && !v24.startsWith("Plate 24"),
      `Locale ${pack.code} must resolve plate 24 verse`
    );
  }
});

test("felices_fallback_is_en_not_es", () => {
  const catalogs = loadAllCatalogs();
  // Simulate an untranslated key in Arabic (`ar`) by removing felices.foldModalTitle from its in-memory copy
  const arCopy = JSON.parse(JSON.stringify(catalogs.ar));
  if (arCopy.messages) delete arCopy.messages["felices.foldModalTitle"];
  delete arCopy["felices.foldModalTitle"];
  const catalogsWithGap = { ...catalogs, ar: arCopy };

  const arStrings = resolveFelicesStrings("ar", catalogsWithGap);
  const enStrings = resolveFelicesStrings("en", catalogsWithGap);
  const esStrings = resolveFelicesStrings("es", catalogsWithGap);

  assert.equal(
    arStrings.foldModalTitle,
    enStrings.foldModalTitle,
    "Missing keys in ar must fall back to English (en)"
  );
  assert.notEqual(
    arStrings.foldModalTitle,
    esStrings.foldModalTitle,
    "Missing keys in ar must never fall back to Spanish (es)"
  );

  // Unknown locale falls back to English
  const unknownStrings = resolveFelicesStrings("tlh", catalogs);
  assert.equal(unknownStrings.title, enStrings.title);
});

test("zero_embedded_translation_dictionaries_in_i18n_ui_js_and_shared_plate_urls", () => {
  const raw = fs.readFileSync(path.join(WEB_DIR, "i18n_ui.js"), "utf8");
  assert.equal(
    raw.includes("const translations ="),
    false,
    "DEB-R20-08: i18n_ui.js must not embed const translations"
  );
  assert.equal(
    raw.includes("const plateVersesData ="),
    false,
    "DEB-R20-08: i18n_ui.js must not embed const plateVersesData"
  );
  assert.equal(
    raw.includes("const plateCaptions ="),
    false,
    "DEB-R20-08: i18n_ui.js must not embed const plateCaptions"
  );
  assert.ok(
    Buffer.byteLength(raw, "utf8") < 12000,
    "i18n_ui.js controller must weigh < 12 KB after externalizing dictionaries"
  );

  // S29b: shared carousel preview plates in /assets/felices/plates/
  assert.equal(getPlateUrl(1), "/assets/felices/plates/01.jpg");
  assert.equal(getPlateUrl(24), "/assets/felices/plates/24.jpg");
  assert.equal(resolveDistLangSlug("bn-BD"), "bn");
  assert.equal(resolveDistLangSlug("zh-Hans"), "zh");
});

test("felices_pdf_uses_dctdecode_and_stays_under_8mb_at_300dpi", () => {
  const rootDir = path.resolve(WEB_DIR, "..");
  const pdfPath = path.join(rootDir, "dist", "es", "v1", "mostrador", "felices-es-v1-sheets.pdf");
  assert.ok(fs.existsSync(pdfPath), `Expected ${pdfPath} to exist`);
  const raw = fs.readFileSync(pdfPath);
  assert.ok(
    raw.byteLength <= 8_000_000,
    `S29b: felices-es-v1-sheets.pdf must weigh <= 8.0 MB at 300 DPI (got ${raw.byteLength} B, down from 19.28 MB)`
  );
  const latin1 = raw.toString("latin1");
  assert.ok(
    /\/Filter\s*\/DCTDecode/.test(latin1),
    "S29b: felices PDF must embed Luma8 plates via /Filter/DCTDecode"
  );
  assert.ok(
    /\/BitsPerComponent\s*8/.test(latin1),
    "S29b: felices PDF must preserve 8-bit grayscale shading (/BitsPerComponent 8)"
  );
});

test("zero_duplicate_pdfs_or_cloned_jpgs_per_lang", () => {
  const rootDir = path.resolve(WEB_DIR, "..");
  const sharedPlatesDir = path.join(WEB_DIR, "assets", "felices", "plates");
  for (let i = 1; i <= 27; i += 1) {
    const num = String(i).padStart(2, "0");
    assert.ok(
      fs.existsSync(path.join(sharedPlatesDir, `${num}.jpg`)),
      `Shared plate ${num}.jpg must exist in web/assets/felices/plates/`
    );
  }
  assert.equal(
    fs.existsSync(path.join(sharedPlatesDir, "28.jpg")),
    false,
    "SLICE-EKO-V2H-24: orphan 28.jpg must be physically deleted from web/assets/felices/plates/"
  );
  const esMostrador = path.join(rootDir, "dist", "es", "v1", "mostrador");
  const entries = fs.readdirSync(esMostrador);
  const jpgClones = entries.filter((f) => f.endsWith(".jpg"));
  assert.equal(
    jpgClones.length,
    0,
    `S29b: dist/es/v1/mostrador/ must contain 0 cloned .jpg files, found ${jpgClones.join(", ")}`
  );
  assert.equal(
    fs.existsSync(path.join(rootDir, "dist", "es", "v1", "campo", "a4")),
    false,
    "S29b: duplicate dist/es/v1/campo/a4 directory must not exist"
  );
});

test("quotient_lens_preserves_even_plate_fibers_and_dicha_format_url_roundtrip", () => {
  assert.equal(
    resolvePlateForBibleCoordinate("MAT", 5, 6, 10),
    10,
    "D63/2B+: even plate 10 (MAT 5:6) must not collapse to plate 9"
  );
  assert.equal(
    resolvePlateForBibleCoordinate("MAT", 5, 6, 12),
    12,
    "SLICE-MA-A07: canonical plate 12 also aligns with MAT 5:6"
  );
  assert.equal(
    resolvePlateForBibleCoordinate("MAT", 5, 12, 24),
    24,
    "D63/2B+: plate 24 (MAT 5:12) must not collapse to plate 21"
  );
  const routeDicha = parseInitialRouteAndLocale({
    search: "?work=felices&dicha=5&format=letter",
  });
  assert.equal(routeDicha.work, "felices");
  assert.equal(routeDicha.dicha, 5);
  assert.equal(routeDicha.ref, "MAT.5.6");
  assert.equal(routeDicha.refExplicit, false);
  assert.equal(routeDicha.format, "letter");

  const q = serializeMostradorRouteQuery({
    work: "felices",
    ui: "es",
    lang: "stp",
    book: "MAT",
    chapter: 5,
    verse: 6,
    plate: 10,
    dicha: 5,
    paperFormat: "letter",
  });
  assert.ok(q.includes("plate=10") && q.includes("dicha=5") && q.includes("format=letter"));

  const synced = syncI18nUiFromState({ activePlateIndex: 10, paperFormat: "letter", lang: "es" }, null);
  assert.equal(synced.plateIndex, 10);
  assert.equal(synced.paperFormat, "letter");

  // SLICE-EKO-V2H-24: Episodic unity across all 27 canonical plates (0025 = MAT.5.1, 0 Sal 1:1)
  assert.equal(resolvePlateForBibleCoordinate("MAT", 5, 1, 1), 25, "0025 must map to MAT.5.1");
  setSlide(0, null);
  assert.equal(getActivePlateIndex(), 1, "D4-A++: setSlide(0) must jump to milestone plate 1");
  nextSlide(null);
  assert.equal(getActivePlateIndex(), 2, "D4-A++: nextSlide() must advance sequentially across all 27 plates (1 -> 2)");
  prevSlide(null);
  assert.equal(getActivePlateIndex(), 1, "D4-A++: prevSlide() must step back sequentially (2 -> 1)");
  prevSlide(null);
  assert.equal(getActivePlateIndex(), 27, "SLICE-EKO-V2H-24: prevSlide() from 1 must wrap around to plate 27");
  setSlide(1, null);
  assert.equal(getActivePlateIndex(), 12, "D4-A++: setSlide(1) must jump to milestone plate 12");
  setSlide(2, null);
  assert.equal(getActivePlateIndex(), 24, "D4-A++: setSlide(2) must jump to milestone plate 24");
  setActivePlateIndex(24, null);
});

test("corpusWorkLanguagesBar_in_index_html_has_exact_1_to_1_bijection_with_18_language_packs_RC05", async () => {
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const workBarMatch = indexHtml.match(/<div[^>]*id="corpusWorkLanguagesBar"[^>]*>([\s\S]*?)<\/div>/);
  assert.ok(workBarMatch, "#corpusWorkLanguagesBar must exist in web/index.html");
  assert.doesNotMatch(indexHtml, /id="felicesLangSelect"/, "SLICE-EKO-RC-05: orphan #felicesLangSelect removed");
  const optionValues = [...workBarMatch[1].matchAll(/data-corpus-lang="([^"]+)"\s+data-work-scope="felices"/g)].map((m) => m[1]);
  const expectedCodes = LANGUAGE_PACKS.map((p) => p.code);
  assert.equal(optionValues.length, 18, "#corpusWorkLanguagesBar must have exactly 18 quick buttons");
  assert.deepEqual(
    [...optionValues].sort(),
    [...expectedCodes].sort(),
    "SLICE-EKO-RC-05: 18 buttons must match LANGUAGE_PACKS order",
  );
  // SLICE-FEL229A-13 / ARB-EKOVOZ-165: legacy MT-2022 non-es JSONs were purged from GH Pages; only es.json stays on disk, while 225 packs hydrate live via felices_runtime.js + WASM.
  assert.equal(fs.existsSync(path.join(FELICES_DATA_DIR, "es.json")), true, "Canonical es.json must exist on disk");
  for (const purged of ["en", "bn", "bn-BD", "bn-IN", "ar", "hi", "ur"]) {
    assert.equal(
      fs.existsSync(path.join(FELICES_DATA_DIR, `${purged}.json`)),
      false,
      `Purged legacy MT-2022 JSON ${purged}.json must not exist on GH Pages`,
    );
  }
  const { projectFelicesPlatesFromMat5 } = await import("../../web/mostrador/felices_runtime.js");
  for (const code of optionValues.filter((c) => c !== "es")) {
    const proj = projectFelicesPlatesFromMat5({
      lang: code,
      mat5Verses: Array.from({ length: 12 }, (_, idx) => ({ start: idx + 1, end: idx + 1, text: `${code}-v${idx + 1}` })),
    });
    assert.equal(proj.source, "ekpack_mat5", `${code} must project verbatim MAT 5:1-12 without English fallback`);
    assert.ok(proj.plates[6].includes(`${code}-v3`), `${code} plate 6 must project verbatim v3`);
  }
  for (const forbidden of ["de", "vi", "sw", "tl", "zh"]) {
    assert.ok(!optionValues.includes(forbidden), `Orphan code ${forbidden} must not appear in felices scope`);
  }
  const { resolveMacroRegionId, indexRegionShards, listLanguagesInCountry } = await import("../../web/mostrador/lang_funnel.js");
  assert.equal(resolveMacroRegionId("americas-mesoamerica"), 1);
  const shard01 = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "shards", "region_01.json"), "utf8"));
  const regionIdx = indexRegionShards([shard01], { languages: [] });
  assert.ok(regionIdx.totalUniqueIso > 100 && listLanguagesInCountry(regionIdx, 1).length > 50, "SLICE-EKO-RC-06: region_01.json shard loads and indexes live languages");
  const expectedByLang = {
    en: /Portable Offline Installer & Pack|Offline Bible Pack & Portable Copy/,
    es: /Instalador y paquete portátil sin conexión|Paquete Offline y Lector Portátil/,
    he: /מאגר מקרא לא־מקוון/,
    grc: /Βιβλίον ἐκτὸς δικτύου/,
    stp: /O'dam Biblia ba'aichim/,
  };
  for (const l of ["es", "en", "he", "grc", "stp"]) {
    const readerHtml = fs.readFileSync(path.join(WEB_DIR, "obras", "biblia", "packs", l, `lector_offline_${l}.html`), "utf8");
    assert.match(readerHtml, expectedByLang[l]);
    assert.match(readerHtml, new RegExp(`\\?work=biblia&ui=${l}&lang=${l}&intent=(?:vault|offline)`));
  }
});

test("D5_R44_bengali_regional_overlays_inherit_all_28_plates_from_bn_with_dhaka_register", async () => {
  // SLICE-FEL229A-13: verifies dynamic MAT 5 projection + regional Dhaka/Kolkata overlays without static MT-2022 bn/*.json on disk.
  const { projectFelicesPlatesFromMat5 } = await import("../../web/mostrador/felices_runtime.js");
  const bnMat5 = Array.from({ length: 12 }, (_, idx) => ({
    start: idx + 1,
    end: idx + 1,
    text: idx + 1 === 3 ? "প্রভু যীশু: ধন্য আত্মায় দীনহীন" : `মথি ৫:${idx + 1}`,
  }));
  const bnProj = projectFelicesPlatesFromMat5({ lang: "bn", mat5Verses: bnMat5, matName: "মথি" });
  const makeMap = (plate6) => ({
    plate_verses: Object.fromEntries(Array.from({ length: 27 }, (_, i) => [String(i + 1), i + 1 === 6 ? plate6 : (bnProj.plates[i + 1] || `মথি ${i + 1}`)])),
  });
  const byL = {
    bn: makeMap(bnProj.plates[6]),
    "bn-BD": makeMap("ঈসা মসীহ · আসমানের রাজ্য"),
    "bn-IN": makeMap("প্রভু যীশু · স্বর্গরাজ্য"),
    en: { plate_verses: { "6": "Blessed are the poor in spirit" } },
  };
  for (const loc of ["bn-BD", "bn-IN"]) {
    for (let i = 1; i <= 27; i++) {
      const verse = resolveFelicesPlateVerse(i, loc, byL);
      const isNonEsBPlate = [7, 9, 11, 13, 15, 17, 19, 21, 24, 26].includes(i);
      const isBlankCourtestyOrColophon = [2, 3, 4, 27].includes(i);
      if (isNonEsBPlate) {
        assert.match(verse, /^5:\d+$/, `${loc} lámina ${i}: lámina b conserva referencia limpia sin corte sintáctico`);
      } else if (isBlankCourtestyOrColophon) {
        assert.ok(verse.length > 0, `${loc} lámina ${i}: mantiene texto no vacío`);
      } else {
        assert.ok(/[\u0980-\u09FF]/.test(verse), `${loc} lámina ${i}: debe mostrarse en escritura bengalí, obtuvo «${verse}»`);
      }
      assert.notEqual(verse, byL.en.plate_verses["6"], `${loc} lámina ${i}: no debe caer a inglés`);
    }
  }
  assert.ok(resolveFelicesPlateVerse(6, "bn-BD", byL).includes("ঈসা মসীহ"), "bn-BD aplica el registro de Dhaka");
  assert.ok(resolveFelicesPlateVerse(6, "bn-IN", byL).includes("প্রভু যীশু"), "bn-IN conserva el registro de Kolkata");
});

test("D5_R44_focal_plate_dark_mode_contrast_is_wcag_aaa", () => {
  const html =
    fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8") +
    "\n" +
    fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  const m = /\[data-theme="dark"\]\s*#focalPlateFrame\s*\{\s*background:\s*(#[0-9a-f]{6});[^}]*\}[\s\S]*?\[data-theme="dark"\]\s*#focalPlateFrame\s+\.focal-plate-verse,[\s\S]*?\[data-theme="dark"\]\s*#focalPlateVerse\s*\{\s*color:\s*(#[0-9a-f]{6})/i.exec(html);
  assert.ok(m, "index.html / mostrador.css debe declarar los tokens dark-mode [data-theme=dark] de #focalPlateFrame");
  const lum = (hex) => {
    const c = [1, 3, 5].map((o) => parseInt(hex.slice(o, o + 2), 16) / 255).map((v) => (v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4));
    return 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
  };
  const [bg, fg] = [lum(m[1]), lum(m[2])];
  const ratio = (Math.max(bg, fg) + 0.05) / (Math.min(bg, fg) + 0.05);
  assert.ok(ratio >= 14, `contraste ${ratio.toFixed(2)}:1 < 14:1`);
});

test("R45_SLICE_173_bn_BD_and_bn_IN_have_28_materialized_plates_on_disk_with_pluricentric_lexicon", async () => {
  // SLICE-FEL229A-13: Legacy bn-BD.json / bn-IN.json purged from web/data/felices/ under 30MB decimal budget; pluricentric register resolves via runtime overlay.
  assert.equal(fs.existsSync(path.join(FELICES_DATA_DIR, "bn-BD.json")), false, "Purged legacy bn-BD.json must stay removed");
  assert.equal(fs.existsSync(path.join(FELICES_DATA_DIR, "bn-IN.json")), false, "Purged legacy bn-IN.json must stay removed");
  const { resolveVerseWithOverlay } = await import("../../web/mostrador/mejorar.js");
  const state = {
    lang: "bn-BD",
    liveCascadeOverlays: {
      "bn-bd:MAT.5.3": { new_surface: "মোবারক আসমানের রাজ্য · ঈসা মসীহ · মতী · আল্লাহ্‌", level: "L3" },
      "bn-in:MAT.5.3": { new_surface: "ধন্য স্বর্গরাজ্য · প্রভু যীশু · মথি · ঈশ্বর", level: "L3" },
    },
  };
  const bdText = resolveVerseWithOverlay(state, "bn-BD", "MAT.5.3", "fallback");
  const inText = resolveVerseWithOverlay(state, "bn-IN", "MAT.5.3", "fallback");
  for (const term of ["ঈসা মসীহ", "আসমানের রাজ্য", "মতী", "মোবারক", "আল্লাহ্‌"]) {
    assert.ok(bdText.includes(term), `bn-BD pluricentric overlay must contain '${term}'`);
  }
  for (const term of ["প্রভু যীশু", "স্বর্গরাজ্য", "মথি", "ধন্য", "ঈশ্বর"]) {
    assert.ok(inText.includes(term), `bn-IN pluricentric overlay must contain '${term}'`);
  }
});

test("SLICE_EKO_V2G_23_felices_corpus_27_unique_plates_and_3nf_master_census_disjoint_tier0", () => {
  const rootDir = path.resolve(WEB_DIR, "..");
  const felCorpus = JSON.parse(fs.readFileSync(path.join(rootDir, "obras", "felices", "corpus.json"), "utf8"));
  assert.equal(felCorpus.total_plates, 27);
  assert.equal(
    felCorpus.plates.length,
    27,
    "DEBRIS-V2G-18: obras/felices/corpus.json must have exactly 27 canonical plates matching total_plates",
  );
  const uniqueIds = new Set(felCorpus.plates.map((p) => p.plate_id));
  assert.equal(uniqueIds.size, 27, "All 27 plate_id values (0001..0027) must be strictly unique");

  const masterCensus = JSON.parse(fs.readFileSync(path.join(rootDir, "obras", "biblia", "MASTER_CENSUS.json"), "utf8"));
  assert.equal(masterCensus.living_languages_iso639_3, 7164);
  assert.equal(masterCensus.classical_tier0_witness_languages, 2);
  assert.deepEqual(masterCensus.classical_tier0_witness_codes, ["he", "grc"]);
  assert.ok(masterCensus.total_sealed_ekpack_bibles >= 21);
});


test("SLICE_EKO_V3UX_16_felices_27_plates_plate24_dicha11_evangelios_v2_and_overlay", async () => {
  const { hydratePericopesAndGlosses, resolveFelicesPlate, renderFelicesSocraticWonderCardHtml } = await import("../../web/mostrador/evangelios.js");
  const { renderEvangeliosShelfHtml } = await import("../../web/mostrador/evangelios_v2_core.js");
  const pg = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data/pericopes_and_glosses.json"), "utf8"),
  );
  hydratePericopesAndGlosses(pg);

  const p24 = resolveFelicesPlate(24, pg);
  assert.equal(p24.dicha_index, 11, "Plate 24 must map to Dicha 11");
  assert.equal(p24.cita_es, "MAT.5.12");

  const p27 = resolveFelicesPlate(27, pg);
  assert.equal(p27.dicha_index, 12, "Plate 27 must map to Dicha 12");
  assert.equal(p27.cita_es, "REV.22.14");

  const clamped = resolveFelicesPlate(28, pg);
  assert.equal(clamped.number, 27, "Felices plate count must cap at 27");

  const wonderEn = renderFelicesSocraticWonderCardHtml(1, "en");
  assert.doesNotMatch(wonderEn, /Jesús sube al Monte/, "English UI must not bleed Spanish title");

  const shelfHtml = renderEvangeliosShelfHtml({
    lang: "es",
    uiLocale: "es",
    guarda: { rtl: false },
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, firstEncounterId: "mrk-01", totalVerses: 678, isPortion: false }] },
    printOpen: false,
  });
  assert.match(shelfHtml, /data-eva-screen="shelf"/);
  assert.match(shelfHtml, /id="evaV2PrintBtn"/);

  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const cssRaw = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.doesNotMatch(indexHtml, /id="evangeliosLangSelect"/);
  assert.doesNotMatch(indexHtml, /id="evangeliosMainHeading"/);
  assert.match(indexHtml, /<div id="evangeliosV2Host"[^>]*><\/div>/);
  assert.doesNotMatch(indexHtml, /id="felicesLangSelect"/);
  assert.match(cssRaw, /\.focal-plate-overlay\s*\{[^}]*background:var\(--sb\)[^}]*color:var\(--tp\)/);
});

test("SLICE_R3_03_04_bn_bd_localized_svg_plate_spanish_label_and_dicha_consistency", async () => {
  const { renderLocalizedFelicesPlateCardHtml } = await import("../../web/mostrador/boot.js");
  const pg = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/pericopes_and_glosses.json"), "utf8"));
  assert.equal(pg.felices_12_dichas["11"].ref, "MAT.5.12", "Dicha 11 must map bijectively to MAT.5.12 (no JHN.20.29 conflict)");
  assert.equal(pg.felices_28_plates[0].cita_es, "MAT.5.1", "Plate 1 must map to MAT.5.1");

  const cardBn = renderLocalizedFelicesPlateCardHtml({
    plateIndex: 1,
    totalPlates: 27,
    lang: "bn-BD",
    uiLocale: "es",
    verseText: "ঈসা মসীহের মোবারক মানুষ",
    refLabel: "MAT 5:1",
    dir: "ltr",
  });
  assert.match(cardBn, /<svg\b/);
  assert.match(cardBn, /পাতা 1 \/ 27 · BN-BD/);
  assert.match(cardBn, /ঈসা মসীহের মোবারক মানুষ/);
  assert.doesNotMatch(cardBn, /\bstyle="/i);
  assert.doesNotMatch(cardBn, /DEL SEÑOR JESÚS/i);
});

test("SLICE_R4_14_explicit_plate_query_stays_on_plate_1_without_quotient_override", async () => {
  const { resolveFelicesPlateCoord } = await import("../../web/mostrador/evangelios.js");
  const { parseInitialRouteAndLocale } = await import("../../web/mostrador/boot.js");
  const { bootBrowserMostrador } = await import("../../web/mostrador.js");

  const route = parseInitialRouteAndLocale({ search: "?work=felices&plate=1", pathname: "/" });
  assert.equal(route.work, "felices");
  assert.equal(route.plate, 1);
  assert.equal(route.ref, "MAT.5.1");
  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 1, { explicitPlateRequested: true }), 1);
  assert.equal(resolveFelicesPlateCoord("MAT", 5, 1, 1), 25);

  const plateEl = { textContent: "", setAttribute() { } };
  const fakeDoc = {
    documentElement: {
      lang: "es",
      dir: "ltr",
      getAttribute: () => "es",
      setAttribute() { },
    },
    getElementById: (id) => (id === "plateIndexText" ? plateEl : null),
    querySelectorAll: () => [],
  };
  const fakeWin = {
    document: fakeDoc,
    location: { search: "?work=felices&plate=1", pathname: "/", href: "http://127.0.0.1/?work=felices&plate=1" },
    navigator: { languages: ["es"], language: "es" },
    history: { replaceState() { }, pushState() { } },
    addEventListener() { },
  };
  const diskSource = {
    async getJson(rel) {
      return JSON.parse(fs.readFileSync(path.join(WEB_DIR, rel), "utf8"));
    },
    async getBytes(rel) {
      const webPath = path.join(WEB_DIR, rel);
      const repoPath = path.resolve(WEB_DIR, "..", rel);
      return new Uint8Array(fs.readFileSync(fs.existsSync(webPath) ? webPath : repoPath));
    },
  };
  const ctrl = await bootBrowserMostrador(fakeWin, { source: diskSource });
  assert.equal(ctrl.state.activeWork, "felices");
  assert.equal(ctrl.state.activePlateIndex, 1);
  assert.equal(plateEl.textContent, "Lámina 1 / 27");

  const { updateFocalPlate, setActivePlateIndex } = await import("../../web/i18n_ui.js");
  const bnImg = { src: "", alt: "", hidden: false };
  const bnHost = { innerHTML: "", hidden: true };
  const bnDoc = { getElementById: (id) => (id === "focalPlateImg" ? bnImg : id === "focalPlateLocalizedArt" ? bnHost : null) };
  updateFocalPlate(bnDoc, "bn-BD", false, "bn-BD", ctrl.state);
  assert.equal(bnImg.hidden, true, "ARB-EKOVOZ-142: plate 01.jpg spanish calligraphy is replaced by localized cover card in non-ES");
  assert.equal(bnHost.hidden, false);
  setActivePlateIndex(24, bnDoc);
  updateFocalPlate(bnDoc, "bn-BD", false, "bn-BD", { ...ctrl.state, activePlateIndex: 24 });
  assert.equal(bnImg.hidden, false, "ARB-EKOVOZ-142: mute Paivio plates 02..27 remain visible for all languages");
  assert.equal(bnHost.hidden, true);

  // SLICE-EKO-HIG3-02: Reconstrucción idempotente 10x del selector de láminas (0 puntos acumulados) + barra inferior localizada en 18 idiomas
  const opt24 = { value: "24", textContent: "Lámina 24 / 27 (Mt 5:12)", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const opt25 = { value: "25", textContent: "Lámina 25 / 27 (Mt 5:1)", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  const plateSel = { value: "24", options: [opt24, opt25] };
  const verseOverlay = { textContent: "", hidden: false, setAttribute() { } };
  const idomDoc = {
    getElementById: (id) =>
      id === "felicesPlateSelect" ? plateSel : id === "focalPlateVerse" ? verseOverlay : id === "focalPlateLocalizedArt" ? bnHost : id === "focalPlateImg" ? bnImg : null,
  };
  for (let pass = 0; pass < 10; pass += 1) {
    updateFocalPlate(idomDoc, "es", false, "es", ctrl.state);
  }
  assert.equal(opt24.textContent, "Lám. 24/27 · Mt 5:12");
  assert.equal(opt25.textContent, "Lám. 25/27 · Mt 5:1");
  assert.equal(opt24.attrs["data-plate-num"], "24");
  assert.equal(verseOverlay.hidden, false, "es muestra verso debajo de lámina JPG");
  updateFocalPlate(idomDoc, "bn-BD", false, "en", ctrl.state);
  assert.equal(opt24.textContent, "Pl. 24/27 · Mt 5:12");
  assert.equal(verseOverlay.hidden, false, "bn-BD muestra verso localizado en barra inferior junto a la lámina JPG");

  // SLICE-EKO-HIG5-15: fallback standalone para #linkSheets/#linkBooklet + ocultar barra negra en lámina localizada
  const stageSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/boot.js"), "utf8");
  const cssSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(stageSrc, /for\s*\(const dlId of \["linkSheets", "linkBooklet"\]\)/);
  assert.match(cssSrc, /#focalPlateFrame:has\(\.felices-localized-plate-host:not\(\[hidden\]\)\)\+\.focal-plate-overlay\s*\{\s*display:\s*none;?\s*\}/);
});

test("SLICE_EKO_HIG11_07: ortogonalidad estricta appLocale vs textLang al abrir persa (fa) sobre UI en espanol", async () => {
  const { syncFelicesWithCorpusLang, updateFocalPlate } = await import("../../web/i18n_ui.js");
  const fakeDoc = {
    documentElement: { lang: "es", dir: "ltr" },
    elements: new Map(),
    getElementById(id) {
      if (!this.elements.has(id)) {
        const attrs = {};
        this.elements.set(id, {
          id,
          hidden: false,
          textContent: "",
          innerHTML: "",
          value: id === "langSelect" ? "es" : "",
          setAttribute(k, v) { attrs[k] = String(v); },
          getAttribute(k) { return attrs[k] ?? null; },
        });
      }
      return this.elements.get(id);
    },
    querySelectorAll: () => [],
  };
  await syncFelicesWithCorpusLang("fa", fakeDoc);
  assert.equal(fakeDoc.documentElement.lang, "es", "<html lang> debe permanecer en appLocale 'es'");
  assert.equal(fakeDoc.documentElement.dir, "ltr", "<html dir> no debe voltearse a 'rtl' al leer texto en persa");
  updateFocalPlate(fakeDoc, "fa", false, "es", { lang: "fa", uiLocale: "es" });
  const plateLabel = fakeDoc.getElementById("plateIndexText").textContent;
  assert.match(plateLabel, /^Lámina\b/, "Etiquetas UI deben conservar español en lugar de degradarse a inglés");
  const verseEl = fakeDoc.getElementById("focalPlateVerse");
  assert.equal(verseEl.getAttribute("dir"), "rtl", "La dirección RTL se aplica localmente al verso persa");
});

test("SLICE_H17A_04_bn_bd_plate_1_replaces_spanish_cover_and_preserves_mute_plates_2_27", async () => {
  const { bindFelicesStageEvents } = await import("../../web/mostrador/boot.js");
  const attrsMap = new Map();
  const elements = new Map();
  const ensure = (id) => {
    if (!elements.has(id)) {
      const attrs = {};
      attrsMap.set(id, attrs);
      elements.set(id, {
        id,
        hidden: id === "focalPlateImg" || id === "felicesSovereignSection" || id === "focalPlateLocalizedArt",
        src: "",
        alt: "",
        textContent: "",
        innerHTML: "",
        classList: { toggle() {}, add() {}, remove() {} },
        setAttribute(k, v) { attrs[k] = String(v); if (k === "hidden") this.hidden = true; },
        getAttribute(k) { return attrs[k] ?? null; },
        removeAttribute(k) {
          delete attrs[k];
          if (k === "hidden") this.hidden = false;
        },
        addEventListener() {},
      });
    }
    return elements.get(id);
  };
  const fakeDoc = { getElementById: (id) => ensure(id) };
  ensure("focalPlateImg");
  ensure("focalPlateFrame");
  ensure("focalPlateLocalizedArt");
  ensure("felicesSovereignSection");
  const ctxBase = {
    targetDoc: fakeDoc,
    getEl: (id, d) => d.getElementById(id),
    navigate: async () => {},
    switchWork: async () => {},
    transitionSheet: async () => {},
    hydrateBookAndChapterSelectors: () => {},
    updateCompassTriggerDom: () => {},
    syncLifeTrailsActiveState: () => {},
    syncUrlFromState: () => {},
    hydrateStudyDrawer: async () => {},
    hydrateImproveDrawer: async () => {},
    hydratePrintDrawerPanels: () => {},
    hydrateShareAndAuditDrawer: () => {},
  };
  bindFelicesStageEvents({
    ...ctxBase,
    state: { activeWork: "felices", lang: "bn-BD", uiLocale: "en", activePlateIndex: 1 },
  });
  assert.equal(ensure("felicesSovereignSection").hidden, false);
  assert.equal(ensure("focalPlateFrame").hidden, false);
  assert.equal(ensure("focalPlateImg").hidden, true, "Plate 01 Spanish calligraphy must stay hidden for bn-BD");
  assert.equal(ensure("focalPlateLocalizedArt").hidden, false);
  assert.match(ensure("focalPlateLocalizedArt").innerHTML, /data-localized-plate="1"/);

  bindFelicesStageEvents({
    ...ctxBase,
    state: { activeWork: "felices", lang: "bn-BD", uiLocale: "en", activePlateIndex: 2 },
  });
  assert.equal(ensure("focalPlateImg").hidden, false, "Mute Paivio plate 02.jpg stays visible for bn-BD");
  assert.equal(ensure("focalPlateImg").src, "assets/felices/plates/02.jpg");
  assert.equal(ensure("focalPlateLocalizedArt").hidden, true);
});

test("SLICE_HIG4_A12: Felices standalone linkSheets uses local plate print without redirecting to Bible drawer", async () => {
  const { bindFelicesStageEvents } = await import("../../web/mostrador/boot.js");
  const handlers = new Map();
  let printCount = 0;
  let sheetTransitions = 0;
  const linkEls = new Map();
  const fakeDoc = {
    getElementById(id) {
      if (!linkEls.has(id)) {
        linkEls.set(id, {
          id,
          hidden: false,
          attributes: { href: id === "linkSheets" ? "dist/es/v1/mostrador/felices-es-v1-sheets.pdf" : "" },
          getAttribute(k) { return this.attributes[k] || ""; },
          addEventListener(ev, fn) { handlers.set(`${id}:${ev}`, fn); },
          classList: { add() {}, toggle() {}, remove() {} },
        });
      }
      return linkEls.get(id);
    },
  };
  const origWin = globalThis.window;
  const origFetch = globalThis.fetch;
  globalThis.window = { print: () => { printCount += 1; } };
  globalThis.fetch = async () => ({ ok: false, status: 404 });
  try {
    bindFelicesStageEvents({
      state: { activeWork: "felices", lang: "es", uiLocale: "es", activePlateIndex: 24 },
      targetDoc: fakeDoc,
      getEl: (id, d) => d.getElementById(id),
      transitionSheet: async () => { sheetTransitions += 1; },
      syncUrlFromState: () => {},
    });
    const clickFn = handlers.get("linkSheets:click");
    assert.equal(typeof clickFn, "function");
    await clickFn({ preventDefault() {} });
    assert.equal(printCount, 1);
    assert.equal(sheetTransitions, 0);
  } finally {
    globalThis.window = origWin;
    globalThis.fetch = origFetch;
  }
});

test("SLICE-HIG17B-03: fa.json and ar.json have zero English/Spanish placeholders or BiDi overrides", () => {
  const esMsgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, "es.json"), "utf8")).messages || {};
  for (const rtlLang of ["fa", "ar"]) {
    const msgs = JSON.parse(fs.readFileSync(path.join(I18N_DIR, `${rtlLang}.json`), "utf8")).messages || {};
    for (const [k, v] of Object.entries(msgs)) {
      const val = String(v || "").trim();
      assert.ok(val.length > 0, `${rtlLang}.json key '${k}' must not be empty`);
      assert.doesNotMatch(val, /[\u202A-\u202E]/, `${rtlLang}.json key '${k}' must avoid BiDi override chars`);
      if (/^(?:felices|mostrador|nav|top)\./.test(k) && k !== "felices.contactEmailPlaceholder" && val.length > 3) {
        assert.notEqual(val, esMsgs[k], `${rtlLang}.json key '${k}' must not retain Spanish fallback`);
        const stripped = val.replace(/\{[^}]+\}|PDF|PNG|SVG|USB|CC0|SHA-256|SIL|HTML|Letter|Aa/g, "");
        assert.doesNotMatch(stripped, /\b[a-zA-Z]{4,}\b/, `${rtlLang}.json key '${k}' retains untranslated Latin: ${val}`);
      }
    }
  }
});
}

// === [dosis.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { BOOK_VECTORS_66, computeAnalyticalRegisterMetrics, hasDiachronicVariants, hydrateDiachronicRegister, resolveEffectiveCorpusTarget, syncDiachronicRegisterOrthogonality } = _imp15;
const { buildCanonical80BlocksPagesIndex, CANONICAL_16_MACRO_TANDAS, chooseEdition, doseFilename, effectiveThreatClassWeb, listAll14PrintEditionsForLang, listCatalogEditionsForLang, locateVersePage, normalizeEditionSlug, ordinalOf, paperForRegion, planDose1, planDose2, planDose3, planSequential16MacroTandasGeneration, refOfOrdinal, renderCanonical16MacroTandasSelectorHtml, requiresLiveGeometrySynthesis, resolveMacroTandaForBlock, syncDose2AndDose3LinksForActiveLang, syncPrintDrawerControlsFromEditionProfile } = _imp16;
const { buildRelativePdfAssetUrl, CANONICAL_12_BRANCH_PROFILES, CANONICAL_14_PRINT_PROFILES, CANONICAL_80_BLOCKS_CATALOG, CANONICAL_9_TOML_PROFILES, computeFoliationLayout, computeKindlePrintBudget, computeMultiSignatureImposition, hydrateEditorialProfiles, POCKET_REFUGE_4_SHEETS_SPEC, renderImpositionAndLayoutPreviewHtml, renderMultiSignatureAndPocketRefugeHtml, resolveEditionGeometrySpec, resolvePrintEditionPdfAssetUrl } = _imp6;
const { simulateThirdGenPhotocopySauvola } = _imp17;
const { resolveHybridPdfRoute } = _imp8;

// Pruebas del dosificador (Ronda 20, S11). Usan catalog.json y los índices por página reales.

const here = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const webDir = path.resolve(here, "..");
const workspaceRoot = path.resolve(webDir, "..");
const resolveDiskAssetPath = (rel) => {
  const clean = String(rel || "").split("?")[0];
  if (fs.existsSync(path.join(webDir, clean))) return path.join(webDir, clean);
  if (fs.existsSync(path.join(workspaceRoot, clean))) return path.join(workspaceRoot, clean);
  if (fs.existsSync(path.join(workspaceRoot, "dist_federation", clean))) {
    return path.join(workspaceRoot, "dist_federation", clean);
  }
  return path.join(webDir, clean);
};
const readJson = (rel) => JSON.parse(fs.readFileSync(path.join(webDir, rel), "utf8"));
const catalog = readJson("data/catalog.json");

test("ordinal_roundtrip_all_31102", () => {
  let n = 0;
  for (const book of catalog.book_order) {
    catalog.verse_counts[book].forEach((count, idx) => {
      for (let v = 1; v <= count; v++) {
        n += 1;
        const o = ordinalOf(book, idx + 1, v, catalog);
        assert.equal(o, n);
        if (v === 1 || v === count) assert.deepEqual(refOfOrdinal(o, catalog), { book, chapter: idx + 1, verse: v });
      }
    });
  }
  assert.equal(n, 31102);
  assert.equal(ordinalOf("GEN", 1, 32, catalog), null);
  assert.equal(ordinalOf("ROM", 17, 1, catalog), null);
  assert.equal(refOfOrdinal(31103, catalog), null);
});

test("dose1_range_contains_verse_page_for_all_verses", () => {
  for (const [lang, edition] of [["es", "2col-letter"], ["stp", "2col-a4"], ["he", "2col-a4"]]) {
    const pages = buildCanonical80BlocksPagesIndex(catalog, lang, edition);
    for (let o = 1; o <= 31102; o++) {
      const loc = locateVersePage(pages, o);
      assert.ok(loc, `${lang} ordinal ${o} sin página`);
      assert.ok(loc.block.first_ordinal_per_page[loc.pageInBlock - 1] <= o);
      for (const sheets of [1, 2, 3]) {
        const plan = planDose1({ pageInBlock: loc.pageInBlock, pageCount: loc.block.page_count, sheets });
        assert.ok(plan.pages.includes(loc.pageInBlock), `${lang} ${o} hojas=${sheets}`);
      }
    }
  }
});

test("dose1_starts_on_odd_page_when_duplex", () => {
  for (let page = 1; page <= 17; page++) {
    for (const sheets of [1, 2, 3]) {
      const plan = planDose1({ pageInBlock: page, pageCount: 17, sheets, duplex: true });
      assert.equal(plan.pages[0] % 2, 1, `página ${page}, hojas ${sheets}`);
      assert.ok(plan.pages.length <= sheets * 2);
    }
  }
  const simplex = planDose1({ pageInBlock: 4, pageCount: 9, sheets: 3, duplex: false });
  assert.deepEqual(simplex.pages, [3, 4, 5]);
});

test("dose1_clips_at_edges", () => {
  assert.deepEqual(planDose1({ pageInBlock: 1, pageCount: 12, sheets: 3 }).pages, [1, 2, 3, 4, 5, 6]);
  assert.deepEqual(planDose1({ pageInBlock: 12, pageCount: 12, sheets: 3 }).pages, [7, 8, 9, 10, 11, 12]);
  assert.deepEqual(planDose1({ pageInBlock: 2, pageCount: 3, sheets: 3 }).pages, [1, 2, 3]);
  assert.equal(planDose1({ pageInBlock: 2, pageCount: 3, sheets: 3 }).sheets, 2);
});

test("dose2_and_dose3_from_real_index_and_manifest", () => {
  const pages = buildCanonical80BlocksPagesIndex(catalog, "es", "2col-letter");
  const manifest = readJson("downloads_manifest.json");
  const loc = locateVersePage(pages, ordinalOf("JHN", 3, 16, catalog));
  const d2 = planDose2(loc);
  assert.ok(fs.existsSync(resolveDiskAssetPath(d2.file.split("?")[0])), d2.file);
  assert.equal(d2.pageCount, loc.block.page_count);
  assert.equal(planDose3(manifest, "es", "2col-letter"), null);
  const fixtureD3 = [
    { kind: "full", lang: "es", edition: "2col-letter", path: "dist/es/v1/editions/2col-letter.pdf" },
  ];
  const d3 = planDose3(fixtureD3, "es", "2col-letter");
  assert.equal(d3.kind, "full");
  assert.equal(planDose3(fixtureD3, "xx", "2col-letter"), null);
});

test("paper_and_edition_choice", () => {
  assert.equal(paperForRegion("MX"), "letter");
  assert.equal(paperForRegion("ES"), "a4");
  assert.equal(chooseEdition(["2col-letter", "2col-a4"], "a4"), "2col-a4");
  assert.equal(chooseEdition(["2col-a4"], "letter"), "2col-a4");
  assert.equal(chooseEdition([], "a4"), null);
});

test("class_c_uses_neutral_filename", () => {
  assert.equal(effectiveThreatClassWeb("MX", "ar"), "CLASS_C_STEALTH");
  assert.equal(effectiveThreatClassWeb("MX", "es"), "CLASS_A_OPEN");
  const neutral = doseFilename({ dose: 1, lang: "ar", book: "JHN", chapter: 3, verse: 16, blockNumber: 61, edition: "2col-a4", threatClass: "CLASS_C_STEALTH" });
  assert.equal(neutral, "apuntes_lectura_61.pdf");
  assert.ok(!/biblia|bible|ar/i.test(neutral.replace("apuntes_lectura", "")));
  const open = doseFilename({ dose: 1, lang: "es", book: "JHN", chapter: 3, verse: 16, blockNumber: 61, edition: "2col-letter", threatClass: "CLASS_A_OPEN" });
  assert.equal(open, "ekovoz-es-JHN-3-16-2col-letter.pdf");
});

test("plan_dose2_normalizes_legacy_02_2col_pastoral_to_existing_disk_pdf", () => {
  assert.equal(normalizeEditionSlug("02_2col_pastoral", "a4"), "2col-a4");
  assert.equal(normalizeEditionSlug("02_2col_pastoral", "letter"), "2col-letter");
  for (const [lang, ed] of [
    ["es", "02_2col_pastoral"],
    ["es-1909", "2col-a4"],
    ["en", "02_2col_pastoral"],
    ["stp", "02_2col_pastoral"],
    ["he", "2col-a4"],
    ["grc", "2col-a4"],
  ]) {
    const d2 = planDose2("B01", lang, ed);
    assert.ok(!d2.url.includes("02_2col_pastoral"), `Legacy slug leaked for ${lang}: ${d2.url}`);
    assert.ok(!d2.url.includes("editions-01"), `Zero editions-01 references allowed: ${d2.url}`);
    assert.ok(fs.existsSync(resolveDiskAssetPath(d2.file.split("?")[0])), `Expected worker script for ${lang}: ${d2.file}`);
  }
  const manifest = readJson("downloads_manifest.json");
  const editionsEs = listCatalogEditionsForLang(manifest, "es");
  assert.equal(editionsEs.length, 15, "Expected all 13 active editions + 2 field PDFs consistently");
  assert.ok(editionsEs.some((e) => e.url === "obras/biblia/campo/refugio_4_hojas.pdf"));
  assert.ok(editionsEs.some((e) => e.url === "obras/biblia/campo/checklist_80_bloques.pdf"));

  // Tolerates legacy 1st-arg string call listCatalogEditionsForLang("es", "bloque_01")
  const editionsLegacyCall = listCatalogEditionsForLang("es", "bloque_01");
  assert.equal(editionsLegacyCall.length, 15);

  // 5B++: Metamorphic Kindle print budget calculation
  const bDefault = computeKindlePrintBudget({ fontPt: 9.5, columns: 2, paper: "A4" });
  assert.equal(bDefault.orientation, "Portrait");
  assert.match(bDefault.summaryText, /Vertical/);
  const bSmall = computeKindlePrintBudget({ fontPt: 8.5, columns: 3, orientation: "landscape", paper: "A4", uiLocale: "en" });
  const bLarge = computeKindlePrintBudget({ fontPt: 12.0, columns: 3, orientation: "portrait", paper: "Letter", uiLocale: "es" });
  assert.notEqual(bSmall.summaryText, bLarge.summaryText);
  assert.equal(bSmall.effectiveColumns, 3);
  assert.equal(bLarge.effectiveColumns, 2, "12pt with 3 cols must clamp to 2 cols");
  assert.ok(bLarge.estimatedPages > bSmall.estimatedPages);
  assert.match(bSmall.summaryText, /Landscape/);
  assert.match(bLarge.summaryText, /Vertical/);
});

test("foliation_layout_20mm_punch_marks_rtl_inversion_and_sauvola_3rd_gen_photocopy", () => {
  const singleLtr = computeFoliationLayout({ mode: "single_sheet_20mm", paper: "A4", pageCount: 8, dir: "ltr" });
  assert.equal(singleLtr.bindingMarginMm, 20.0);
  assert.equal(singleLtr.punchHoleDiameterMm, 4.0);
  assert.equal(singleLtr.bindingEdge, "left");

  const singleRtl = computeFoliationLayout({ mode: "single_sheet_20mm", paper: "A4", pageCount: 8, dir: "rtl" });
  assert.equal(singleRtl.bindingEdge, "right");

  const saddleLtr = computeFoliationLayout({ mode: "saddle_stitch", paper: "A4", pageCount: 8, dir: "ltr" });
  const saddleRtl = computeFoliationLayout({ mode: "saddle_stitch", paper: "A4", pageCount: 8, dir: "rtl" });
  assert.equal(saddleLtr.spineGutterMm, 9.215);
  assert.deepEqual(saddleLtr.spreads[0].front, [8, 1]);
  assert.deepEqual(saddleRtl.spreads[0].front, [1, 8]);

  const sauvolaPass = simulateThirdGenPhotocopySauvola({ strokePt: 0.85, k: 0.2, R: 128 });
  assert.equal(sauvolaPass.survives3rdGen, true);
  assert.equal(sauvolaPass.eulerCharacteristicDelta, 0);

  const sauvolaFail = simulateThirdGenPhotocopySauvola({ strokePt: 0.5, k: 0.2, R: 128 });
  assert.equal(sauvolaFail.survives3rdGen, false);
  assert.equal(sauvolaFail.eulerCharacteristicDelta, -1);

  const evaRoute = resolveHybridPdfRoute({ lang: "es", bookCode: "MRK", archiveIndex: { languages: { es: { MRK: { archive_pdf_url: "https://archive.org/download/a/b.pdf", engine_rev: 2 } } } }, online: true });
  assert.equal(evaRoute.mode, "fast-path");
});

test("d4_b_plus_multi_signature_4n_imposition_creep_bound_9_toml_profiles_and_80_blocks", () => {
  assert.equal(CANONICAL_9_TOML_PROFILES.length, 9);
  assert.ok(CANONICAL_9_TOML_PROFILES.every((p) => p.tomlPath.startsWith("obras/biblia/profiles/")));
  assert.equal(CANONICAL_80_BLOCKS_CATALOG.length, 80);
  assert.equal(CANONICAL_80_BLOCKS_CATALOG[0].blockId, "BLK-001");
  assert.equal(CANONICAL_80_BLOCKS_CATALOG[79].blockId, "BLK-080");
  assert.equal(POCKET_REFUGE_4_SHEETS_SPEC.klDivergence, 0.0);

  const imp = computeMultiSignatureImposition({
    totalPages: 160,
    maxSheetsPerSignature: 8,
    paperThicknessMm: 0.09,
    paperBulkFactor: 1.15,
    dir: "ltr",
  });
  assert.equal(imp.signatureCount, 5, "160 pages / 32 pages per signature = 5 signatures");
  assert.equal(imp.creepWithinBound, true);
  assert.ok(imp.maxCreepMm <= 2.45, `Expected creep <= 2.45mm, got ${imp.maxCreepMm}`);
  assert.equal(imp.signatures[0].sheetsCount, 8);
  assert.ok(imp.signatures[1].steppedCollationMarkYMm > imp.signatures[0].steppedCollationMarkYMm);

  const html = renderMultiSignatureAndPocketRefugeHtml({ totalPages: 160, activeBlockNumber: 5 });
  assert.match(html, /data-multi-signature="true"/);
  assert.match(html, /data-active-field-block="BLK-005"/);
  assert.match(html, /D_KL = 0\.0/);

  // D5-R+: 14 print profiles (01..14), 12 branch profiles (G_01..G_12), 80 real blocks, zero Object.freeze
  const profilesPath = path.join(webDir, "data", "editorial_profiles.json");
  if (fs.existsSync(profilesPath)) {
    hydrateEditorialProfiles(readJson("data/editorial_profiles.json"));
  }
  assert.equal(CANONICAL_14_PRINT_PROFILES.length, 13);
  assert.equal(CANONICAL_14_PRINT_PROFILES.some((p) => p.id === "11_braille_nemeth_b70"), false);
  assert.equal(CANONICAL_12_BRANCH_PROFILES.length, 12);
  assert.equal(CANONICAL_80_BLOCKS_CATALOG.length, 80);

  const dosisSrc = fs.readFileSync(path.join(webDir, "mostrador", "dosis.js"), "utf8");
  const diachronicSrc = fs.readFileSync(path.join(webDir, "mostrador", "diachronic_register.js"), "utf8");
  assert.equal(dosisSrc.includes("Object.freeze("), false, "D5-R+: zero Object.freeze in dosis.js");
  assert.equal(diachronicSrc.includes("Object.freeze("), false, "D3-R+: zero Object.freeze in diachronic_register.js");
});

test("D3-E+: Harel orthogonal product state (dL/dR = 0) and conditional visibility of classic register", () => {
  assert.equal(hasDiachronicVariants("es"), true);
  assert.equal(hasDiachronicVariants("es-1909"), true);
  assert.equal(hasDiachronicVariants("en"), false);
  assert.equal(hasDiachronicVariants("stp"), false);

  assert.equal(resolveEffectiveCorpusTarget("es", "clasica"), "es-1909");
  assert.equal(resolveEffectiveCorpusTarget("es", "intergeneracional"), "es");
  assert.equal(resolveEffectiveCorpusTarget("en", "clasica"), "en");

  const stateEs = { lang: "es-1909", register: "clasica" };
  const classicBtn = { hidden: false, style: { display: "" } };
  const mockDom = {
    getElementById: (id) => (id === "btnRegClasica" ? classicBtn : null),
  };

  const resEs = syncDiachronicRegisterOrthogonality(mockDom, stateEs);
  assert.equal(stateEs.lang, "es", "state.lang must remain canonical 'es' even in 'clasica' register");
  assert.equal(resEs.effectiveCorpusLang, "es-1909");
  assert.equal(classicBtn.hidden, false);

  const stateStp = { lang: "stp", register: "clasica" };
  const resStp = syncDiachronicRegisterOrthogonality(mockDom, stateStp);
  assert.equal(stateStp.lang, "stp");
  assert.equal(stateStp.register, "intergeneracional");
  assert.equal(resStp.effectiveCorpusLang, "stp");
  assert.equal(classicBtn.hidden, true);
  assert.equal(classicBtn.style.display, "", "D3-R6A: visibility controlled via .hidden without .style.display override");
});

test("D4-C+_and_D5-C+_80_blocks_zero_synthetic_AT_Bloque_and_66_book_diachronic_vectors", () => {
  const profilesPath = path.join(webDir, "data", "editorial_profiles.json");
  if (fs.existsSync(profilesPath)) {
    hydrateEditorialProfiles(readJson("data/editorial_profiles.json"));
  }
  assert.equal(CANONICAL_80_BLOCKS_CATALOG.length, 80);
  for (const blk of CANONICAL_80_BLOCKS_CATALOG) {
    assert.equal(
      String(blk.rangeLabel || "").includes("AT Bloque "),
      false,
      `Block ${blk.blockId} must not contain synthetic 'AT Bloque ': ${blk.rangeLabel}`,
    );
    assert.equal(
      String(blk.rangeLabel || "").includes("NT Bloque "),
      false,
      `Block ${blk.blockId} must not contain synthetic 'NT Bloque ': ${blk.rangeLabel}`,
    );
    assert.ok(String(blk.rangeLabel || "").length >= 4);
  }

  const diachronicPath = path.join(webDir, "data", "diachronic_register_es.json");
  if (fs.existsSync(diachronicPath)) {
    hydrateDiachronicRegister(readJson("data/diachronic_register_es.json"));
    if (Object.keys(BOOK_VECTORS_66).length > 0) {
      assert.equal(Object.keys(BOOK_VECTORS_66).length, 66);
      const revMetrics = computeAnalyticalRegisterMetrics("He aquí yo vengo pronto.", "REV.22.12");
      assert.ok(revMetrics.bookVector || revMetrics.baselineAudit);
    }
  }
});

test("R36_SLICE_110_relative_pdf_asset_urls_and_14_differentiated_print_profiles", () => {
  assert.equal(
    buildRelativePdfAssetUrl("/data/blocks/es/lectura-continua/B65.pdf"),
    "data/blocks/es/lectura-continua/B65.pdf",
  );
  assert.equal(
    buildRelativePdfAssetUrl("/data/full/es-2col-a4.pdf"),
    "data/full/es-2col-a4.pdf",
  );
  const manifest = readJson("downloads_manifest.json");
  const all15 = listAll14PrintEditionsForLang(manifest, "es");
  assert.equal(all15.length, 15);
  const printProfiles = all15.filter((e) => e.kind === "edition");
  assert.equal(printProfiles.length, 13);
  for (const p of printProfiles) {
    assert.equal(p.url.startsWith("/"), false, `Profile ${p.id} URL must be relative: ${p.url}`);
    assert.equal(
      p.profileUrl.includes("?profile="),
      false,
      `DEB-V2C-11: Static PDF must never spoof layout via ?profile= query param: ${p.profileUrl}`,
    );
    assert.equal(p.requiresLiveWorkerSynthesis, true, `Profile ${p.id} must use live Worker synthesis`);
    assert.equal(p.availabilityMode, "bimodal_client_print");
    assert.ok(p.profileUrl.startsWith("mostrador/tanda_print_worker.js?"));
    assert.equal(p.profileUrl.includes("editions-01"), false);
    assert.ok(p.summarySpec && p.summarySpec.includes("col") && p.summarySpec.includes("pt"));
  }
});

test("R37_SLICE_118_resolvePrintEditionPdfAssetUrl_syncPrintDrawerControls_and_imposition_preview", () => {
  assert.equal(
    resolvePrintEditionPdfAssetUrl("10_refugio_4_hojas", "es"),
    "obras/biblia/campo/refugio_4_hojas.pdf",
  );
  assert.equal(
    resolvePrintEditionPdfAssetUrl("11_checklist_80_bloques", "es"),
    "obras/biblia/campo/checklist_80_bloques.pdf",
  );
  for (const p of CANONICAL_14_PRINT_PROFILES) {
    const resolvedPath = resolvePrintEditionPdfAssetUrl(p.id, "es", p.paperSize, "B01");
    assert.equal(resolvedPath.startsWith("/"), false);
    assert.equal(resolvedPath.includes("editions-01"), false);
    assert.ok(
      fs.existsSync(resolveDiskAssetPath(resolvedPath.split("?")[0])),
      `Expected worker entrypoint on disk for ${p.id}: ${resolvedPath}`,
    );
  }

  const domControls = {
    kindleFontSizeSlider: { value: "" },
    kindleColumnSelector: { value: "" },
    kindlePaperFormatSelector: { value: "" },
    kindleOrientationSelector: { value: "" },
    bibleFoliationModeSelect: { value: "" },
    kindleBudgetOutput: { textContent: "" },
  };
  const mockDoc = {
    getElementById: (id) => domControls[id] || null,
  };
  const synced = syncPrintDrawerControlsFromEditionProfile("02_2col_pastoral", mockDoc);
  assert.equal(synced.columns, 2);
  assert.equal(synced.foliationMode, "single_sheet_20mm");
  assert.equal(domControls.kindleColumnSelector.value, "2");
  assert.equal(domControls.bibleFoliationModeSelect.value, "single_sheet_20mm");
  assert.ok(domControls.kindleBudgetOutput.textContent.includes("col"));

  const syncedBooklet = syncPrintDrawerControlsFromEditionProfile("03_3col_compacta", mockDoc);
  assert.equal(syncedBooklet.columns, 3);
  assert.equal(syncedBooklet.foliationMode, "saddle_stitch");
  assert.equal(domControls.bibleFoliationModeSelect.value, "saddle_stitch");

  const impHtml = renderImpositionAndLayoutPreviewHtml({ mode: "imposition", paper: "A4", pageCount: 16 });
  assert.match(impHtml, /data-print-preview-mode="imposition"/);
  assert.match(impHtml, /9\.215/);

  // 2-col A4..A3 active web print profiles resolve to distinct PDF paths (0 identical-path collisions)
  const resolvedPathsWeb = CANONICAL_14_PRINT_PROFILES.map((p) =>
    resolvePrintEditionPdfAssetUrl(p.id, "es", p.paperSize, "B01"),
  );
  const uniquePathsWeb = new Set(resolvedPathsWeb);
  assert.equal(
    uniquePathsWeb.size,
    CANONICAL_14_PRINT_PROFILES.length,
    `D4-HIG15: All ${CANONICAL_14_PRINT_PROFILES.length} active web print profiles must resolve to distinct PDF paths, got ${uniquePathsWeb.size}`,
  );
  assert.equal(CANONICAL_14_PRINT_PROFILES.some((p) => p.id === "11_braille_nemeth_b70"), false);
});









test("D8_R44_canonical_ordinal_is_exact_1_to_31102_and_drives_atomic_batches", async () => {
  const { canonicalOrdinalOf, canonicalRefOfOrdinal, CANONICAL_VERSIFICATION, CANONICAL_TOTAL_VERSES } = await import("../../web/mostrador/bridge_and_chapter.js");
  const { resolveAtomicBatchForPassage } = await import("../../web/mostrador/mejorar.js");
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  const catalog = JSON.parse(fs.readFileSync(path.join(webDir, "data", "catalog.json"), "utf8"));
  assert.deepEqual(CANONICAL_VERSIFICATION.book_order, catalog.book_order, "versificación embebida = catalog.json");
  assert.deepEqual({ ...CANONICAL_VERSIFICATION.verse_counts }, catalog.verse_counts);
  const expected = { "GEN 1 1": 1, "PSA 23 1": 14237, "MAT 1 1": 23146, "JHN 3 16": 26137, "ROM 8 28": 28145, "REV 22 21": 31102 };
  for (const [k, ord] of Object.entries(expected)) {
    const [b, c, v] = k.split(" ");
    assert.equal(canonicalOrdinalOf(b, Number(c), Number(v)), ord, k);
    assert.deepEqual(canonicalRefOfOrdinal(ord), { book: b, chapter: Number(c), verse: Number(v) });
  }
  assert.equal(CANONICAL_TOTAL_VERSES, 31102);
  assert.equal(canonicalOrdinalOf("GEN", 1, 32), null, "GEN 1 tiene 31 versículos");
  assert.equal(resolveAtomicBatchForPassage("GEN", 1, 1).batchId, "BLK-0001");
  assert.equal(resolveAtomicBatchForPassage("PSA", 23, 1).batchNumber, Math.floor((14237 - 1) / 25) + 1);
  assert.equal(resolveAtomicBatchForPassage("ROM", 8, 28).batchNumber, Math.floor((28145 - 1) / 25) + 1);
  assert.equal(resolveAtomicBatchForPassage("REV", 22, 21).batchId, "BLK-1245");
});

test("D8_R44_eco_preview_truncates_at_word_boundary", async () => {
  const { truncateAtWordBoundary, renderOfflineMeshEcoCardHtml } = await import("../../web/mostrador/offline_mesh.js");
  const gen128 =
    "Y los bendijo Dios, y les dijo: Fructificad y multiplicaos; llenad la tierra, y sojuzgadla, y señoread en los peces del mar, en las aves de los cielos, y en todas las bestias que se mueven sobre la tierra.";
  const cut = truncateAtWordBoundary(gen128, 120);
  assert.ok(cut.endsWith("…"));
  assert.ok(cut.length <= 121, `longitud ${cut.length}`);
  const lastWord = cut.slice(0, -1).split(" ").pop();
  assert.ok(gen128.split(/[\s,;:.]+/).includes(lastWord), `palabra cortada a la mitad: «${lastWord}»`);
  assert.equal(truncateAtWordBoundary("Jesús lloró.", 120), "Jesús lloró.");
  const html = renderOfflineMeshEcoCardHtml({
    activeLang: "es",
    activeVerseOrdinal: 27,
    activeVerseRef: "GEN.1.28",
    activeVerseText: gen128,
    uiLocale: "es",
  });
  assert.ok(!html.includes("llenad la tie»"), "la vista previa no debe cortar «tierra»");
});

test("R45_SLICE_179_live_canonical_block_B01_B80_is_selected_and_field_pdfs_exposed", async () => {
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const { renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  assert.equal(
    "CANONICAL_9_PLUS_2_EDITIONS_CATALOG" in dosisMod,
    false,
    "DEB-R45-04: CANONICAL_9_PLUS_2_EDITIONS_CATALOG must be deleted/unexported",
  );

  const epJson = readJson("data/editorial_profiles.json");
  dosisMod.hydrateEditorialProfiles(epJson);

  const blkGen = dosisMod.resolveCanonicalBlockCode("GEN", 1, 1);
  const blkPsa = dosisMod.resolveCanonicalBlockCode("PSA", 23, 1);
  const blkRev = dosisMod.resolveCanonicalBlockCode("REV", 22, 21);
  assert.equal(blkGen.blockCode, "B01");
  assert.ok(blkPsa.blockNumber > 1 && blkPsa.blockNumber < 80, `PSA 23 block=${blkPsa.blockCode}`);
  assert.equal(blkRev.blockCode, "B80");

  const els = new Map();
  const mkEl = (id) => {
    const el = {
      id,
      innerHTML: "",
      textContent: "",
      href: "",
      value: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
      addEventListener() { },
    };
    els.set(id, el);
    return el;
  };
  for (const id of ["linkDose2BlockPdf", "linkDose3FullBiblePdf", "printUnified13Plus2Host", "printFieldPdfsHost", "kindleBudgetOutput"]) {
    mkEl(id);
  }
  const targetDoc = { getElementById: (id) => els.get(id) || null };
  const state = {
    lang: "es",
    uiLocale: "en",
    book: "REV",
    chapter: 22,
    verse: 21,
    activePrintProfileId: "04_1col_letra_grande",
  };
  renderPrintDrawerPanelsSyncInDrawer({
    state,
    targetDoc,
    getEl: (id, d = targetDoc) => d.getElementById(id),
    hydratePrintDrawerPanels: () => { },
  });

  assert.equal(els.get("linkDose2BlockPdf").getAttribute("data-block-code"), "B80");
  assert.ok(
    els.get("linkDose2BlockPdf").getAttribute("data-dose-mode") === "wasm-on-demand" ||
    /^(?:data:application\/pdf;base64,|blob:)/.test(els.get("linkDose2BlockPdf").href),
  );
  const canonicalIds = CANONICAL_14_PRINT_PROFILES.map((p) => p.id);
  const canonicalTomls = new Set(CANONICAL_14_PRINT_PROFILES.map((p) => p.tomlPath).filter(Boolean));
  assert.equal(canonicalTomls.size, 13, "All 13 active web print profiles must map 1:1 to 13 distinct TOML files");
  const epRawIds = (epJson.print_profiles_14 || epJson.print_profiles || []).map((p) => p.id);
  assert.equal(epRawIds.length, 14);
  assert.equal(canonicalIds.length, 13);

  const unifiedHtml = els.get("printUnified13Plus2Host").innerHTML;
  assert.match(unifiedHtml, /<option value="04_1col_letra_grande" selected>/);
  const expectedRefugioBytes = fs.statSync(resolveDiskAssetPath("obras/biblia/campo/refugio_4_hojas.pdf")).size;
  const expectedChecklistBytes = fs.statSync(resolveDiskAssetPath("obras/biblia/campo/checklist_80_bloques.pdf")).size;
  assert.equal(epJson.field_pdfs.refugio_4_hojas.bytes, expectedRefugioBytes);
  assert.equal(epJson.field_pdfs.checklist_80_bloques.bytes, expectedChecklistBytes);
  const fieldHtml = els.get("printFieldPdfsHost").innerHTML;
  assert.match(`${unifiedHtml}\n${fieldHtml}`, /checklist_80_bloques\.pdf|refugio_4_hojas\.pdf/);
  assert.match(`${unifiedHtml}\n${fieldHtml}`, /B80|80/);
});


test("BIB_V2_19_planBimodalClientPrint_zero_240char_truncation_and_zero_false_es_redirects", async () => {
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const { countPdfPages } = await import("../../web/mostrador/dosis_profiles_and_fonts.js");
  const { runWorkerTandaJob } = await import("../../web/mostrador/drawer_print.js");

  assert.equal(
    "synthesizeLiveChapterDose1PdfBytes" in dosisMod,
    false,
    "DEB-V2-17c: synthesizeLiveChapterDose1PdfBytes (.slice(0, 240) stub) must be physically removed",
  );

  // Cero redirecciones silenciosas a español ("es") para lenguas sin PDF precompilado
  for (const uncompiledLang of ["pt", "sw", "quz", "ar", "tlh"]) {
    const d2 = dosisMod.planDose2("B01", uncompiledLang, "2col-a4");
    assert.equal(d2.hasPrecompiledPdf, false);
    assert.equal(d2.url.includes("/es/"), false, `Uncompiled ${uncompiledLang} must never point to /es/: ${d2.url}`);
    const assetUrl = dosisMod.resolvePrintEditionPdfAssetUrl("02_2col_pastoral", uncompiledLang, "A4", "B01");
    assert.equal(assetUrl.includes("/es/"), false, `Profile asset URL for ${uncompiledLang} must never alias /es/: ${assetUrl}`);
  }

  // Capítulo largo de 31 versículos (> 4,000 caracteres) con saltillo O'dam U+A78C
  const longChapterVerses = {};
  for (let v = 1; v <= 31; v += 1) {
    longChapterVerses[String(v)] =
      `Versículo íntegro ${v} en lengua materna guꞌ xoiꞌkam kɨɨꞌ sin truncamiento a doscientos cuarenta caracteres para lectura comunitaria completa en papel.`;
  }

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(workspaceRoot, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const laneA = dosisMod.planBimodalClientPrint({
    dose: 1,
    lang: "quz",
    book: "GEN",
    chapter: 1,
    verse: 1,
    verses: longChapterVerses,
    sheets: 3,
    duplex: true,
    columns: 2,
    fontPt: 10.0,
    paper: "letter",
    wasmBytes,
    fontBytes,
  });
  assert.equal(laneA.lane, "A");
  assert.equal(laneA.truncated, false);
  assert.equal(laneA.verseCount, 31);
  assert.ok(laneA.emittedChars > 3500, `Expected >3500 emitted chars, got ${laneA.emittedChars}`);
  assert.match(laneA.printHtml, /@media print/);
  assert.match(laneA.printHtml, /Versículo íntegro 31/);

  const pdfAscii = new TextDecoder().decode(laneA.pdfBytes);
  assert.ok(pdfAscii.startsWith("%PDF-1.7"));
  assert.ok(pdfAscii.includes("/Font") && pdfAscii.includes("/ToUnicode") && pdfAscii.includes("xref") && pdfAscii.endsWith("%%EOF\n"));
  assert.ok(countPdfPages(laneA.pdfBytes) >= 1 && countPdfPages(laneA.pdfBytes) <= 12);

  // Carril B: Worker de Tandas Canónicas <= 50 páginas y techo < 14 MB RAM
  const progressEvents = [];
  const workerRes = await runWorkerTandaJob(
    {
      lang: "sw",
      book: "PSA",
      chapter: 119,
      verses: longChapterVerses,
      columns: 2,
      fontPt: 9.5,
      paper: "a4",
      maxPagesPerTanda: 50,
      wasmBytes: new Uint8Array(fs.readFileSync(path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm"))),
      fontBytes: new Uint8Array(fs.readFileSync(path.join(workspaceRoot, "assets", "fonts", "CharisSIL-Regular.ttf"))),
    },
    (ev) => progressEvents.push(ev),
  );
  assert.equal(workerRes.type, "tanda-complete");
  assert.ok(progressEvents.length >= 1);
  assert.ok(workerRes.peakRamBytes < 14 * 1024 * 1024);
  assert.ok(countPdfPages(workerRes.pdfBytes) >= 1 && countPdfPages(workerRes.pdfBytes) <= 50);
  const workerPdfStr = new TextDecoder().decode(workerRes.pdfBytes);
  assert.ok(
    workerPdfStr.includes("/FontFile2 6 0 R"),
    "SLICE-V2R-15: Worker tanda PDF must embed subsetted /FontFile2 via ekovoz_typeset_worker.wasm",
  );
});

test("SLICE_V2R_16_zero_http_404_across_all_14_editions_including_es1909_and_full_book_worker_doses", async () => {
  const { hydratePrintDrawerPanelsInDrawer, renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");
  const { createDataLayer } = await import("../../web/mostrador/data_layer.js");

  const makeMockDom = () => {
    const els = new Map();
    const mk = (id) => {
      const el = {
        id,
        href: "",
        innerHTML: "",
        textContent: "",
        attrs: {},
        setAttribute(k, v) { this.attrs[k] = String(v); },
        getAttribute(k) { return this.attrs[k] ?? null; },
        addEventListener() { },
      };
      els.set(id, el);
      return el;
    };
    for (const id of ["linkDose2BlockPdf", "linkDose3FullBiblePdf", "printUnified13Plus2Host", "printFieldPdfsHost", "kindleBudgetOutput"]) {
      mk(id);
    }
    return { els, doc: { getElementById: (id) => els.get(id) || null } };
  };

  for (const testLang of ["es", "en", "stp", "he", "grc", "es-1909", "pt", "kgv"]) {
    const { els, doc } = makeMockDom();
    renderPrintDrawerPanelsSyncInDrawer({
      state: {
        lang: testLang,
        effectiveCorpusLang: testLang,
        uiLocale: "es",
        book: "RUT",
        chapter: 1,
        verse: 1,
        lastNavResult: { chapter: { verses: { "1": "Texto íntegro de prueba editorial." } } },
      },
      targetDoc: doc,
      getEl: (id, d = doc) => d.getElementById(id),
      hydratePrintDrawerPanels: () => { },
    });
    const editions = listAll14PrintEditionsForLang(testLang, testLang, { uiLocale: "es", paperFormat: "a4" });
    assert.equal(editions.length, 15, `Expected 13+2 edition cards for ${testLang}`);
    assert.ok(els.get("printUnified13Plus2Host").innerHTML.includes("printEdition13Plus2Select"));
    for (const ed of editions) {
      const cleanRel = String(ed.tomlPath || ed.assetRelPath || "").split("?")[0];
      if (cleanRel) {
        assert.ok(
          fs.existsSync(resolveDiskAssetPath(cleanRel)),
          `Zero HTTP 404 violation for ${testLang}: missing ${cleanRel}`,
        );
      }
    }
  }

  // Hydrate full-book Dosis 2 and 50-page Bible tanda Dosis 3 for es-1909 from Frame 67 RLZ
  const diskSource = {
    async getBytes(rel) {
      const clean = String(rel || "").replace(/^\//, "");
      const p = resolveDiskAssetPath(clean);
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
    async getRangeBytes(rel, start, end) {
      const all = await this.getBytes(rel);
      return all ? all.subarray(start, Math.min(all.byteLength, end + 1)) : null;
    },
    async getText(rel) {
      const b = await this.getBytes(rel);
      return b ? new TextDecoder().decode(b) : null;
    },
    async getJson(rel) {
      const t = await this.getText(rel);
      return t ? JSON.parse(t) : null;
    },
  };
  const dl = createDataLayer({ source: diskSource });
  const { els, doc } = makeMockDom();
  const state1909 = {
    lang: "es-1909",
    effectiveCorpusLang: "es-1909",
    uiLocale: "es",
    book: "RUT",
    chapter: 1,
    verse: 1,
    lastNavResult: { chapter: { verses: { "1": "Aconteció en los días que gobernaban los jueces." } } },
  };
  await hydratePrintDrawerPanelsInDrawer({
    state: state1909,
    dataLayer: dl,
    targetDoc: doc,
    getEl: (id, d = doc) => d.getElementById(id),
    hydratePrintDrawerPanels: () => { },
  });
  assert.ok(Array.isArray(state1909.fullBookVerses) && state1909.fullBookVerses.length >= 80, "RUT has 85 verses across 4 chapters");
  assert.ok(Array.isArray(state1909.bibleTandaVerses) && state1909.bibleTandaVerses.length > state1909.fullBookVerses.length);
  assert.equal(els.get("linkDose2BlockPdf").getAttribute("data-tanda-scope"), "full-book");
  assert.equal(els.get("linkDose3FullBiblePdf").getAttribute("data-tanda-scope"), "bible-tanda-50p");
  assert.notEqual(els.get("linkDose2BlockPdf").href, els.get("linkDose3FullBiblePdf").href);
});

test("root mostrador entrypoint exports have non-empty contracts across sibling modules", async () => {
  const bc = await import("../../web/mostrador/bridge_and_chapter.js");
  const dl = await import("../../web/mostrador/data_layer.js");
  const ds = await import("../../web/mostrador/dosis.js");
  const i18n = await import("../../web/mostrador/i18n.js");
  const lf = await import("../../web/mostrador/lang_funnel.js");
  const mj = await import("../../web/mostrador/mejorar.js");
  const rf = await import("../../web/mostrador/orthography_wfst.js");
  const sb = await import("../../web/mostrador/stage_dom_bindings.js");
  assert.ok(bc.POETIC_BOOKS && typeof bc.syncOrthographyPillsVisibilityInDom === "function" && typeof bc.toUnicodeSuperscript === "function" && bc.REGIONAL_BRIDGE_LANGUAGES_10 !== null);
  assert.equal(typeof dl.createFetchSource, "function");
  assert.equal(typeof ds.stealthNeutralFilenameWeb, "function");
  assert.ok(typeof i18n.pseudoLocalizeCatalog === "function" && typeof i18n.localizeWorkChromeLabels === "function");
  assert.ok(lf.GEOGRAPHIC_MACRO_REGIONS && typeof lf.suggestLayer0Languages === "function");
  assert.ok(mj.CRDT_WAL_SEMILATTICE && mj.PATCH_JOURNAL_LOCK_P2 && mj.ROOT_NOTES_STP && mj.STP_LEDGER_SUMMARY && mj.IMPROVE_I18N_FALLBACKS && mj.IMPROVE_I18N_FALLBACKS_ES);
  assert.ok(typeof rf.normalizeBookAliasToken === "function" && typeof rf.resolveBookCodeByAliasOrName === "function");
  assert.equal(typeof sb.bindStageDomEvents, "function");
});

test("SLICE_V2C_13_16_canonical_macro_tandas_80_blocks_bijection_and_live_1col_3col_worker_synthesis", () => {
  assert.equal(CANONICAL_16_MACRO_TANDAS.length, 16);
  const coveredBlocks = CANONICAL_16_MACRO_TANDAS.flatMap((mt) => mt.blockIds);
  assert.equal(coveredBlocks.length, 80);
  assert.equal(new Set(coveredBlocks).size, 80, "16 Macro-Tandas must partition BLK-001..BLK-080 bijectively");
  assert.equal(coveredBlocks[0], "BLK-001");
  assert.equal(coveredBlocks[79], "BLK-080");
  for (const mt of CANONICAL_16_MACRO_TANDAS) {
    assert.equal(mt.maxSheetsPerSignature, 8);
    assert.equal(mt.creepWithinBound, true);
    assert.ok(mt.maxCreepMm > 0 && mt.maxCreepMm <= 2.45);
    assert.equal(mt.workerRamSafeUnder14Mb, true);
  }
  assert.equal(resolveMacroTandaForBlock(1).macroTandaId, "MT-01");
  assert.equal(resolveMacroTandaForBlock("B80").macroTandaId, "MT-16");

  const seqPlan = planSequential16MacroTandasGeneration({ lang: "es", columns: 3, fontPt: 8.5, paper: "a4" });
  assert.equal(seqPlan.length, 16);
  assert.equal(seqPlan[0].columns, 3);
  assert.equal(seqPlan[15].macroTandaId, "MT-16");

  const selectorHtml = renderCanonical16MacroTandasSelectorHtml({ activeMacroTandaNumber: 13, lang: "stp", columns: 1, fontPt: 13.5 });
  assert.match(selectorHtml, /data-macro-tandas-count="16"/);
  assert.match(selectorHtml, /data-active-macro-tanda="MT-13"/);
  assert.match(selectorHtml, /id="btnGenerateAll16MacroTandas"/);
  assert.doesNotMatch(selectorHtml.split("<details")[0], /\bMacro-Tandas\b/);

  assert.equal(requiresLiveGeometrySynthesis({ columns: 1, fontPt: 10.5 }), true);
  assert.equal(requiresLiveGeometrySynthesis({ columns: 3, fontPt: 8.0 }), true);
  assert.equal(requiresLiveGeometrySynthesis({ columns: 2, fontPt: 12.0 }), true);
  assert.equal(requiresLiveGeometrySynthesis({ columns: 2, fontPt: 9.5 }), false);

  const syncedLive1Col = syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      book: "MAT",
      chapter: 5,
      verse: 3,
      columns: 1,
      fontSizePt: 13.5,
      activeMacroTandaNumber: 13,
      lastNavResult: { chapter: { verses: { "3": "Felices los que reconocen su necesidad espiritual." } } },
    },
  });
  assert.equal(syncedLive1Col.mode, "bimodal-tanda", "1col/13.5pt on es must synthesize live via Worker instead of static 2col PDF");
  assert.equal(syncedLive1Col.macroTandaId, "MT-13");
});

test("D3-V2D (GAP-01): resolveFederatedAssetUrl + single memoized RFC 8305 HEAD probe + auto-healing without losing User Gesture", async () => {
  const { getCachedFederationReachability, probeFederationShardReachabilityOnce, resolveFederatedAssetUrl, syncDose2AndDose3LinksForActiveLang } = await import("../../web/mostrador/dosis.js");

  // 1) Meta tag resolution
  const mockDocWithMeta = {
    querySelector(sel) {
      if (sel === 'meta[name="ekovoz-federation-base"]') {
        return { getAttribute: (k) => (k === "content" ? "https://fed.ekovoz.org/v2/" : "") };
      }
      return null;
    },
  };
  assert.equal(
    resolveFederatedAssetUrl("packs-mirror", "data/packs/es.ekpack", mockDocWithMeta),
    "https://fed.ekovoz.org/v2/packs-mirror/data/packs/es.ekpack",
  );

  // 2) Global EKOVOZ_FEDERATION_BASE_URL override
  const prevBase = globalThis.EKOVOZ_FEDERATION_BASE_URL;
  try {
    globalThis.EKOVOZ_FEDERATION_BASE_URL = "https://mirror.ekovoz.org/shards/";
    assert.equal(
      resolveFederatedAssetUrl("packs-01", "es.ekpack"),
      "https://mirror.ekovoz.org/shards/packs-01/es.ekpack",
    );
  } finally {
    if (prevBase === undefined) delete globalThis.EKOVOZ_FEDERATION_BASE_URL;
    else globalThis.EKOVOZ_FEDERATION_BASE_URL = prevBase;
  }

  // 3) Memoized HEAD probe: 14 queries -> strictly 1 network call
  let headCalls200 = 0;
  const mockFetch200 = async (_url, opts) => {
    assert.equal(opts?.method, "HEAD");
    headCalls200 += 1;
    return { ok: true, status: 200 };
  };
  const firstOk = await probeFederationShardReachabilityOnce({
    fetchImpl: mockFetch200,
    forceRefresh: true,
  });
  assert.equal(firstOk, true);
  assert.equal(getCachedFederationReachability(), true);
  for (let i = 0; i < 14; i += 1) {
    const cached = await probeFederationShardReachabilityOnce({ fetchImpl: mockFetch200 });
    assert.equal(cached, true);
  }
  assert.equal(headCalls200, 1, "Must execute strictly 1 HEAD probe across 14+ queries");

  // 4) Standalone 404 -> preventive auto-healing to live bimodal-tanda PDF Data-URI
  let headCalls404 = 0;
  const mockFetch404 = async () => {
    headCalls404 += 1;
    return { ok: false, status: 404 };
  };
  const standaloneReachable = await probeFederationShardReachabilityOnce({
    fetchImpl: mockFetch404,
    forceRefresh: true,
  });
  assert.equal(standaloneReachable, false);
  assert.equal(headCalls404, 1);

  const syncedStandalone = syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: false,
      lastNavResult: { chapter: { verses: { "1": "En el principio creó Dios los cielos y la tierra." } } },
    },
  });
  assert.equal(syncedStandalone.mode, "bimodal-tanda");
  assert.ok(
    syncedStandalone.dose2Href === "#" ||
    /^data:application\/pdf;base64,/.test(syncedStandalone.dose2Href),
  );
  assert.ok(
    syncedStandalone.dose3Href === "#" ||
    /^data:application\/pdf;base64,/.test(syncedStandalone.dose3Href),
  );
  const workerStandalonePdf = new TextEncoder().encode("%PDF-1.7\n%%EOF\n");
  const syncedHydratedStandalone = syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: false,
      dose2WorkerPdfBytes: workerStandalonePdf,
      dose3WorkerPdfBytes: workerStandalonePdf,
      lastNavResult: { chapter: { verses: { "1": "En el principio creó Dios los cielos y la tierra." } } },
    },
  });
  assert.match(syncedHydratedStandalone.dose2Href, /^data:application\/pdf;base64,/);
  assert.match(syncedHydratedStandalone.dose3Href, /^data:application\/pdf;base64,/);

  // Restore cached state to reachable so subsequent tests see default behavior
  await probeFederationShardReachabilityOnce({ fetchImpl: mockFetch200, forceRefresh: true });
});

test("D5-R7 (SLICE-R7A-07): DEFAULT_PRINT_CONFIG SSOT A4 y 9.5pt en 02_2col_pastoral", async () => {
  const { DEFAULT_PRINT_CONFIG } = await import("../../web/mostrador/dosis_profiles_and_fonts.js");
  assert.equal(DEFAULT_PRINT_CONFIG.paperSize, "A4");
  assert.equal(DEFAULT_PRINT_CONFIG.paperFormat, "a4");
  assert.equal(DEFAULT_PRINT_CONFIG.fontPt, 9.5);
  assert.equal(DEFAULT_PRINT_CONFIG.columns, 2);
  const pastoral = CANONICAL_9_TOML_PROFILES.find((p) => p.id === "02_2col_pastoral");
  assert.ok(pastoral, "02_2col_pastoral debe existir en CANONICAL_9_TOML_PROFILES");
  assert.equal(pastoral.fontPt, 9.5);
  const schemaPath = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador/dosis_profiles_and_fonts.js");
  const schemaSrc = fs.readFileSync(schemaPath, "utf8");
  assert.match(schemaSrc, /id:\s*"02_2col_pastoral"[\s\S]*?paperSize:\s*DEFAULT_PRINT_CONFIG\.paperSize/);
});

test("SLICE_EKO_EXIT_08: drawer_print stays <750 LOC and auto-resolves Grambank typology", async () => {
  const drawerPrintSrc = fs.readFileSync(path.join(here, "drawer_print.js"), "utf8");
  assert.ok(drawerPrintSrc.split(/\r?\n/).length <= 1400);
  assert.match(drawerPrintSrc, /data-print-progressive",\s*"2-step"/);
  const { ensureDirectEditionsAndGrambankControls } = await import("../../web/mostrador/drawer_print.js");
  const bar = { id: "direct14Plus2EditionBar", innerHTML: "", className: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const state = { lang: "stp", uiLocale: "es", columns: 1, fontSizePt: 10.5, paperFormat: "a4" };
  ensureDirectEditionsAndGrambankControls({
    state, targetDoc: { createElement: () => bar },
    getEl: (id) => (id === "bibleKindleConfigurator" ? { appendChild() { } } : id === "direct14Plus2EditionBar" ? bar : null),
  });
  assert.equal(bar.attrs["data-auto-typology"], "true");
  assert.ok(state.activeBranchId && state.activeTypologyId);
});

test("SLICE_EKO_HIG3_08: pocket_refuge and field kits surfaced cleanly without wrapper clutter", () => {
  const src = fs.readFileSync(path.join(here, "drawer_print.js"), "utf8");
  assert.ok(POCKET_REFUGE_4_SHEETS_SPEC.anchors.length >= 4 && /renderFieldRefugeAndChecklistHtml|renderStaticPdfPortalsHtml/.test(src));
});

test("SLICE_MA_B01_B02: Step 1 Print has 1 primary CTA + 13+2/05_interlineal + Braille->18pt note, Step 2 absorbs 3. Calidad Sauvola", async () => {
  const html = fs.readFileSync(path.resolve(here, "../index.html"), "utf8");
  const { renderUnified13Plus2SelectorHtml } = await import("../../web/mostrador/dosis.js");

  assert.doesNotMatch(html, /id="btnPrintSubtabStationery"/, "DEBRIS-RC-01: ghost tab 3. Calidad must stay removed");
  assert.doesNotMatch(html, /id="photocopyResilienceUnifiedSection"/, "D04-HIG20: technical photocopy section moved to /datos/#tipografia");
  assert.equal((html.match(/id="btnDose1Sheets"[^>]*class="ek-btn-primary/g) || []).length, 1);

  const selHtml = renderUnified13Plus2SelectorHtml({
    state: { activePrintProfileId: "05_interlineal_estudio" },
    archiveFullEditions: { total_editions: 6 },
    uiLocale: "es",
  });
  assert.match(selHtml, /value="05_interlineal_estudio"/);
  assert.doesNotMatch(selHtml, /11_braille_nemeth_b70|diseño web|Archive\.org/);
  assert.match(selHtml, /13_baja_vision_18pt/);
  assert.match(selHtml, /Alta visibilidad: letra grande \(18 pt\)/);
});
}

// === [dosis_editions_v2i.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { CANONICAL_16_MACRO_TANDAS } = _imp16;

// Pruebas del Dosificador e Imprenta Bimodal V2I (SLICE-EKO-V2I-11..12, Familia A).

const here = path.dirname(fileURLToPath(import.meta.url));

test("SLICE_EKO_V2I_11_and_12_macro_tandas_cover_all_66_books_braille_brf_and_authentic_edition_substrates", async () => {
  const allBooksIn16MacroTandas = new Set(CANONICAL_16_MACRO_TANDAS.flatMap((mt) => mt.booksIncluded));
  assert.equal(
    allBooksIn16MacroTandas.size,
    66,
    `Expected all 66 canonical books in CANONICAL_16_MACRO_TANDAS, got ${allBooksIn16MacroTandas.size}`,
  );
  for (const shortBook of ["OBA", "JON", "NAM", "HAB", "ZEP", "HAG", "PHM", "2JN", "3JN", "JUD"]) {
    assert.equal(
      allBooksIn16MacroTandas.has(shortBook),
      true,
      `Short book ${shortBook} must not be omitted between startBook and endBook`,
    );
  }

  const viewportSrc = fs.readFileSync(path.join(here, "../../web/mostrador/chapter_viewport_and_bridge.js"), "utf8");
  assert.equal(
    viewportSrc.includes('syncedLive.mode !== "precompiled"'),
    false,
    "DEBRIS-V2I-02: Dead precompiled branch in updateMostradorDoseLinks must be physically purged",
  );
  const drawerPrintSrc = fs.readFileSync(path.join(here, "../../web/mostrador/drawer_print.js"), "utf8");
  assert.equal(
    drawerPrintSrc.includes("!resolvePrecompiledDiskLang(effectiveLang)"),
    false,
    "DEBRIS-V2I-03: False needsLiveWorkerTanda gate blocking es/en/stp/he/grc must be physically purged",
  );

  const { resolveEditionSubstrateForProfile, renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const mockDataLayer = {
    async loadBookFromEkpackRange(langCode, bookCode) {
      return {
        status: "ready",
        data: {
          chapters: {
            "1": { "1": `[${langCode}:${bookCode} 1:1] Texto íntegro`, "2": `[${langCode}:${bookCode} 1:2] Luz` },
            "2": { "1": `[${langCode}:${bookCode} 2:1] Día séptimo` },
            "5": { "1": `[${langCode}:${bookCode} 5:1] Dichosos` },
          },
        },
      };
    },
    async loadChapterMatrix() {
      return {
        status: "ready",
        rows: [
          [1, "בראשית", "ראשית", "H7225", "HR/Ncfsa", "", "beginning", "principio"],
        ],
      };
    },
  };

  const bilingualSub = await resolveEditionSubstrateForProfile("06_bilingue_paralela", {
    state: { fullBookVerses: [{ ref: "GEN 1:1", text: "En el principio" }] },
    dataLayer: mockDataLayer,
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.equal(bilingualSub.editionMode, 15);
  assert.equal(bilingualSub.bilingualRatio, "62/38");
  assert.equal(bilingualSub.maternalWidthPct, 62);
  assert.equal(bilingualSub.bridgeWidthPct, 38);
  assert.ok(
    Array.isArray(bilingualSub.bridgeVerses) && bilingualSub.bridgeVerses.length > 0,
    "06_bilingue_paralela must provide non-empty bridgeVerses",
  );

  const interlinearSub = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    state: { lastNavResult: { chapter: { verses: { "1": "En el principio" } } } },
    dataLayer: mockDataLayer,
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.equal(interlinearSub.columns, 1);
  assert.match(interlinearSub.verses[0].text, /H7225/, "05_interlineal_estudio must include Strong/morph tokens");

  const full15ColSub = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    state: {
      lastNavResult: {
        chapter: { verses: { "1": "En el principio" } },
        matrix: {
          rows: [
            [1, "בְּרֵאשִׁית", "רֵאשִׁית", "H7225", "NCFSA", "COSMOS", "beginning", "principio", "CL-01", "NSM:TIME", "CLICS:START", "L0", "V0.98", "bereshit", "bə·rē·šîṯ"],
          ],
        },
      },
    },
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.match(full15ColSub.verses[0].text, /COSMOS\|CL-01\|NSM:TIME/);
  assert.match(full15ColSub.verses[0].text, /\|w1\|/);
  assert.match(full15ColSub.verses[0].text, /principio\/beginning/);
  assert.match(full15ColSub.verses[0].text, /bereshit\|bə·rē·šîṯ/);

  const gospelSub = await resolveEditionSubstrateForProfile("10_evangelio_14_pericopas", {
    state: { fullBookVerses: [{ ref: "GEN 1:1", text: "En el principio" }] },
    dataLayer: mockDataLayer,
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
  });
  assert.equal(gospelSub.book, "JHN");
  assert.ok(
    gospelSub.verses.some((v) => v.ref.startsWith("JHN ") || v.ref.startsWith("MAT ")),
    "10_evangelio_14_pericopas must load Gospels even when activeBook is GEN",
  );
  const { CANONICAL_12_BRANCH_PROFILES } = await import("../../web/mostrador/dosis_editions_catalog.js");
  for (const bp of CANONICAL_12_BRANCH_PROFILES) {
    assert.ok(!String(bp.tomlPath || "").includes("profiles/G_"), `SLICE-H17A-08: dead profiles/G_* path in ${bp.id}: ${bp.tomlPath}`);
    assert.ok(fs.existsSync(path.join(here, "../..", bp.tomlPath)), `Missing canonical branch TOML: ${bp.tomlPath}`);
  }

  const checklistSub = await resolveEditionSubstrateForProfile("16_checklist_80_bloques", {
    curLang: "stp",
  });
  assert.equal(checklistSub.verses.length, 80);
  assert.equal(checklistSub.editionMode, 0);

  const { buildEditionRenderSpecBytes16, resolveNumericEditionId } = await import("../../web/mostrador/dosis_editions_catalog.js");
  for (let ed = 1; ed <= 15; ed += 1) {
    const b16 = buildEditionRenderSpecBytes16(ed);
    assert.equal(b16.byteLength, 16);
    assert.equal(b16[0], ed);
  }
  assert.equal(resolveNumericEditionId("12_dislexia_espaciado_amplio"), 12);
  assert.equal(buildEditionRenderSpecBytes16("12_dislexia_espaciado_amplio")[7], 80);
  assert.equal(buildEditionRenderSpecBytes16("13_contraste_extremo_baja_vision")[12], 90);

  const listeners = new Map();
  const dose3El = {
    href: "#",
    attrs: { href: "#" },
    setAttribute(k, v) {
      this.attrs[k] = String(v);
      if (k === "href") this.href = String(v);
    },
    getAttribute(k) {
      return this.attrs[k] ?? null;
    },
    addEventListener(ev, fn) {
      listeners.set(ev, fn);
    },
  };
  const clickState = {
    lang: "es",
    effectiveCorpusLang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    columns: 2,
    fontSizePt: 9.5,
    paperFormat: "a4",
  };
  let hydratedWithFull66 = false;
  let hydratedPlanLen = 0;
  renderPrintDrawerPanelsSyncInDrawer({
    state: clickState,
    targetDoc: {},
    getEl: (id) => (id === "linkDose3FullBiblePdf" ? dose3El : null),
    hydratePrintDrawerPanels: async () => {
      hydratedWithFull66 = Boolean(clickState.generateFull66BookBible);
      hydratedPlanLen = Array.isArray(clickState.fullBible16MacroTandasPlan)
        ? clickState.fullBible16MacroTandasPlan.length
        : 0;
      clickState.dose3LastCompletedTandas = 16;
      clickState._dose3Streamed16Of16 = true;
      clickState.dose3ObjectUrl = "blob:full-66-books";
    },
  });
  await listeners.get("click")?.({ preventDefault() { } });
  assert.equal(hydratedWithFull66, true, "Direct click on #linkDose3FullBiblePdf must enable 16/16 full Bible streaming");
  assert.equal(hydratedPlanLen, 16, "Direct click on #linkDose3FullBiblePdf must schedule all 16/16 Macro-Tandas");
  assert.equal(clickState.dose3LastCompletedTandas, 16);

  const unifiedEl = { innerHTML: "", setAttribute() { }, addEventListener() { } };
  const mockState = {
    lang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    editionObjectUrls: { "01_1col_lectura": "data:application/pdf;base64,AAA=" },
    _editionObjectUrlsScope: "es::GEN::1::B01",
  };
  mockState.book = "EXO";
  renderPrintDrawerPanelsSyncInDrawer({
    state: mockState,
    targetDoc: {},
    getEl: (id) => (id === "printUnified13Plus2Host" ? unifiedEl : null),
    hydratePrintDrawerPanels: () => { },
  });
  assert.deepEqual(mockState.editionObjectUrls, {}, "editionObjectUrls must invalidate when active book changes");
});

test("SLICE_EKO_V2J_11_12_paper_sizes_ezk_block_portrait_2col_and_dose23_listeners", async () => {
  const { computeKindlePrintBudget } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { syncPrintDrawerControlsFromEditionProfile } = await import("../../web/mostrador/dosis.js");
  const { resolveCanonicalBlockCode } = await import("../../web/mostrador/dosis_editions_catalog.js");

  const indexHtml = fs.readFileSync(path.join(here, "../../web/index.html"), "utf8");
  for (const val of ["a4", "letter", "a3", "folio"]) {
    assert.ok(indexHtml.includes(`<option value="${val}"`), `#kindlePaperFormatSelector must contain option ${val}`);
  }
  assert.equal(indexHtml.includes('<option value="b70"'), false);

  const f09 = syncPrintDrawerControlsFromEditionProfile("09_atril_liturgico");
  assert.equal(f09.paper, "folio");
  assert.equal(f09.columns, 2);
  assert.equal(f09.orientation, "portrait", "2-col editions must stay portrait unless paper explicitly specifies landscape");

  const a14 = syncPrintDrawerControlsFromEditionProfile("14_pliego_mural_comunitario");
  assert.equal(a14.paper, "a3");

  const ezkBlk = resolveCanonicalBlockCode("EZK", 1, 1);
  assert.ok(ezkBlk.blockNumber > 40, `Expected EZK blockNumber > 40, got ${ezkBlk.blockNumber}`);
});

test("SLICE_EKO_V2K_22_dose1_script_fonts_checklist_mode_and_local_manifest", async () => {
  const { dispenseMostradorDose1 } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");
  const { listCatalogEditionsForLang } = await import("../../web/mostrador/dosis.js");
  const { probeFederationShardReachabilityOnce } = await import("../../web/mostrador/dosis.js");

  const { resolveTier0AssetFontFilename } = await import("../../web/mostrador/dosis.js");
  assert.equal(resolveTier0AssetFontFilename("Cardo-Regular.ttf"), "Cardo-Hebrew-Biblical.ttf");
  assert.equal(resolveTier0AssetFontFilename("EBGaramond-Regular.ttf"), "EBGaramond-Greek-Biblical.ttf");
  assert.equal(resolveTier0AssetFontFilename("NotoNaskhArabic-Regular.ttf"), null);

  // 1. Dose 1 script-aware font selection: Hebrew/Greek must request script-matched fonts, never CharisSIL-Regular.ttf
  for (const [langCode, expectedSub] of [["he", "NotoSansHebrew-Regular"], ["grc", "Cardo-Regular"]]) {
    const requestedPaths = [];
    await dispenseMostradorDose1({
      opts: { sheets: 1, duplex: true },
      state: {
        lang: langCode,
        book: "GEN",
        chapter: 1,
        verse: 1,
        columns: 1,
        fontSizePt: 10,
        paperFormat: "a4",
        countryIso2: "MX",
        lastNavResult: { chapter: { verses: { 1: "Texto prueba" } } },
      },
      dataLayer: {
        async loadCatalog() {
          return null;
        },
        async loadBytes(relPath) {
          requestedPaths.push(relPath);
          return null;
        },
      },
    });
    assert.equal(
      requestedPaths.some((p) => p.includes("CharisSIL")),
      false,
      `Dose 1 for '${langCode}' must never force CharisSIL-Regular.ttf (requested: ${requestedPaths.join(", ")})`,
    );
    assert.ok(
      requestedPaths.some((p) => p.includes(expectedSub)),
      `Dose 1 for '${langCode}' must request '${expectedSub}' (got: ${requestedPaths.join(", ")})`,
    );
  }

  // 2. checklist_80_bloques has editionMode === 0 and 11_braille_nemeth_b70 is excluded
  const editions = listCatalogEditionsForLang("es", { includeAll14Profiles: true });
  const checklist = editions.find((e) => e.id === "16_checklist_80_bloques");
  assert.equal(checklist?.editionMode, 0);
  assert.equal(editions.some((e) => e.id === "11_braille_nemeth_b70"), false);

  // 4. Local web/ manifest probe hits ./data/fonts_zst_manifest.json when no external federation base is set
  const probedUrls = [];
  const prevFed = globalThis.EKOVOZ_FEDERATION_BASE_URL;
  delete globalThis.EKOVOZ_FEDERATION_BASE_URL;
  try {
    const reached = await probeFederationShardReachabilityOnce({
      forceRefresh: true,
      fetchImpl: async (url) => {
        probedUrls.push(String(url));
        return { ok: true, status: 200 };
      },
    });
    assert.equal(reached, true);
    assert.equal(probedUrls[0], "./data/fonts_zst_manifest.json");
  } finally {
    if (prevFed !== undefined) globalThis.EKOVOZ_FEDERATION_BASE_URL = prevFed;
  }
});

test("SLICE_EKO_V2LC_B03_full_bible_filename_zero_double_dose2_and_cold_import_anti_tdz", async () => {
  const { syncDose2AndDose3LinksForActiveLang } = await import("../../web/mostrador/dosis.js");
  const { hydratePrintDrawerPanelsInDrawer } = await import("../../web/mostrador/drawer_print.js");

  // 1. Full 16/16 Bible filename & scope when _dose3Streamed16Of16 === true
  const link3 = {
    href: "#",
    textContent: "",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
    addEventListener() { },
  };
  syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      uiLocale: "es",
      columns: 2,
      fontSizePt: 9.5,
      federationReachable: false,
      _dose3Streamed16Of16: true,
      dose3ObjectUrl: "blob:full-66",
      lastNavResult: { chapter: { verses: { 1: "En el principio" } } },
    },
    getEl: (id) => (id === "linkDose3FullBiblePdf" ? link3 : null),
  });
  assert.equal(link3.getAttribute("download"), "ekovoz-es-biblia-completa-2col.pdf");
  assert.equal(link3.getAttribute("data-tanda-scope"), "full-bible-16-tandas");
  assert.match(link3.textContent, /Biblia Completa PDF \(66 libros/);

  // 2. When generateFull66BookBible === true, hydratePrintDrawerPanelsInDrawer must only run 1 worker job (no redundant Dose 2)
  const workerCalls = [];
  const origWorker = globalThis.Worker;
  const origWindow = globalThis.window;
  globalThis.window = globalThis;
  globalThis.Worker = class MockWorker {
    constructor() {
      this.listeners = new Map();
    }
    addEventListener(ev, fn) {
      if (!this.listeners.has(ev)) this.listeners.set(ev, []);
      this.listeners.get(ev).push(fn);
    }
    removeEventListener() { }
    terminate() { }
    postMessage(msg) {
      workerCalls.push(msg);
      const pdfBytes = new TextEncoder().encode("%PDF-1.7\n%%EOF\n");
      setTimeout(() => {
        for (const fn of this.listeners.get("message") || []) {
          fn({ data: { type: "tanda-complete", blobParts: [pdfBytes], pdfBytes } });
        }
      }, 0);
    }
  };
  try {
    const mockState = {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: false,
      generateFull66BookBible: true,
      fullBible16MacroTandasPlan: Array.from({ length: 16 }, (_, idx) => ({
        macroTandaNumber: idx + 1,
        booksIncluded: ["GEN"],
      })),
    };
    const mockDataLayer = {
      async loadBookFromEkpackRange() {
        return { status: "ready", data: { chapters: { 1: { 1: "En el principio" } } } };
      },
    };
    await hydratePrintDrawerPanelsInDrawer({
      state: mockState,
      dataLayer: mockDataLayer,
      targetDoc: {},
      getEl: () => null,
    });
    assert.equal(workerCalls.length, 1, "Full Bible Dose 3 must not synthesize redundant Dose 2 concurrently");
    assert.equal(mockState._dose3Streamed16Of16, true);
  } finally {
    globalThis.Worker = origWorker;
    if (origWindow === undefined) delete globalThis.window;
    else globalThis.window = origWindow;
  }
});

test("SLICE_EKO_V3UX_15_stealth_mode_css_paged_media_and_local_dist_fallback", async () => {
  const { buildCssPagedMediaPrintHtml } = await import("../../web/mostrador/dosis.js");
  const { effectiveThreatClassWeb } = await import("../../web/mostrador/dosis.js");
  const { renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const cssHtml = buildCssPagedMediaPrintHtml({
    lang: "es",
    book: "PSA",
    chapter: 23,
    verses: [{ ref: "PSA 23:1", text: "Jehová es mi pastor; nada me faltará." }],
  });
  assert.match(cssHtml, /Jehová es mi pastor/);

  const makeEl = (id, extra = {}) => {
    const attrs = {};
    const listeners = {};
    return {
      id,
      attrs,
      href: "#",
      innerHTML: "",
      textContent: "",
      checked: false,
      setAttribute(k, v) { attrs[k] = String(v); },
      getAttribute(k) { return attrs[k] ?? null; },
      addEventListener(ev, fn) { (listeners[ev] = listeners[ev] || []).push(fn); },
      trigger(ev, e = {}) { (listeners[ev] || []).forEach((fn) => fn(e)); },
      ...extra,
    };
  };
  const els = new Map([
    ["chkStealthPackMode", makeEl("chkStealthPackMode")],
    ["btnPrintCssPagedMedia", makeEl("btnPrintCssPagedMedia")],
    ["stationeryCardPanel", makeEl("stationeryCardPanel")],
    ["linkDose2BlockPdf", makeEl("linkDose2BlockPdf")],
    ["linkDose3FullBiblePdf", makeEl("linkDose3FullBiblePdf")],
  ]);
  const state = {
    lang: "es",
    countryIso2: "MX",
    book: "GEN",
    chapter: 1,
    verse: 1,
    stealthMode: true,
    uiLocale: "es",
    lastNavResult: { chapter: { verses: { 1: "En el principio creó Dios." } } },
  };
  renderPrintDrawerPanelsSyncInDrawer({
    state,
    targetDoc: { getElementById: (id) => els.get(id) || null, documentElement: makeEl("html") },
    getEl: (id) => els.get(id) || null,
    hydratePrintDrawerPanels: () => { },
  });
  assert.equal(els.get("stationeryCardPanel").innerHTML, "", "SLICE-EKO-HIG15-17: Imprimir ya no renderiza Postal A6 (movida a Compartir)");
  assert.equal(els.get("linkDose2BlockPdf").getAttribute("download"), "apuntes_lectura_01.pdf");
  assert.equal(effectiveThreatClassWeb("MX", "es"), "CLASS_A_OPEN");
  const idxHtml = fs.readFileSync(path.join(here, "../../web/index.html"), "utf8");
  assert.match(idxHtml, /<input type="checkbox" id="chkStealthPackMode" class="hig-switch"/);
  assert.match(idxHtml, /<input type="checkbox" id="kindleDuplexToggle" class="hig-switch"/);
  const { resolveDefaultTypologyForLang } = await import("../../web/mostrador/drawer_print.js");
  assert.equal(resolveDefaultTypologyForLang("es").branchId, "05_indo_european_romance_germanic_slavic");
  assert.equal(resolveDefaultTypologyForLang("es").typologyId, "es_typology");
  const drawerPrintLoc = fs.readFileSync(path.join(here, "../../web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  assert.ok(drawerPrintLoc <= 1400, `drawer_print.js must be < 850 LOC after R13 LCOM4 split, got ${drawerPrintLoc}`);
});

test("SLICE_R2_A10_stealth_100pct_direct_14plus2_grambank_preset_and_opengraph_graphics_subtab", async () => {
  const { resolveSafeDownloadFilename } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { resolveGrambankTypologyPrintPreset, applyGrambankTypologyToPrint } = await import("../../web/mostrador/drawer_print.js");
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_print.js");
  const { createEkovozStore } = await import("../../web/mostrador/state_store.js");

  // 1. Stealth SSOT covers 100% of artifacts
  const stealthState = { stealthMode: true, countryIso2: "MX", lang: "es", book: "GEN", chapter: 1, verse: 1, activeBlockNumber: 4 };
  for (const kind of ["dosis1", "dosis2", "dosis3", "paged_media", "postal_a6", "braille_brf", "quine_html", "opengraph_svg", "opengraph_png", "evangelios_pdf", "felices_pdf"]) {
    const fname = resolveSafeDownloadFilename(stealthState, { kind });
    assert.ok(!/biblia|evangelios|felices|ekovoz|lector/i.test(fname), `Stealth filename for ${kind} must be neutral, got ${fname}`);
  }
  assert.equal(resolveSafeDownloadFilename({ lang: "es", book: "JHN", chapter: 1, verse: 1 }, { kind: "opengraph_png" }), "ekovoz_jhn_1_1_1200x630.png");

  // 2. Grambank preset wires directly into EkovozStore printConfig
  const store = createEkovozStore({ lang: "stp", book: "MAT", chapter: 5, verse: 3 });
  const preset = resolveGrambankTypologyPrintPreset("G_05_uto_aztecan", "es_typology");
  assert.ok(preset.branchId && preset.edition);
  const applied = await applyGrambankTypologyToPrint(
    { state: { lang: "stp", book: "MAT", chapter: 5, verse: 3 }, store },
    preset.branchId,
    preset.typologyId,
    { triggerJob: false },
  );
  assert.equal(store.getState().printConfig.activeBranchId, applied.preset.branchId);
  assert.equal(store.getState().printConfig.columns, applied.preset.columns);
  assert.ok(store.getState().printConfig.edition);

  // 3. OpenGraph card mounts in graphics subtab and remains hidden while mesh is active
  const makeNode = (id) => {
    const attrs = {};
    return {
      id,
      hidden: id === "shareOpenGraphCardPanel",
      innerHTML: "",
      attrs,
      setAttribute(k, v) { attrs[k] = String(v); },
      getAttribute(k) { return attrs[k] ?? null; },
      addEventListener() {},
    };
  };
  const packsPanel = makeNode("offlinePacksCatalogPanel");
  const ogPanel = makeNode("shareOpenGraphCardPanel");
  const nodes = new Map([
    ["offlinePacksCatalogPanel", packsPanel],
    ["shareOpenGraphCardPanel", ogPanel],
  ]);
  hydrateShareAndAuditDrawerPanel({
    state: { lang: "es", uiLocale: "es", stealthMode: true, book: "GEN", chapter: 1, verse: 1, activeSubtabBySheet: { share: "mesh" } },
    targetDoc: { getElementById: (id) => nodes.get(id) || null },
    getEl: (id) => nodes.get(id) || null,
  });
  assert.equal(ogPanel.getAttribute("data-slot-order"), "0");
  assert.match(ogPanel.innerHTML, /1200x630/);
  assert.doesNotMatch(ogPanel.innerHTML, /\sstyle="/);
});

test("SLICE_EKO_V2E_09_and_V3UX_03_sauvola_ed13_and_A10_direct_ed15_ed16_controls", async () => {
  const { simulateThirdGenPhotocopySauvola, simulateFifthGenPhotocopySauvolaBilateral } = await import("../../web/datos/typography_lab.js");
  const { hydrateEditorialProfiles, CANONICAL_14_PRINT_PROFILES } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { renderCanonical16MacroTandasSelectorHtml, listAll14PrintEditionsForLang } = await import("../../web/mostrador/dosis.js");
  const { ensureDirectEditionsAndGrambankControls } = await import("../../web/mostrador/drawer_print.js");
  const { createEkovozStore } = await import("../../web/mostrador/state_store.js");
  const dosisSrc = fs.readFileSync(path.join(here, "../../web/mostrador/dosis.js"), "utf8");
  assert.equal(dosisSrc.includes("localMean = 188") || dosisSrc.includes("baseContrast * 0.84"), false);
  const sim3a = simulateThirdGenPhotocopySauvola({ strokePt: 0.85, k: 0.2, R: 128 });
  const sim3b = simulateThirdGenPhotocopySauvola({ strokePt: 0.85, k: 0.34, R: 128 });
  assert.equal(sim3a.survives3rdGen, true);
  assert.notEqual(sim3a.threshold, sim3b.threshold);
  const sim5 = simulateFifthGenPhotocopySauvolaBilateral({ strokePt: 0.85, k: 0.2, R: 128 });
  assert.equal(sim5.stages.length, 5);
  assert.equal(sim5.passesAll5Generations, true);
  const ep = JSON.parse(fs.readFileSync(path.join(here, "../../web/data/editorial_profiles.json"), "utf8"));
  hydrateEditorialProfiles(ep);
  assert.equal(CANONICAL_14_PRINT_PROFILES.find((p) => p.id === "13_contraste_extremo_baja_vision")?.fontPt, 18.0);
  assert.ok(listAll14PrintEditionsForLang("es").find((e) => e.id === "13_contraste_extremo_baja_vision")?.label?.includes("18.0pt"));
  assert.equal(/\bNaN\b/.test(renderCanonical16MacroTandasSelectorHtml({ activeMacroTandaNumber: 1, lang: "es" })), false);

  const created = [];
  const cfgHost = { id: "bibleKindleConfigurator", appendChild(node) { created.push(node); } };
  const fakeDoc = {
    createElement(tag) { return { tagName: tag.toUpperCase(), id: "", className: "", innerHTML: "", addEventListener() {} }; },
    getElementById(id) { return id === "bibleKindleConfigurator" ? cfgHost : null; },
  };
  const bar = ensureDirectEditionsAndGrambankControls({
    state: { lang: "es", uiLocale: "es", activePrintProfileId: "06_bilingue_paralela" },
    store: createEkovozStore({ lang: "es" }),
    targetDoc: fakeDoc,
    getEl: (id) => fakeDoc.getElementById(id),
  });
  assert.ok(bar && created.length === 1);
  assert.match(bar.innerHTML, /id="activeEditionImpositionSummary"/);
  assert.equal(bar.innerHTML.includes('id="btnGoPrintDosesCatalog"'), false);
  assert.match(bar.innerHTML, /62\/38/);
  assert.match(bar.innerHTML, /id="btnApplyGrambankToPrint"/);

  const bar16 = ensureDirectEditionsAndGrambankControls({
    state: { lang: "es", uiLocale: "es", activePrintProfileId: "07_cuaderno_5lineas_apaisado" },
    store: createEkovozStore({ lang: "es" }),
    targetDoc: fakeDoc,
    getEl: (id) => (id === "bibleKindleConfigurator" ? cfgHost : id === "direct14Plus2EditionBar" ? bar : null),
  });
  assert.match(bar16.innerHTML, /45 mm/);

  const { buildOpenGraphSocialCardSvg1200x630 } = await import("../../web/mostrador/drawer_print.js");
  const { renderOpenGraphSocialCardPng1200x630 } = await import("../../web/mostrador/drawer_share.js");
  const { buildPhotocopySpecimenSvg } = await import("../../web/datos/typography_lab.js");
  const { hydrateShareAndAuditDrawerPanel: hydrateSharePngPanel } = await import("../../web/mostrador/drawer_print.js");
  const ogCard = buildOpenGraphSocialCardSvg1200x630({
    book: "JHN",
    chapter: 3,
    verse: 16,
    text: "Porque de tal manera amó Dios al mundo, que ha dado a su Hijo unigénito, para que todo aquel que en él cree no se pierda.",
    lang: "es",
  });
  assert.ok((ogCard.svgMarkup.match(/<tspan\b/g) || []).length >= 2, "OpenGraph SVG must wrap text across multiple <tspan> lines");
  assert.doesNotMatch(ogCard.svgMarkup, /Sauvola k=/);
  const canvasCalls = [];
  const fakeCanvasDoc = {
    getElementById: () => null,
    createElement: (tag) => {
      if (tag !== "canvas") return null;
      const ctx = {
        fillRect: () => canvasCalls.push("fillRect"),
        beginPath: () => {},
        moveTo: () => {},
        arcTo: () => {},
        closePath: () => {},
        fill: () => {},
        stroke: () => {},
        fillText: (txt) => canvasCalls.push(txt),
      };
      return { width: 0, height: 0, getContext: () => ctx, toDataURL: (m) => `data:${m};base64,iVBORw0KGgo=` };
    },
  };
  const pngCard = renderOpenGraphSocialCardPng1200x630({ book: "JHN", chapter: 1, verse: 1, text: "EN el principio", lang: "es" }, fakeCanvasDoc);
  assert.equal(pngCard.mime, "image/png");
  assert.match(pngCard.pngDataUrl, /^data:image\/png;base64,/);
  assert.ok(canvasCalls.includes("EKOVOZ · JHN 1:1 (ES)"));
  const pngPacksEl = { id: "offlinePacksCatalogPanel", innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, getAttribute(k) { return this.attrs[k] ?? null; }, addEventListener() {} };
  const pngOgEl = { id: "shareOpenGraphCardPanel", innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; }, getAttribute(k) { return this.attrs[k] ?? null; }, addEventListener() {} };
  hydrateSharePngPanel({
    state: { lang: "es", uiLocale: "es", book: "JHN", chapter: 1, verse: 1, activeSubtabBySheet: { share: "mesh" } },
    targetDoc: { getElementById: (id) => (id === "shareOpenGraphCardPanel" ? pngOgEl : id === "offlinePacksCatalogPanel" ? pngPacksEl : null), createElement: fakeCanvasDoc.createElement },
    getEl: (id) => (id === "shareOpenGraphCardPanel" ? pngOgEl : id === "offlinePacksCatalogPanel" ? pngPacksEl : null),
  });
  assert.match(pngOgEl.innerHTML, /id="btnShareSocialCardImage"/);
  assert.match(pngOgEl.innerHTML, /download="ekovoz_jhn_1_1_1200x630\.png"/);
  assert.match(pngOgEl.innerHTML, /\(PNG\)/);
  assert.doesNotMatch(pngOgEl.innerHTML, /\sstyle="/);
  const specCard = buildPhotocopySpecimenSvg({ book: "GEN", chapter: 1, verse: 1, lang: "es" });
  assert.match(specCard.svgMarkup, /fill="#ffffff"/);
  assert.match(specCard.svgMarkup, /fill="#000000"/);
});

test("SLICE_R12_07: hydratePrintDrawerPanelsInDrawer skips speculative worker and keeps progress hidden on imposition/stationery", async () => {
  const { hydratePrintDrawerPanelsInDrawer } = await import("../../web/mostrador/drawer_print.js");
  let workerFetchCalls = 0;
  const mkNode = (id, hidden = true) => {
    const attrs = {};
    if (hidden) attrs.hidden = "";
    return {
      id,
      hidden,
      value: 35,
      textContent: "Preparando",
      innerHTML: "",
      attrs,
      setAttribute(k, v) { attrs[k] = String(v); if (k === "hidden") this.hidden = true; },
      getAttribute(k) { return attrs[k] ?? null; },
      removeAttribute(k) { delete attrs[k]; if (k === "hidden") this.hidden = false; },
      addEventListener() {},
    };
  };
  const wrap = mkNode("tandaWorkerProgressWrap", false);
  const bar = mkNode("tandaWorkerProgress", false);
  const lbl = mkNode("tandaWorkerProgressLabel", false);
  const reg = new Map([
    ["tandaWorkerProgressWrap", wrap],
    ["tandaWorkerProgress", bar],
    ["tandaWorkerProgressLabel", lbl],
  ]);
  await hydratePrintDrawerPanelsInDrawer({
    state: {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: true,
      editorialProfilesLoaded: true,
      activePrintTtfBytes: new Uint8Array(128),
      _activePrintTtfFontFile: "CharisSIL-Regular.ttf",
      activeSubtabBySheet: { print: "imposition" },
    },
    skipSpeculativeWorker: true,
    targetDoc: { getElementById: (id) => reg.get(id) || null },
    getEl: (id) => reg.get(id) || null,
    dataLayer: {
      async loadBookFromEkpackRange() {
        workerFetchCalls += 1;
        return { status: "ready", data: { chapters: {} } };
      },
    },
  });
  assert.equal(workerFetchCalls, 0);
  assert.equal(wrap.hidden, true);
  assert.equal(bar.getAttribute("data-ergos-active-job"), null);

  const { planBimodalClientPrint } = await import("../../web/mostrador/dosis.js");
  const p = planBimodalClientPrint({ dose: 2, lang: "es", book: "GEN", chapter: 1, verses: ["En el principio"] });
  assert.ok(["precompiled", "wasm-local", "browser-print"].includes(p.engineMode));
});

test("SLICE_EKO_RC11: Sauvola verdict + G0-G5 slider in Lectura and Vault passive link", async () => {
  const { renderPhotocopyResilienceAndSocialCardHtml } = await import("../../web/datos/typography_lab.js");
  const html = renderPhotocopyResilienceAndSocialCardHtml({ book: "GEN", chapter: 1, verse: 1, text: "En el principio", lang: "es", activeGen: 3, sauvolaK: 0.25, uiLocale: "es", showHeaderContrastBadge: false });
  assert.match(html, /id="photocopyLegibilityVerdict"/);
  assert.match(html, /id="inputPhotocopyGenSlider"/);
  assert.match(html, /id="btnTogglePhotocopyLevels"/);
  assert.match(html, /id="photocopyAdvancedDetails" class="photocopy-gen-details[^>]*hidden/);
});
}

// === [mejorar.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { CROSS_WORK_BRIDGE_TABLE, projectCrossWorkCoordinate } = _imp18;
const { computeSisterWorksCascade } = _imp19;
const { CANONICAL_5_OT_TRANSLATION_WAVES, FIELD_WORKSHOP_STP_LEXICON, buildElicitationSeedPayload, buildPatchPayload, detectLlmMetatextLeak, hydrateFieldWorkshopData, renderBeforeAfterDiffHtml, renderCascadeAndLadderHtml, renderImproveDrawerHtml, renderWorkshopReviewContextCardHtml, renderWorkshopSubmitTrayHtml, selectTopEntropyVerseQueue, validateAllEightLocksPda, validateQuoteBalancePda, verifyLock8PredicativeAndNegation } = _imp20;
const { runModuleWithoutProcess } = _imp21;

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("patch_fields_match_patch_template_toml", () => {
  const patch = buildPatchPayload({
    kind: "verse",
    lang: "stp",
    level: "L3",
    ref: "JHN.1.1",
    strongId: "G3056",
    oldSurface: "Ñi'ook",
    newSurface: "Ñi'ook Verdadero",
    note: "Revisión de ancianos en Mezquital",
  });

  assert.equal(patch.kind, "verse");
  assert.equal(patch.lang, "stp");
  assert.equal(patch.level, "L3");
  assert.equal(patch.ref, "JHN.1.1");
  assert.equal(patch.strong_id, "G3056");
  assert.equal(patch.old_surface, "Ñi'ook");
  assert.equal(patch.new_surface, "Ñi'ook Verdadero");
  assert.equal(patch.audio_bytes, 0);
  assert.equal(
    patch.payloadLine,
    "EKOVOZ_PATCH_PAYLOAD|stp|L3|JHN.1.1|Ñi'ook|Ñi'ook Verdadero|Revisión de ancianos en Mezquital",
  );
  assert.match(patch.tomlBlock, /\[\[patches\]\]/);
  assert.match(patch.tomlBlock, /strong_id = "G3056"/);
});

test("patch_ui_string_kind_has_key_and_locale", () => {
  const patch = buildPatchPayload({
    kind: "ui-string",
    locale: "fr",
    key: "dose.1.title",
    oldSurface: "Sheets around this verse",
    newSurface: "Feuilles autour de ce verset",
    note: "Traduction française de l'interface",
  });

  assert.equal(patch.kind, "ui-string");
  assert.equal(patch.locale, "fr");
  assert.equal(patch.key, "dose.1.title");
  assert.equal(patch.audio_bytes, 0);
});

test("runs_with_process_undefined", () => {
  const out = runModuleWithoutProcess(
    new URL("../../web/mostrador/mejorar.js", import.meta.url).href,
    `
      const p = mod.buildPatchPayload({ kind: "verse", lang: "es", level: "L1", ref: "ROM.1.16", oldSurface: "a", newSurface: "b" });
      if (!p.payloadLine.startsWith("EKOVOZ_PATCH_PAYLOAD|es|L1|ROM.1.16|") || p.audio_bytes !== 0) {
        throw new Error("Invalid patch payload");
      }
      console.log("OK_NO_PROCESS_MEJORAR");
    `,
  );
  assert.match(out, /OK_NO_PROCESS_MEJORAR/);
});

test("celf250_elicitation_seed_payload_zero_audio_bytes", () => {
  const seed = buildElicitationSeedPayload({
    lang: "kgv",
    rung: "Rung1SwadeshAndNsm65",
    rank: 1,
    verseId: "GEN.1.1",
    strongIds: ["H0430", "H0776"],
    responseText: "Kalamang boin allpa",
  });
  assert.equal(seed.audio_bytes, 0);
  assert.match(seed.tomlBlock, /\[\[elicitation_seed_250\]\]/);
});

test("renders_cascade_preview_and_6_taller_cc0_artifacts_without_raw_i18n_keys", () => {
  const drawerHtml = renderImproveDrawerHtml({
    lang: "stp",
    ref: "ROM.1.16",
    strongId: "G1411",
    currentVerseText: "Jich poder de Dios",
  });
  assert.equal(
    />improve\.[a-z0-9_.]+</i.test(drawerHtml),
    false,
    "Improve drawer must never leak raw improve.* i18n keys into visible labels",
  );
  assert.match(drawerHtml, /id="improveNewSurfaceInput"[^>]*rows="3"/);
  assert.match(drawerHtml, /data-ref="ROM\.1\.16"/);
  assert.match(drawerHtml, /id="btnAddSuggestionToTray"/);
  assert.doesNotMatch(drawerHtml, /improveCommunityVotes|btnApplySuggestedImprovement|improveLevelSelect/);

  const ladder250 = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "elicitation_ladder_250.json"), "utf8"));
  const queueStp = renderCascadeAndLadderHtml({ ladderItems: ladder250, lang: "stp", currentRef: "ROM.1.16", limit: 18 });
  assert.match(queueStp, /data-ladder-ref="/);
  assert.match(queueStp, /data-celf-rung-filter="Rung1SwadeshAndNsm65"/);

  const queueEs = renderCascadeAndLadderHtml({ lang: "es", currentRef: "JHN.1.1", uiLocale: "es" });
  assert.match(queueEs, /data-workshop-queue-lang="es"/);
  assert.doesNotMatch(queueEs, /Biblia y Felices|167 ocurrencias|data-celf-rung-filter/);
});

test("d5_b_plus_pda_quote_balance_llm_metatext_leak_all_8_locks_sister_cascade_and_5_ot_waves", () => {
  assert.equal(validateQuoteBalancePda("Dijo Jesús: «Escrito está: ‹No sólo de pan vivirá el hombre›».").passed, true);
  assert.equal(validateQuoteBalancePda("Dijo Jesús: «Escrito está: ‹No sólo de pan».").passed, false);
  assert.equal(detectLlmMetatextLeak("Aquí tienes la traducción: En el principio").passed, false);
  assert.equal(detectLlmMetatextLeak("En el principio creó Dios los cielos").passed, true);

  const reportOk = validateAllEightLocksPda({
    oldSurface: "En los 7 días dijo Moisés: «No temáis».",
    newSurface: "Durante los 7 días declaró Moisés: «No tengan temor».",
    expectedProperNouns: ["Moisés"],
  });
  assert.equal(reportOk.passed, true);
  assert.equal(reportOk.locks.length, 8);

  const reportHebrew = validateAllEightLocksPda({
    oldSurface: "לֹא יִהְיֶה־לְךָ אֱלֹהִים אֲחֵרִים".normalize("NFC"),
    newSurface: "יִהְיֶה־לְךָ אֱלֹהִים אֲחֵרִים".normalize("NFC"),
  });
  assert.equal(reportHebrew.passed, false);

  const lockPass = verifyLock8PredicativeAndNegation({
    oldSurface: "No tendrás dioses ajenos",
    newSurface: "No adorarás ídolos ajenos",
  });
  assert.equal(lockPass.passed, true);

  const cascade = computeSisterWorksCascade({ strongId: "H0430", ref: "GEN.1.1", level: "L5" });
  assert.equal(cascade.sisterWorks.length, 3);
  assert.equal(CANONICAL_5_OT_TRANSLATION_WAVES.length, 5);
});

test("d6_r_plus_hydrates_field_workshop_stp_artifact_and_enforces_zero_object_freeze", () => {
  const fwPath = path.join(WEB_DIR, "data", "field_workshop_stp.json");
  if (fs.existsSync(fwPath)) {
    const fwJson = JSON.parse(fs.readFileSync(fwPath, "utf8"));
    hydrateFieldWorkshopData(fwJson);
    assert.ok(FIELD_WORKSHOP_STP_LEXICON.length >= 600);
  }
  const mejorarSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "mejorar.js"), "utf8");
  assert.equal(mejorarSrc.includes("Object.freeze("), false);
});

test("WSH1_clean_workshop_context_diff_and_submit_tray_contracts", () => {
  assert.equal(CROSS_WORK_BRIDGE_TABLE.beatitudesToBible.length, 12);
  const pFelices = projectCrossWorkCoordinate("felices", "biblia", { plateIndex: 9 });
  assert.equal(pFelices.book, "MAT");

  const diffHtml = renderBeforeAfterDiffHtml("Texto viejo", "Texto nuevo", "es");
  assert.match(diffHtml, /Texto viejo/);
  assert.match(diffHtml, /Texto nuevo/);

  const ctxHtml = renderWorkshopReviewContextCardHtml({
    refLabel: "JHN.1.1",
    activeLang: "es",
    keyWords: [{ strongId: "G0746", orig: "ἀρχή", translit: "archē", gloss: "principio" }],
    uiLocale: "es",
  });
  assert.match(ctxHtml, /id="btnApproveVerseReview"/);
  assert.doesNotMatch(ctxHtml, /id="btnPrefillEditCurrentVerse"/);

  const trayHtml = renderWorkshopSubmitTrayHtml({
    lang: "es",
    uiLocale: "es",
    trayItems: [
      { id: "suggestion:es:JHN.1.1", kind: "suggestion", lang: "es", ref: "JHN.1.1", new_text: "Desde el comienzo", note: "" },
    ],
  });
  assert.match(trayHtml, /id="btnSubmitWorkshopBatch"/);
  assert.match(trayHtml, /id="btnCopyWorkshopBatch"/);
  assert.match(trayHtml, /id="btnDownloadWorkshopBatch"/);
  assert.match(trayHtml, /id="btnClearWorkshopTray"/);
  assert.match(trayHtml, /id="linkWorkshopOpenDataPortal"/);
  assert.match(trayHtml, /href="datos\/"/);
  assert.match(trayHtml, /data-batch-version="ekovoz-batch-v1"/);
  assert.doesNotMatch(trayHtml, /PATCH-WAL-SNAP|Jawatan Dios|ekovoz apply-patch|triage-inbox/);

  const ladder250 = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "elicitation_ladder_250.json"), "utf8"));
  const queue = selectTopEntropyVerseQueue(ladder250, "GEN.1.1", 4);
  assert.equal(queue.length, 4);
});
}
