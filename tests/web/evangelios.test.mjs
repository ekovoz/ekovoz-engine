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
  renderEvangeliosPlateActionsHtml,
} from "../../web/mostrador/evangelios.js";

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

  const actionsHtml = renderEvangeliosPlateActionsHtml({ weekId: "s01", passageRef: "JHN.1.1", lang: "stp" });
  assert.match(actionsHtml, /data-lang="stp"/);
});


test("D4_R44_all_52_weeks_resolve_real_macro_threads_from_keyed_object_artifact", async () => {
  const { resolveEvangeliosMacroThreadAndEcho } = await import("../../web/mostrador/evangelios.js");
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  const artifact = JSON.parse(fs.readFileSync(path.join(webDir, "data", "pericopes_and_glosses.json"), "utf8"));
  const source = artifact.evangelios_macro_threads;
  assert.equal(Array.isArray(source), false, "el artefacto real publica un objeto indexado s01..s52");
  assert.equal(Object.keys(source).length, 52);
  hydratePericopesAndGlosses(artifact);
  const seen = new Set();
  for (let w = 1; w <= 52; w++) {
    const key = `s${String(w).padStart(2, "0")}`;
    const meta = resolveEvangeliosMacroThreadAndEcho(key);
    const expected = source[key];
    assert.equal(meta.weekNumber, w, `${key}: weekNumber`);
    assert.ok(meta.macroThread.includes(String(expected.macroThread).split("—")[0].trim().slice(0, 20)), `${key}: hilo real`);
    assert.ok(!/^Hilo \d+ · Hilo /.test(meta.macroThread), `${key}: prefijo de hilo duplicado`);
    assert.ok(Array.isArray(meta.pericopeBlocks) && meta.pericopeBlocks.length >= 1, `${key}: perícopas`);
    assert.match(meta.anchorOsis, /^[1-3]?[A-Z]{2,3}\.\d+\.\d+$/, `${key}: anchorOsis canónico`);
    seen.add(meta.anchorOsis + "|" + meta.macroThread);
  }
  assert.ok(seen.size >= 40, `las 52 semanas deben ser distintas, hay ${seen.size}`);
  const html = renderEvangeliosPlateActionsHtml({ weekId: "s01", passageRef: "JHN 1:1", lang: "es", uiLocale: "es" });
  assert.ok(html.includes('id="evangeliosPericopeBlocksList"'));
  assert.ok(!html.includes("Camino mesiánico y cumplimiento"));
});

test("R45_SLICE_178_all_52_evangelios_plates_bijective_and_zero_raw_slugs", async () => {
  const { resolveEvangeliosMacroThreadAndEcho, formatHumanEvangeliosPlateTitle } = await import("../../web/mostrador/evangelios.js");
  const {
    resolveEvangeliosActiveSelection,
    buildEvangeliosWeekOptionsHtml,
    renderEvangeliosStageCardHtml,
  } = await import("../../web/mostrador/sister_works_controller.js");
  const { createDataLayer } = await import("../../web/mostrador/data_layer.js");

  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  const pgJson = JSON.parse(fs.readFileSync(path.join(webDir, "data", "pericopes_and_glosses.json"), "utf8"));
  hydratePericopesAndGlosses(pgJson);

  const layer = createDataLayer({
    source: {
      async getJson(rel) {
        return JSON.parse(fs.readFileSync(path.join(webDir, rel), "utf8"));
      },
      async getBytes(rel) {
        return new Uint8Array(fs.readFileSync(path.join(webDir, rel)));
      },
    },
  });
  const corpus = await layer.loadEvangeliosCorpus();
  assert.equal(corpus.total_plates, 52);
  assert.equal(corpus.canonical_gospel_verses_count, 3779);
  assert.equal(corpus.entries.length, 52);

  // Verify s01 (mc-01-redes, Mc 1:16-20) resolves to MRK 1:16, NOT JHN 1:1 / JHN 1:14
  const selS01 = resolveEvangeliosActiveSelection({ corpus, quarterFilter: "T1", weekId: "s01", fallbackLang: "es" });
  assert.deepEqual(selS01.coordinate, { book: "MRK", chapter: 1, verse: 16 });
  assert.equal(selS01.totalPlates, 52);
  assert.equal(selS01.canonicalGospelVersesCount, 3779);

  // Verify bijection across all 52 plates and zero raw slugs in visible text
  const seenAnchors = new Set();
  const optsHtml = buildEvangeliosWeekOptionsHtml(corpus.entries, "s01", "es", "en");
  const visibleOptionText = optsHtml.replace(/<[^>]+>/g, " ");
  assert.doesNotMatch(visibleOptionText, /\b(mc|mt|lc|jn)-\d{2}-[a-z0-9-]+\b/i);

  for (const entry of corpus.entries) {
    const bySlug = resolveEvangeliosMacroThreadAndEcho({ plateSlug: entry.plate_id, weekId: entry.id });
    assert.equal(bySlug.plateSlug, entry.plate_id);
    seenAnchors.add(`${entry.plate_id}:${bySlug.anchorOsis}`);
    const humanTitle = formatHumanEvangeliosPlateTitle(entry, "es", "en");
    assert.ok(humanTitle.length > 3);
    assert.doesNotMatch(humanTitle, /\b(mc|mt|lc|jn)-\d{2}-[a-z0-9-]+\b/i);
  }
  assert.equal(seenAnchors.size, 52);

  const cardHtml = renderEvangeliosStageCardHtml(corpus.entries[0], "es", "en", {
    totalPlates: corpus.total_plates,
    canonicalGospelVersesCount: corpus.canonical_gospel_verses_count,
  });
  const visibleCardText = cardHtml.replace(/<[^>]+>/g, " ");
  assert.doesNotMatch(visibleCardText, /\bmc-01-redes\b/i);
  assert.doesNotMatch(visibleCardText, /Habitar entre nosotros|EXO\.25\.8/);
  assert.doesNotMatch(cardHtml, /\bstyle="/i, "SLICE-R2-A11: renderEvangeliosStageCardHtml must have zero inline style attrs");
  assert.match(cardHtml, /data-total-plates="52"/);
  assert.match(cardHtml, /data-canonical-gospel-verses="3779"/);

  const s01EsCardHtml = renderEvangeliosStageCardHtml(corpus.entries[0], "es", "es", {
    totalPlates: corpus.total_plates,
    canonicalGospelVersesCount: corpus.canonical_gospel_verses_count,
  });
  const s01Title = formatHumanEvangeliosPlateTitle(corpus.entries[0], "es", "es");
  const titleHitsInCard = s01EsCardHtml.split(s01Title).length - 1;
  assert.equal(titleHitsInCard, 1, `SLICE-R3-04: el título «${s01Title}» debe aparecer 1 sola vez en la tarjeta activa (apareció ${titleHitsInCard})`);
  assert.doesNotMatch(visibleOptionText, /\bMRK 1:16-20\b/, "SLICE-R3-04: el selector semanal debe mostrar cita humana (Mark/Mc), no MRK");
  assert.ok(!JSON.stringify(pgJson).includes("Alba en Durango"), "SLICE-R3-02: pericopes_and_glosses.json no debe contener 'Alba en Durango' global");

  const actionsHtmlCheck = renderEvangeliosPlateActionsHtml({ weekId: "s01", passageRef: "MRK.1.16", lang: "es", uiLocale: "es" });
  assert.doesNotMatch(actionsHtmlCheck, /\bstyle="/i, "SLICE-R2-A11: renderEvangeliosPlateActionsHtml must have zero inline style attrs");
  const { resolveSafeDownloadFilename } = await import("../../web/mostrador/stealth_filename.js");
  const evName = resolveSafeDownloadFilename({ stealthMode: true }, { kind: "evangelios_pdf", lang: "es", weekId: "s01" });
  assert.ok(!/evangelios|biblia|gospel/i.test(evName), `Stealth filename for evangelios_pdf must neutralize markers: ${evName}`);

  const { synthesizeEvangeliosWeekPdfBytes } = await import("../../web/mostrador/sister_works_controller.js");
  const wasmPath = path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm");
  const fontPath = path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf");
  const pdfOut = await synthesizeEvangeliosWeekPdfBytes({
    weekId: "s01",
    entry: corpus.entries[0],
    activeEvLang: "es",
    uiLocale: "es",
    wasmBytes: new Uint8Array(fs.readFileSync(wasmPath)),
    fontBytes: new Uint8Array(fs.readFileSync(fontPath)),
  });
  assert.ok(pdfOut.pdfBytes instanceof Uint8Array && pdfOut.pdfBytes.byteLength > 200, "SLICE-R3-04: PDF Evangelios debe sintetizarse como Uint8Array");
  assert.equal(Buffer.from(pdfOut.pdfBytes.slice(0, 5)).toString("ascii"), "%PDF-", "SLICE-R3-04: descarga PDF de Evangelios debe empezar con cabecera %PDF-");

  const { formatReadableCitation } = await import("../../web/mostrador/evangelios.js");
  assert.equal(formatReadableCitation("MC 1:16-20", "es"), "Marcos 1:16–20");
  assert.equal(formatReadableCitation("MRK.1.16", "en"), "Mark 1:16");
  assert.match(s01EsCardHtml, /Marcos\s+1:16|Mc\s+1:16/i);
  assert.match(cardHtml, /Mark\s+1:16/);

  const jhnRibbon = renderChapterPericopesRibbonHtml("JHN", 1, "es");
  assert.match(jhnRibbon, /§\s*v\.1/);
  assert.doesNotMatch(jhnRibbon, /פ|Kephalaion/);
  assert.match(renderFelicesSocraticWonderCardHtml(24, "es"), /\(conclusión\)/);
  assert.doesNotMatch(renderFelicesSocraticWonderCardHtml(24, "es"), /\(conclusion\)/);
});

test("D1-R7 & D2-R7 (SLICE-R7A-01..03): loadChapter objeto+array, Kappa U+039A y marcador § NT sin botón duplicado", async () => {
  const {
    stripEditorialPericopePrefix,
    resolveCanonicalPericopeMarker,
    MASORETIC_AND_GOSPEL_PERICOPE_MAP,
  } = await import("../../web/mostrador/evangelios.js");
  const { extractChapterVerseRange, synthesizeEvangeliosWeekPdfBytes } = await import(
    "../../web/mostrador/sister_works_controller.js"
  );

  // D2-R7: Kappa griega U+039A + K latina + marcador § en NT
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
    const actionsNt = renderEvangeliosPlateActionsHtml({ weekId: "s01", passageRef: "MRK.1.16", lang: "es", uiLocale: "es" });
    assert.match(actionsNt, /§\s*v\./);
    assert.doesNotMatch(actionsNt, />פ\s*v\./);
  } finally {
    MASORETIC_AND_GOSPEL_PERICOPE_MAP["MRK.1"] = origMrk;
  }

  // D1-R7: extractChapterVerseRange + synthesizeEvangeliosWeekPdfBytes con loadChapter({lang,book,chapter}) -> array
  const extracted = extractChapterVerseRange(
    { verses: [{ start: 15, text: "Omitido" }, { start: 16, text: "Pasando junto al mar de Galilea..." }, { start: 17, text: "Venid en pos de mí." }] },
    16,
    20,
    7,
  );
  assert.equal(extracted.entries.length, 2);
  assert.match(extracted.joinedText, /16\. Pasando junto al mar de Galilea\.\.\. 17\. Venid/);

  const calls = [];
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  const pdfCheck = await synthesizeEvangeliosWeekPdfBytes({
    weekId: "s02",
    entry: { id: "s02", reference: "Lc 5:1-11", plate_id: "lc-02-pesca" },
    activeEvLang: "es",
    uiLocale: "es",
    dataLayer: {
      async loadChapter(arg) {
        calls.push(arg);
        return {
          status: "ready",
          verses: [{ start: 1, end: 1, text: "Aconteció que estando Jesús junto al lago de Genesaret..." }],
        };
      },
    },
    wasmBytes: new Uint8Array(fs.readFileSync(path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm"))),
    fontBytes: new Uint8Array(fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf"))),
  });
  assert.deepEqual(calls, [{ lang: "es", book: "LUK", chapter: 5 }]);
  assert.equal(Buffer.from(pdfCheck.pdfBytes.slice(0, 5)).toString("ascii"), "%PDF-");

  // D6-R7: Tarjeta Socrática de Los Felices sin botón duplicado de salto
  const wonder = renderFelicesSocraticWonderCardHtml(24, "es");
  assert.doesNotMatch(wonder, /<button[^>]*felices-wonder-cite-btn/);
  assert.match(wonder, /class="uls-badge felices-wonder-cite-badge"[^>]*data-wonder-cite="MAT\.5\.12"/);
  const enrHtml = renderEvangeliosPlateActionsHtml({ weekId: "s01", passageRef: "MRK.1.16", lang: "es", uiLocale: "es" });
  assert.match(enrHtml, /<ol class="evangelios-questions-list" data-aligned-list="true">/);

  // Opción A: Cero títulos interpretativos o técnicos en AT y NT (pausas silenciosas)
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
