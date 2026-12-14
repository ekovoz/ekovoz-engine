import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("SLICE_EKO_HIG10_16: Persecution print funnel <15s, Class-C stealth, SVG duplex, DISCARD-017, workshop decouple & R11", async () => {
  const indexHtml = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.ok(Buffer.byteLength(css, "utf8") < 60000, `web/mostrador.css must stay < 60,000 B (got ${Buffer.byteLength(css, "utf8")})`);
  assert.equal(/!important/i.test(css), false, "web/mostrador.css must contain zero !important");

  // 1. Single-owner Print CTA (#btnOpenPrintEditionsSheet) & Popover separation & Footer about dialog
  const sheetBtnIdx = indexHtml.indexOf('id="btnOpenPrintEditionsSheet"');
  const viewportIdx = indexHtml.indexOf('id="bibleVerseViewport"');
  assert.doesNotMatch(indexHtml, /id="btnQuickPrintStage"/);
  assert.ok(viewportIdx > 0 && sheetBtnIdx > 0 && sheetBtnIdx < viewportIdx, "#btnOpenPrintEditionsSheet sits in the unified toolbar above viewport");
  assert.doesNotMatch(indexHtml, /id="btnExitTechnicalPlanePill"/);
  assert.match(indexHtml, /id="authenticityAuditDialog"/);
  assert.doesNotMatch(indexHtml, /id="aboutGuidesVerifyDialog"/);
  assert.match(indexHtml, /id="stealthClassCReceiptHost"/);

  // 2. ?intent=vault normalization -> share/mesh (SLICE-EKO-RC-02)
  const { WORK_LIFECYCLE, createEkovozStore } = await import("../../web/mostrador/state_store.js");
  const { applyInitialSurfaceModeFromUrl } = await import("../../web/mostrador/surface_compositor.js");
  assert.equal(WORK_LIFECYCLE.evangelios, "public", "Evangelios V2.0 is promoted public");
  const store = createEkovozStore({ activeWork: "biblia" });
  const projectedVault = applyInitialSurfaceModeFromUrl({ store, search: "?intent=vault" });
  assert.equal(projectedVault.activeIntent, "offline");
  assert.equal(projectedVault.activeSheet, "offline");
  assert.equal(projectedVault.vaultRequested, true);

  // 3. Appearance badge & Felices language filter
  const { formatAppearanceTriggerBadge } = await import("../../web/mostrador/chrome_and_plane_bindings.js");
  assert.equal(formatAppearanceTriggerBadge("es"), "Aa · ES");
  assert.equal(formatAppearanceTriggerBadge("en"), "Aa · EN");

  // 4. SVG 2-panel imposition LTR/RTL + [en blanco]
  const { renderImpositionDuplexSvgDiagram, auditFoldedPageOrder } = await import("../../web/mostrador/print_imposition_and_duplex_svg.js");
  const rtlAudit = auditFoldedPageOrder({ totalPages: 3, dir: "rtl" });
  assert.deepEqual(rtlAudit.sheets[0].sideA, [1, null]);
  const svgHtml = renderImpositionDuplexSvgDiagram({ uiLocale: "es", dir: "rtl", orientation: "landscape", paperFormat: "letter", totalPages: 3 });
  assert.match(svgHtml, /Inglis 4 mm/);
  assert.match(svgHtml, /Creep 0\.35 mm/);
  assert.match(svgHtml, /\[en blanco\]/);

  // 5. Class-C Stealth Receipt & Contextual Furigana/Kinsoku/ZWSP + Sauvola labels + stp=27 NT
  const { buildClassCStealthSpec } = await import("../../web/mostrador/stealth_filename.js");
  const spec = buildClassCStealthSpec({ blockNumber: 5, uiLocale: "es" });
  const receipt = spec.verifyCleanReceipt(spec.sanitizePdfMeta());
  assert.equal(receipt.verified, true);
  assert.equal(receipt.zeroOriginMetadata, true);

  const { formatVaultEditionMetadata, humanizeUiCopy } = await import("../../web/mostrador/human_labels.js");
  assert.match(formatVaultEditionMetadata({ lang: "stp" }, "es"), /27 libros \(NT\)/);
  assert.doesNotMatch(humanizeUiCopy("01_UTO_AZTECAN", "es"), /_/);

  const { evaluateOpticalSauvolaPhotocopyOracle } = await import("../../web/mostrador/sauvola_canvas_oracle.js");
  const oracleRep = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 3, sauvolaK: 0.25, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  assert.equal(oracleRep.stages5Labels.length, 5);
  assert.equal(oracleRep.stages5Labels.some((s) => /_/.test(s)), false);

  // 6. DISCARD-017: Zero rotating synthetic metrology on GEN 1:1
  const { renderStudyStrataCards } = await import("../../web/mostrador/estudio.js");
  const strata = renderStudyStrataCards({ book: "GEN", chapter: 1, verse: 1, rows: [] }, { book: "GEN", chapter: 1, verse: 1 });
  assert.doesNotMatch(strata.realiaHtml, /Codo \(Ammah\)/);

  // 7. Decoupled batch builder (WSH1) & full CldfMirror CSV
  const { buildCommunityReviewBatch } = await import("../../web/mostrador/workshop_inbox_client.js");
  const { buildWorkshopCldfCsvAndJson } = await import("../../web/mostrador/workshop_elicit_and_cldf.js");
  const batchHe = buildCommunityReviewBatch({ lang: "he", items: [{ kind: "approved", lang: "he", ref: "GEN.1.1", old_text: "Bereshit" }] });
  assert.equal(batchHe.lang, "he");
  assert.equal(batchHe.items.length, 1);
  const csvBundle = buildWorkshopCldfCsvAndJson({
    lang: "stp",
    book: "JHN",
    chapter: 1,
    ladderItems: Array.from({ length: 18 }, (_, i) => ({ verse_id: `JHN.1.${i + 1}`, prompt_es: `verso ${i + 1}` })),
  });
  assert.equal(csvBundle.rowCount, 18);

  // 8. Zero ProtonMail in support_contact_modal.js & authenticity_lab.js
  const supportSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/support_contact_modal.js"), "utf8");
  const authLabSrc = fs.readFileSync(path.join(WEB_DIR, "datos/authenticity_lab.js"), "utf8");
  const datosIndexSrc = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  assert.doesNotMatch(supportSrc, /ProtonMail/);
  assert.doesNotMatch(authLabSrc, /ProtonMail/);
  assert.doesNotMatch(authLabSrc, /OpticalABI|CoreScore|Fonts28|CRDT WAL/);
  assert.equal((datosIndexSrc.match(/<details\b[^>]*class="[^"]*\br9-stratum-accordion\b/g) || []).length, 5, "/datos/ must have strictly 5 top-level accordions");
  const catalogSrc = fs.readFileSync(path.join(REPO_ROOT, "crates/xtask/src/web_data/catalog_builder.rs"), "utf8");
  assert.match(catalogSrc, /"books_count":\s*(?:books_count|entry\.expected_books)/);
});

