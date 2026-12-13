import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { hydrateStudyDrawerPanel } from "../../web/mostrador/drawer_study.js";
import { searchPhilologyRosettaIndex } from "../../web/mostrador/estudio_rosetta_and_realia.js";
import { humanizeTechnicalCode } from "../../web/mostrador/human_labels.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_V3HIG_14: drawer_study expone matrix_tier0.ekpack + chrF++ y Rosetta filtra verso 0 (PSA 3:0)", async () => {
  const container = { innerHTML: "", addEventListener() { } };
  const mod = await import("../../web/mostrador/estudio.js");
  await hydrateStudyDrawerPanel({
    state: {
      lang: "es",
      uiLocale: "es",
      book: "JHN",
      chapter: 1,
      verse: 1,
      lastNavResult: { chapter: { verses: { "1": "En el principio era el Verbo." } } },
    },
    dataLayer: {
      loadMatrixChapter: async () => ({ rows: [] }),
      loadNsmRealiaLexicon: async () => null,
    },
    targetDoc: { getElementById: (id) => (id === "leipzig14ColStratumAction" ? container : null) },
    getEl: (id) => (id === "leipzig14ColStratumAction" ? container : null),
    getI18n: () => null,
    loadStudyModule: async () => mod,
  });
  assert.doesNotMatch(container.innerHTML, /id="studyMatrixDownloadCard"/);
  assert.match(container.innerHTML, /class="study-scope-bar"/);
  const { renderAnnotationAndBlindCalibrationCardHtml } = await import("../../web/datos/validator_and_census_lab.js");
  const proBovedaHtml = renderAnnotationAndBlindCalibrationCardHtml({
    blindCalibrationRows: [{ lang_code: "es", macro_family: "Romance", book_usfm: "GEN", chrf_plus_plus: 89.9, passes_release_gate: true }],
    uiLocale: "es",
  });
  assert.match(proBovedaHtml, /chrF\+\+/);
  const datosJs = fs.readFileSync(path.join(REPO_ROOT, "web/datos/datos.js"), "utf8");
  assert.match(datosJs, /validator_and_census_lab\.js/);

  const rosettaIdx = {
    ketiv_qere_residuals: [
      { verse_id: "PSA 3:0", token_idx: 1, ketiv_written: "א", qere_read: "ב", masoretic_note: "heading", strong: "H0001" },
      { verse_id: "PSA 23:1", token_idx: 1, ketiv_written: "רעי", qere_read: "רֹעִי", masoretic_note: "valid", strong: "H7462" },
    ],
  };
  const rows = searchPhilologyRosettaIndex("", "ketiv_qere", 20, rosettaIdx, "PSA.23.1");
  assert.equal(rows.some((r) => /[:.]0\b/.test(r.ref) || /PSA 3:0/.test(r.id)), false);
});

test("SLICE_V3HIG_16: human_labels y i18n es/en libres de fugas superficiales INV-ERG-20", () => {
  assert.equal(humanizeTechnicalCode("TOKEN", "es"), "Palabra");
  assert.equal(humanizeTechnicalCode("CRDT WAL", "en"), "Revision history log");
  assert.equal(humanizeTechnicalCode("8/8 PASS", "es"), "8 controles de calidad aprobados");

  const es = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/es.json"), "utf8")).messages;
  const en = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/en.json"), "utf8")).messages;
  assert.doesNotMatch(es["rosetta.filter.all"], /\btokens?\b/i);
  assert.doesNotMatch(en["rosetta.filter.all"], /\btokens?\b/i);
  assert.doesNotMatch(es["study.acc.realia"], /\bNSM-65\b/i);
  assert.doesNotMatch(en["study.acc.realia"], /\bNSM-65\b/i);
});

test("SLICE_EKO_EXIT_14_15: Study contextual drawer mounts 3 subtabs without excluded oral portico", async () => {
  const studyPanel = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, addEventListener() { } };
  const mod = await import("../../web/mostrador/estudio.js");
  await hydrateStudyDrawerPanel({
    state: { lang: "es", uiLocale: "es", book: "JHN", chapter: 1, verse: 1, lastNavResult: { chapter: { verses: { "1": "En el principio" } } } },
    dataLayer: { loadMatrixChapter: async () => ({ rows: [] }), loadNsmRealiaLexicon: async () => null },
    getEl: (id) => (id === "leipzig14ColStratumAction" ? studyPanel : null),
    targetDoc: {},
    loadStudyModule: async () => mod,
  });
  assert.equal(studyPanel.attrs["data-study-contextual-tabs"], "3");
});

test("SLICE_EKO_HIG8_08: Spanish orthographic syllabifier respects hiatus/diphthongs without breaking CJK/Indic/Semitic", async () => {
  const { splitSpanishOrthographicSyllables, segmentMultilingualSyllables } = await import("../../web/mostrador/data_layer_wasm_codecs.js");
  assert.deepEqual(splitSpanishOrthographicSyllables("Dios"), ["Dios"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("creó"), ["cre", "ó"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("principio"), ["prin", "ci", "pio"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("cielos"), ["cie", "los"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("tierra"), ["tie", "rra"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("poeta"), ["po", "e", "ta"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("guía"), ["guí", "a"]);
  assert.deepEqual(splitSpanishOrthographicSyllables("quien"), ["quien"]);

  assert.deepEqual(segmentMultilingualSyllables("太初"), ["太", "初"]);
  assert.ok(segmentMultilingualSyllables("בְּרֵאשִׁית").length >= 2);
  assert.ok(segmentMultilingualSyllables("नमस्ते").length >= 2);
});
