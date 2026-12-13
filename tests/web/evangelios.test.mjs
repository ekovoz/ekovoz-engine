import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import {
  MASORETIC_AND_GOSPEL_PERICOPE_MAP,
  FELICES_28_PLATES_MAP,
  hydratePericopesAndGlosses,
  resolveFelicesPlate,
  renderChapterPericopesRibbonHtml,
  renderFelicesSocraticWonderCardHtml,
  stripEditorialPericopePrefix,
  resolveCanonicalPericopeMarker,
} from "../../web/mostrador/evangelios.js";
import { expandPlanEncounter, filterEncountersByPace } from "../../web/mostrador/evangelios_v2_core.js";
import { mountEvangeliosV2Stage } from "../../web/mostrador/evangelios_v2_stage.js";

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
  const { projectCrossWorkCoordinate } = await import("../../web/mostrador/cross_work_bridge.js");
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
  const { resolveSafeDownloadFilename } = await import("../../web/mostrador/stealth_filename.js");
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
  const viewportDoseSrc = fs.readFileSync(path.join(webDir, "mostrador", "mostrador_viewport_dose1.js"), "utf8");
  assert.doesNotMatch(viewportDoseSrc, /Pausa mayor|Petuhah|Setumah/);
  assert.match(viewportDoseSrc, /pericopesRibbon\.hidden\s*=\s*true;/);
});
