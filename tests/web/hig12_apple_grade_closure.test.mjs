// ============================================================================
// tests/web/hig12_apple_grade_closure.test.mjs — Gate Final Ola HIG12
// Verifica Lectura|Estudio Pro, BiDi ortogonal, tableros <dl> 100% backend,
// CSS < 60,000 B (0 !important), max_prod_details <= 18, Evangelios public y SW v69.
// ============================================================================
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { gzipSync } from "node:zlib";

const REPO_ROOT = path.resolve(import.meta.dirname, "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("SLICE_EKO_HIG12_CLOSURE_01_workspace_bidi_and_pro_boards", async () => {
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const cssSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");

  // 1. Unified click-only navigation bar (zero workspaceModeSwitch / zero Exit pill) + pure Aa button
  assert.doesNotMatch(indexHtml, /id="workspaceModeSwitch"/);
  assert.doesNotMatch(indexHtml, /id="btnWorkspaceReader"/);
  assert.doesNotMatch(indexHtml, /id="btnToggleTechnicalPlane"/);
  assert.doesNotMatch(indexHtml, /id="btnExitTechnicalPlanePill"/);
  assert.match(indexHtml, /id="btnAppearanceMenu"[^>]*>Aa<\/button>/);
  assert.match(indexHtml, /id="ulsTriggerBtn"[\s\S]*id="ulsCurrentLang">Español<\/span>/);

  // 2. Hard CSS gzip-9 & static details & draft gate invariants
  assert.ok(gzipSync(cssSrc, { level: 9 }).length <= 12288, `mostrador.css exceeded 12,288 B gz9: ${gzipSync(cssSrc, { level: 9 }).length}`);
  assert.equal(cssSrc.includes("!important"), false, "0 !important allowed in mostrador.css");
  const staticDetailsCount = (indexHtml.match(/<details\b/g) || []).length;
  assert.ok(staticDetailsCount <= 18, `max_prod_details <= 18 violated: ${staticDetailsCount}`);

  const { WORK_LIFECYCLE, createEkovozStore } = await import("../../web/mostrador/state_store.js");
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  // 3. HIG14 orthogonal state initializes on editorial surface cleanly
  const store = createEkovozStore({ initialLang: "es", initialUiLocale: "es" });
  assert.equal(store.getState().workspaceMode, "reader");
  assert.equal(store.getState().surfacePlane, "editorial");

  // 4. Pro calibration schemas loaded from L2 data + validator_and_census_lab.js without L1 bleed
  const diachronicJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/diachronic_register_es.json"), "utf8"));
  const censusJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/master_census_summary.json"), "utf8"));
  const annotationJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/annotation_index_report.json"), "utf8"));
  const blindJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/blind_calibration_report.json"), "utf8"));

  const { hydrateCalibrationLabSlot } = await import("../../web/datos/validator_and_census_lab.js");
  assert.equal(typeof hydrateCalibrationLabSlot, "function");
  assert.ok(diachronicJson.corpus_summary && Number(censusJson.total_living_languages) === 7164);

  // 5. Study viewmodel semantic <dl> upgrade
  const { summarizeAnnotationIndexTotals, summarizeDiachronicAndBlindCalibration } = await import("../../web/mostrador/study_verse_viewmodel.js");
  const totSummary = summarizeAnnotationIndexTotals(annotationJson, "es");
  assert.match(totSummary.html, /<dl id="studyAnnotationTotalsBox" class="ek-specs-dl/);
  const calSummary = summarizeDiachronicAndBlindCalibration({ corpusSummary: diachronicJson.corpus_summary, blindReport: blindJson, uiLocale: "es" });
  assert.match(calSummary, /<dl id="studyCorpusCalibrationBox" class="ek-specs-dl/);

  // 6. SW determinista + print_catalog_actions.js + inbox/support modal precache parity
  const { CACHE_NAME, SHELL_CORE_ASSETS, deriveDeterministicCacheName } = await import("../../web/mostrador/sw_routing_core.js");
  assert.match(CACHE_NAME, /^ekovoz-mostrador-v\d+-[0-9a-f]{8}$/);
  const cachePrefix = CACHE_NAME.replace(/-[0-9a-f]{8}$/, "");
  assert.equal(CACHE_NAME, deriveDeterministicCacheName(cachePrefix, SHELL_CORE_ASSETS));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_catalog_actions.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/inbox_relay_transport.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/support_contact_modal.js"));
  assert.equal(SHELL_CORE_ASSETS.includes("/mostrador/reading_register_controls.js"), false, "DEB-HIG19-02: reading_register_controls.js must stay absorbed into register_control_view.js");

  // 7. LN:33 verb vs noun disambiguation (G2564 vs G3686 in MAT 1:23)
  const { formatHumanReadable15ColFields } = await import("../../web/mostrador/estudio.js");
  const callVerb = formatHumanReadable15ColFields({ c07_strong_id: "G2564", c08_morph_code: "V-FAI-3P", c11_semantic_domain: "LN:33.131", c13_nsm_65: "PRIM:DECIR PALABRAS CON LA BOCA PARA QUE OTROS OIGAN Y ENTIENDAN" }, "es");
  const nameNoun = formatHumanReadable15ColFields({ c07_strong_id: "G3686", c08_morph_code: "N-ASN", c11_semantic_domain: "LN:33.126", c13_nsm_65: "PRIM:DECIR PALABRAS CON LA BOCA PARA QUE OTROS OIGAN Y ENTIENDAN" }, "es");
  assert.notEqual(callVerb.nsmHuman, nameNoun.nsmHuman, "LN:33 must disambiguate verb G2564 vs noun G3686 in MAT 1:23");
  assert.match(callVerb.nsmHuman, /Llamar o poner nombre/i);
  assert.match(nameNoun.nsmHuman, /Nombre propio/i);
});
