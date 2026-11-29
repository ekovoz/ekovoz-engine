import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  renderNaturalStagePresetsHtml,
  renderPhysicalPrintGuideHtml,
  renderTandaProgressCardHtml,
} from "../../web/mostrador/print_guide_and_progress.js";
import {
  NATURAL_PRINT_STAGE_PRESETS,
  renderPrintStageRibbonHtml,
  resolveCorpusPrintTier,
  resolvePrintStageDescriptorsForTier,
} from "../../web/mostrador/print_stage_ribbon.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, "../..");

test("SLICE_R13_02: print_stage_ribbon projects honest PDF stages for Tiers 0..4 without style= or jargon", () => {
  assert.equal(resolveCorpusPrintTier("he"), 0);
  assert.equal(resolveCorpusPrintTier("grc"), 0);
  assert.equal(resolveCorpusPrintTier("es"), 1);
  assert.equal(resolveCorpusPrintTier("en"), 1);
  assert.equal(resolveCorpusPrintTier("sw"), 1);
  assert.equal(resolveCorpusPrintTier("stp"), 2);
  assert.equal(resolveCorpusPrintTier("arp"), 3);
  assert.equal(resolveCorpusPrintTier("tzm"), 4);

  const esT1 = resolvePrintStageDescriptorsForTier({
    lang: "es",
    book: "JHN",
    chapter: 3,
    canonicalBlock: { code: "B64", blockNumber: 64 },
    uiLocale: "es",
  });
  assert.equal(esT1.tier, 1);
  assert.equal(esT1.stages.length, 3);
  assert.match(esT1.stages[0].label, /capítulo/i);
  assert.match(esT1.stages[2].label, /Biblia Completa/i);

  const stpT2 = resolvePrintStageDescriptorsForTier({ lang: "stp", book: "MAT", chapter: 5, uiLocale: "es" });
  assert.equal(stpT2.tier, 2);
  assert.match(stpT2.stages[1].label, /Nuevo Testamento Completo/i);
  assert.match(stpT2.stages[2].label, /Cuaderno Bilingüe/i);

  const arpT3 = resolvePrintStageDescriptorsForTier({ lang: "arp", book: "LUK", chapter: 1, uiLocale: "en" });
  assert.equal(arpT3.tier, 3);
  assert.match(arpT3.stages[0].label, /Portion PDF/i);

  const tzmT4 = resolvePrintStageDescriptorsForTier({ lang: "tzm", book: "GEN", chapter: 1, uiLocale: "es" });
  assert.equal(tzmT4.tier, 4);
  assert.match(tzmT4.subline, /Cero Escritura inventada/i);
  assert.match(tzmT4.stages[2].label, /Ed\. 16/);
  assert.equal(tzmT4.stages[0].action, "dose1");
  assert.equal(tzmT4.stages[1].action, "open-print");

  const ribbonHtml = renderPrintStageRibbonHtml(esT1, "es");
  assert.match(ribbonHtml, /class="subtabs-bar print-stage-ribbon-row"/);
  assert.match(ribbonHtml, /role="tab"/);
  assert.match(ribbonHtml, /1\. PDF de este capítulo/);
});

test("SLICE_R13_03: print_guide_and_progress renders k/66 progress, cancel button, natural stages, and 3-step guide", () => {
  const progEs = renderTandaProgressCardHtml({
    active: true,
    completedBooks: 14,
    totalBooks: 66,
    currentBookCode: "PSA",
    editionLabel: "Pastoral 2col",
    estimatedMb: 4.2,
    cancellable: true,
    uiLocale: "es",
  });
  assert.match(progEs, /Libro 14\/66 \(PSA\)/);
  assert.match(progEs, /4\.2 MB/);
  assert.match(progEs, /id="btnCancelTandaPdfJob"/);
  assert.doesNotMatch(progEs, /\bstyle=/i);

  const cancelledEn = renderTandaProgressCardHtml({ active: false, cancelled: true, uiLocale: "en" });
  assert.match(cancelledEn, /data-progress-cancelled="true"/);
  assert.doesNotMatch(cancelledEn, /btnCancelTandaPdfJob/);

  const guideEs = renderPhysicalPrintGuideHtml("letter", "es");
  assert.match(guideEs, /Carta/);
  assert.match(guideEs, /voltear por borde corto/i);
  assert.doesNotMatch(guideEs, /Imposición 4N|Sauvola|creep|MTF/i);

  assert.equal(NATURAL_PRINT_STAGE_PRESETS.length, 4);
  const presetsT1 = renderNaturalStagePresetsHtml({ tier: 1, activePresetId: "nt27", uiLocale: "en" });
  assert.match(presetsT1, /4 Gospels/);
  assert.match(presetsT1, /New Testament \(27\)/);
  assert.match(presetsT1, /aria-pressed="true"/);

  const drawerPrintLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8").split(/\r?\n/).length;
  assert.ok(drawerPrintLoc < 850, `SLICE-R13-03: drawer_print.js must be < 850 LOC, got ${drawerPrintLoc}`);
});

test("SLICE_R13_04_05: web/index.html retira #printFirstStageRibbon y consolida impresion 1-toque en dueno unico", async () => {
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const css = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");
  assert.match(indexHtml, /id="bibleMainHeading"[^>]*>Holy Scriptures</);
  assert.match(indexHtml, /id="bibleLivePreviewHint"/);
  assert.doesNotMatch(indexHtml, /id="printFirstStageRibbon"/, "#printFirstStageRibbon debe quedar retirado para mantener cromo movil <= 25%");
  assert.doesNotMatch(indexHtml, /id="btnQuickPrintStage"/, "#btnQuickPrintStage duplicado retirado en favor de #btnOpenPrintEditionsSheet");
  assert.match(indexHtml, /id="btnOpenPrintEditionsSheet"/);
  assert.match(indexHtml, /id="btnDose1Sheets"/);
  assert.ok(Buffer.byteLength(css, "utf8") < 60500, `mostrador.css must stay < 60.5 KB (got ${Buffer.byteLength(css, "utf8")})`);

  const { resolvePrintStageDescriptorsForTier } = await import("../../web/mostrador/print_stage_ribbon.js");
  const { resolvePrimaryUiIntent } = await import("../../web/mostrador/url_route_lens.js");
  assert.equal(resolvePrimaryUiIntent("print"), "print");
  assert.equal(typeof resolvePrintStageDescriptorsForTier, "function");
});

test("SLICE_R13_07: AbortController cancela dispatchTandaWorkerJob de forma determinista con AbortError", async () => {
  const { dispatchTandaWorkerJob } = await import("../../web/mostrador/bimodal_tanda_print.js");
  const ac = new AbortController();
  ac.abort();
  await assert.rejects(
    () => dispatchTandaWorkerJob({ lang: "es", book: "GEN", chapter: 1, verses: ["En el principio"] }, { signal: ac.signal }),
    (err) => err && err.name === "AbortError",
  );
});

test("SLICE_R13_08: renderDuplexAssistantCardHtml muestra guia de 3 pasos arriba del acordeon tecnico", async () => {
  const { renderDuplexAssistantCardHtml } = await import("../../web/mostrador/print_work_and_photocopy.js");
  const html = renderDuplexAssistantCardHtml({
    slug: "02_2col_pastoral",
    duplex: true,
    foliation: { paper: "letter", mode: "saddle_stitch", bindingEdge: "left", summary: "Cuadernillo 4N creep +0.35mm" },
    flipEdgeInfo: { edge: "short", labelEs: "borde corto", step2Text: "Sauvola k=0.25" },
    budgetSummary: "16 págs",
    isEn: false,
  });
  const guideIdx = html.indexOf('id="physicalPrintGuideCard"');
  const detailsIdx = html.indexOf('<details ');
  assert.ok(guideIdx >= 0 && detailsIdx > guideIdx, "La guía física de 3 pasos debe aparecer antes del acordeón de detalle");
  const visiblePrefix = html.slice(0, detailsIdx);
  assert.doesNotMatch(visiblePrefix, /Imposición 4N|Sauvola|creep/i);
  assert.match(html.slice(detailsIdx), /Sauvola|creep/i);
});

test("SLICE_EKO_EXIT_07: unified single-owner print CTA without redundant above-the-fold ribbon", async () => {
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.doesNotMatch(indexHtml, /id="printFirstStageRibbon"/);
  assert.doesNotMatch(indexHtml, /id="btnStageRibbonShareOffline"/);
  assert.doesNotMatch(indexHtml, /class="print-stage-sub"/);
  assert.match(indexHtml, /id="btnOpenPrintEditionsSheet"/);

  const { resolvePrintStageDescriptorsForTier: resolveDesc } = await import("../../web/mostrador/print_stage_ribbon.js");
  const spec = resolveDesc({ lang: "es", book: "JHN", chapter: 1, uiLocale: "es" });
  assert.equal(spec.tier, 1);
  assert.equal(spec.stages[0].action, "dose1");
  assert.equal(spec.stages[1].action, "dose2");
});
