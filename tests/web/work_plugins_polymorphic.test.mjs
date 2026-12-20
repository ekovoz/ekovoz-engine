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

// === [mejorar.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { CROSS_WORK_BRIDGE_TABLE, projectCrossWorkCoordinate } = _imp18;
const { computeSisterWorksCascade } = _imp19;
const { CANONICAL_5_OT_TRANSLATION_WAVES, FIELD_WORKSHOP_STP_LEXICON, buildElicitationSeedPayload, buildPatchPayload, detectLlmMetatextLeak, hydrateFieldWorkshopData, renderBeforeAfterDiffHtml, renderImproveDrawerHtml, renderWorkshopReviewContextCardHtml, renderWorkshopSubmitTrayHtml, selectTopEntropyVerseQueue, validateAllEightLocksPda, validateQuoteBalancePda, verifyLock8PredicativeAndNegation } = _imp20;
const { renderCascadeAndLadderHtml } = await import("../../web/datos/validator_and_census_lab.js");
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

