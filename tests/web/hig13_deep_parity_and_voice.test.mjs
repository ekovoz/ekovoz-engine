import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { createDataLayer } from "../../web/mostrador/data_layer.js";
import { computeProsodyAndSyllableAlignmentInWasm } from "../../web/mostrador/data_layer_wasm_codecs.js";
import { renderAnnotationAndBlindCalibrationCardHtml } from "../../web/mostrador/drawer_pro_boveda.js";
import { renderChapterPericopesRibbonHtml } from "../../web/mostrador/evangelios.js";
import { formatCopyForSurfacePlane } from "../../web/mostrador/human_labels.js";
import { renderWorkshopSubmitTrayHtml } from "../../web/mostrador/mejorar_renderers.js";
import { renderOfflineMeshEcoCardHtml } from "../../web/mostrador/offline_mesh.js";
import {
  renderEditorialProvenanceCardHtml,
  renderMasterCensusBoardSectionHtml,
} from "../../web/mostrador/provenance_and_support_panel.js";
import { renderVaultStorageManagerHtml } from "../../web/mostrador/vault_manager_panel.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("SLICE_EKO_HIG13_16_17_18: unnested StudyPro slot, unified 7,164 census board, negative probe cache & offline notice", async () => {
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.match(indexHtml, /id="proBovedaStudyAccordionSlot"[^>]*data-study-subtab-panel="calibrate"/);
  const studySrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_study.js"), "utf8");
  assert.match(studySrc, /getEl\("proBovedaStudyAccordionSlot",\s*targetDoc\)/);

  const mc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/master_census_summary.json"), "utf8"));
  const boardHtml = renderMasterCensusBoardSectionHtml(mc, "es");
  assert.match(boardHtml, /7,164/);
  const provWithCensus = renderEditorialProvenanceCardHtml(null, "es", { masterCensus: mc });
  assert.ok(provWithCensus.includes(boardHtml), "Provenance card must delegate to renderMasterCensusBoardSectionHtml");
  const calibWithCensus = renderAnnotationAndBlindCalibrationCardHtml({ masterCensus: mc, uiLocale: "es" });
  assert.ok(calibWithCensus.includes(boardHtml), "Study calibration card must reuse renderMasterCensusBoardSectionHtml");

  const probeCalls = [];
  const dl = createDataLayer({
    source: {
      isFetchNetworkSource: true,
      async getJson() {
        return null;
      },
      async getRangeBytes(rel) {
        probeCalls.push(rel);
        return null;
      },
      async getBytes(rel) {
        probeCalls.push(rel);
        return null;
      },
    },
  });
  await dl.loadChapter({ lang: "fr", book: "GEN", chapter: 1 });
  const firstRunCount = probeCalls.filter((p) => p.endsWith(".ekpack")).length;
  assert.ok(firstRunCount >= 1, "First run probes .ekpack path candidates");
  await dl.loadChapter({ lang: "fr", book: "EXO", chapter: 1 });
  const secondRunCount = probeCalls.filter((p) => p.endsWith(".ekpack")).length;
  assert.equal(secondRunCount, firstRunCount, "Negative cache skips repeated 404 .ekpack probes");

  const meshFallbackHtml = renderOfflineMeshEcoCardHtml({ activeLang: "es", uiLocale: "es", vaultPacks: [] });
  assert.match(meshFallbackHtml, /data-static-fallback-notice="true"/);
});

test("SLICE_EKO_HIG13_19_20_21_24: editorial vs technical copy plane, i18n plain voice, workshop Elicit+Modernize & latent audio CRC16 doc", () => {
  assert.equal(formatCopyForSurfacePlane("Lectura", "Técnica", { surfacePlane: "editorial" }), "Lectura");
  assert.equal(formatCopyForSurfacePlane("Lectura", "Técnica", { surfacePlane: "technical" }), "Técnica");
  assert.equal(formatCopyForSurfacePlane("Lectura", "Técnica", { workspaceMode: "studio" }), "Técnica");

  const catalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/offline_packs_catalog.json"), "utf8"));
  const vaultEditorial = renderVaultStorageManagerHtml({
    hydratedPacks: catalog.packs,
    uiLocale: "es",
    surfacePlane: "editorial",
    workspaceMode: "reader",
  });
  const vaultTechnical = renderVaultStorageManagerHtml({
    hydratedPacks: catalog.packs,
    uiLocale: "es",
    surfacePlane: "technical",
    workspaceMode: "studio",
  });
  assert.doesNotMatch(vaultEditorial, /<strong>Merkle:<\/strong>/);
  assert.match(vaultTechnical, /<strong>Merkle:<\/strong>/);

  const ribbonEditorial = renderChapterPericopesRibbonHtml("OBA", 1, "es", { surfacePlane: "editorial" });
  assert.doesNotMatch(ribbonEditorial, /\[פ Petuhah\]/);
  assert.match(ribbonEditorial, /OBA 1:1/);

  const esJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/es.json"), "utf8"));
  const enJson = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "i18n/en.json"), "utf8"));
  assert.equal(esJson.messages["study.scope.gmis"], "Vista 4 Líneas");
  assert.equal(enJson.messages["study.scope.gmis"], "4-Line Translation View");
  assert.equal(esJson.messages["improve.lock8_badge"], "Validación estructural (Candado 8):");
  assert.equal(enJson.messages["improve.lock8_badge"], "Structural Check (Lock 8):");

  const subtabHtml = renderWorkshopSubmitTrayHtml({
    lang: "stp",
    uiLocale: "es",
    trayItems: [],
  });
  assert.match(subtabHtml, /id="workshopSubmitPanel"/);
  assert.match(subtabHtml, /href="datos\/"/);
  const elicitSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/workshop_elicit_and_cldf.js"), "utf8");
  assert.match(elicitSrc, /data-modernize-unified="true"/);

  const codecsSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/data_layer_wasm_codecs.js"), "utf8");
  assert.match(codecsSrc, /0 Bytes de Audio/);
  assert.equal(codecsSrc.includes("verify_audio_frame_crc16_in_place"), false);
  assert.ok(computeProsodyAndSyllableAlignmentInWasm({ text: "En el principio" }).crc16 > 0);
});
