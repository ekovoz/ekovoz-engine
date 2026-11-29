import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  CLI_BRIDGE_SURFACE_MAP,
  DEEP_PROJECTION_SUBKEYS,
  resolveCliSurfaceKind,
} from "../../web/mostrador/projection_contract.js";
import { resolveDoseEngineActionLabel } from "../../web/mostrador/dosis.js";
import { renderAuthenticityAndLicenseSheetHtml } from "../../web/mostrador/authenticity_sheet.js";
import { renderEditorialAuditAttestationHtml, renderEditorialProvenanceCardHtml } from "../../web/mostrador/provenance_and_support_panel.js";
import { hydrateLifeTrailsFromPericopesArtifact } from "../../web/mostrador/drawer_study.js";
import { renderVaultStorageManagerHtml } from "../../web/mostrador/vault_manager_panel.js";
import {
  buildWorkshopCldfCsvAndJson,
  renderElicitSessionCardHtml,
  renderModernizeRegisterDiffHtml,
  renderStpLedgerProgressHtml,
} from "../../web/mostrador/workshop_elicit_and_cldf.js";
import {
  renderImproveDrawerHtml,
  renderWorkshopSubmitTrayHtml,
} from "../../web/mostrador/mejorar_renderers.js";
import {
  buildRosettaMultiPivotCompareHtml,
  summarizeAnnotationIndexTotals,
  summarizeDiachronicAndBlindCalibration,
} from "../../web/mostrador/study_verse_viewmodel.js";
import {
  renderCompactTypologySelectorHtml,
  renderEditorialPreviewsAndEngineTelemetryHtml,
} from "../../web/mostrador/print_work_and_photocopy.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_EKO_HIG6_01_04: deep projection contract, honest idle labels, 3x->1x authenticity and segmented Aa", () => {
  assert.ok(Array.isArray(DEEP_PROJECTION_SUBKEYS["pericopes_and_glosses.json"]));
  assert.ok(DEEP_PROJECTION_SUBKEYS["pericopes_and_glosses.json"].includes("life_trails[].anchor_refs"));
  assert.equal(resolveCliSurfaceKind("ElicitSession").kind, "web-live");
  assert.equal(resolveCliSurfaceKind("FetchSources").kind, "cli-ci-only");
  assert.equal(Object.keys(CLI_BRIDGE_SURFACE_MAP).length, 21);

  const d2Idle = resolveDoseEngineActionLabel("wasm-local", "idle", "es");
  assert.equal(d2Idle.state, "idle");
  assert.doesNotMatch(d2Idle.label, /Compilando PDF en WASM|Building PDF in local WASM/i);
  const d3Building = resolveDoseEngineActionLabel("wasm-local", "building", "es");
  assert.equal(d3Building.state, "building");

  const authHtml = renderAuthenticityAndLicenseSheetHtml({ uiLocale: "es" });
  assert.match(authHtml, /data-authenticity-state="ready"/);
  assert.match(authHtml, /Listo para verificar ejemplar y firma/);

  const attIdle = renderEditorialAuditAttestationHtml({ explicitUserVerification: false, ed25519Verified: true, uiLocale: "es" });
  assert.match(attIdle, /data-audit-breakdown="true" hidden/);
  assert.match(attIdle, /Listo para verificar/);

  const provHtml = renderEditorialProvenanceCardHtml(null, "es");
  assert.doesNotMatch(provHtml, /Verificar \.ekpack local \(WASM\)|Verify local \.ekpack \(WASM\)/i);
  assert.equal((provHtml.match(/<details\b[^>]*class="[^"]*tech-details/g) || []).length, 1);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const popStart = indexHtml.indexOf('id="appearancePopover"');
  const popEnd = indexHtml.indexOf("</aside>", popStart);
  const popSlice = indexHtml.slice(popStart, popEnd);
  assert.equal((popSlice.match(/class="appearance-group"/g) || []).length, 4);
  assert.match(indexHtml, /id="printNaturalStagesHost"/);
  assert.match(indexHtml, /id="printFieldPdfsHost"/);
  assert.match(indexHtml, /id="corpusVerifiedSectionTitle"/);
  assert.match(indexHtml, /id="corpusExplorerSectionTitle"/);
});

test("SLICE_EKO_HIG6_07_08_12: 32 hydrated life_trails anchors, 5 standalone offline readers, 6 preview PNGs and no raw Grambank", () => {
  const pericopes = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/pericopes_and_glosses.json"), "utf8"));
  const hydratedTrails = hydrateLifeTrailsFromPericopesArtifact(pericopes);
  assert.equal(hydratedTrails.lifeTrails.length, 8);
  const totalAnchors = hydratedTrails.lifeTrails.reduce((acc, t) => acc + t.parsedAnchors.length, 0);
  assert.equal(totalAnchors, 32);

  const catalog = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/offline_packs_catalog.json"), "utf8"));
  const vaultHtml = renderVaultStorageManagerHtml({ hydratedPacks: catalog.packs, uiLocale: "es" });
  assert.match(vaultHtml, /data-pack-meta-details="true"/);
  for (const lc of ["es", "en", "grc", "he", "stp"]) {
    const rel = `obras/biblia/packs/${lc}/lector_offline_${lc}.html`;
    assert.ok(vaultHtml.includes(rel), `Vault card must link ${rel}`);
    assert.ok(fs.existsSync(path.join(REPO_ROOT, "web", rel)), `Standalone reader missing: web/${rel}`);
  }

  const typoHtml = renderCompactTypologySelectorHtml({ uiLocale: "es" });
  assert.doesNotMatch(typoHtml, /Grambank/i);

  const profiles = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/editorial_profiles.json"), "utf8"));
  const prevHtml = renderEditorialPreviewsAndEngineTelemetryHtml({ editorialProfiles: profiles, uiLocale: "es" });
  for (const png of ["0001.png", "0006.png", "0007.png", "0008.png", "0016.png", "0018.png"]) {
    assert.ok(prevHtml.includes(`preview/${png}`), `Missing preview/${png}`);
    assert.ok(fs.existsSync(path.join(REPO_ROOT, "web/preview", png)), `Missing file web/preview/${png}`);
  }
  assert.match(prevHtml, /data-raw-profile-preview="true"/);
});

test("SLICE_EKO_HIG6_09_10_11_13: workshop_elicit_and_cldf exports, NT ROM.1.16 G-prefix guard, and deep study totals", () => {
  const ladder = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/elicitation_ladder_250.json"), "utf8"));
  const mc = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/master_census_summary.json"), "utf8"));
  const elicitHtml = renderElicitSessionCardHtml(ladder, "es");
  assert.match(elicitHtml, /GEN\.3\.1/);
  const progHtml = renderStpLedgerProgressHtml(mc, "es");
  assert.match(progHtml, /data-stp-batches-completed="1245"/);
  const cldf = buildWorkshopCldfCsvAndJson({ lang: "stp", book: "ROM", chapter: 1, ladderItems: ladder.items });
  assert.ok(cldf.rowCount >= 1 && cldf.csvText.startsWith("lang,verse_id,"));
  const diffHtml = renderModernizeRegisterDiffHtml({ modernText: "Dios amó al mundo", classicText: "Dios amó á el mundo", uiLocale: "es" });
  assert.match(diffHtml, /workshopModernizeDiffCard/);

  const impHtml = renderImproveDrawerHtml({ ref: "ROM.1.16", strongId: "G2316", locale: "es" });
  assert.match(impHtml, /data-ref="ROM\.1\.16"[^>]*data-strong-id="G2316"/);
  assert.doesNotMatch(impHtml, /H0430/);

  const trayEn = renderWorkshopSubmitTrayHtml({ lang: "stp", uiLocale: "en", trayItems: [] });
  assert.match(trayEn, /No items in your STP queue yet/);

  const ann = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/annotation_index_report.json"), "utf8"));
  const dr = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/diachronic_register_es.json"), "utf8"));
  const blind = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/data/blind_calibration_report.json"), "utf8"));
  assert.match(summarizeAnnotationIndexTotals(ann, "es").html, /308,738/);
  assert.match(summarizeDiachronicAndBlindCalibration({ corpusSummary: dr.corpus_summary, blindReport: blind, uiLocale: "es" }), /studyCorpusCalibrationBox/);
  assert.match(buildRosettaMultiPivotCompareHtml({ book: "ROM", chapter: 1, verse: 16, uiLocale: "es" }), /G2316/);
});

test("SLICE_EKO_HIG8_19_22: estado idle neutro en Taller WSH1, bandeja efimera vacia y sin renderers legados", async () => {
  const renderMod = await import("../../web/mostrador/mejorar_renderers.js");
  assert.equal(typeof renderMod.renderImproveDrawerHtml, "function");
  assert.equal(typeof renderMod.renderCascadeAndLadderHtml, "function");
  assert.equal(typeof renderMod.renderWorkshopSubmitTrayHtml, "function");

  const idleDrawer = renderMod.renderImproveDrawerHtml({ ref: "GEN.1.1", currentVerseText: "En el principio...", locale: "es" });
  assert.match(idleDrawer, /id="workshopValidationNotice"[^>]*hidden/);
  assert.doesNotMatch(idleDrawer, /Votos de consenso|LOCAL_WORKSHOP_SELF_SIGNED/);

  const idleTray = renderMod.renderWorkshopSubmitTrayHtml({ lang: "es", uiLocale: "es", trayItems: [], endpointConfigured: false });
  assert.match(idleTray, /id="btnSubmitWorkshopBatch"[^>]*disabled/);
  assert.match(idleTray, /id="btnDownloadWorkshopBatch" class="btn-modal-action"/);
  assert.match(idleTray, /id="workshopSubmitPanel"/);

  const { extractVerseKeyWords } = await import("../../web/mostrador/study_verse_viewmodel.js");
  const { keyWords } = extractVerseKeyWords([
    { verse: 1, c05_orig_text: "δὲ", c07_strong_id: "G1161", c08_morph_code: "CONJ", c12_gloss_es: "pero" },
    { verse: 1, c05_orig_text: "τὸ", c07_strong_id: "G3588", c08_morph_code: "DET", c12_gloss_es: "el" },
    { verse: 1, c05_orig_text: "λόγος", c07_strong_id: "G3056", c08_morph_code: "N-NSM", c12_gloss_es: "palabra" },
  ], 1);
  assert.deepEqual(keyWords.map((k) => k.strongId), ["G3056"]);
});
