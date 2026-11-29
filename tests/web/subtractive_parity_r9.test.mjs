import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const INDEX_HTML = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
const DRAWER_PRINT_SRC = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/drawer_print.js"), "utf8");

test("SLICE_R9_06_07: drawer_print < 1000 LOC, SSOT A4/Letter, Sauvola unified, B70 excluded", async () => {
  const lineCount = DRAWER_PRINT_SRC.split(/\r?\n/).length;
  assert.ok(lineCount < 1000, `drawer_print.js must be < 1000 LOC, got ${lineCount}`);

  const {
    formatStandardPaperBadge,
    normalizeStandardPaperFormat,
    renderCompactTypologySelectorHtml,
    renderFieldRefugeAndChecklistHtml,
    renderPrintActiveWorkBannerHtml,
    resolveDuplexFlipEdge,
    resolveUnifiedSauvolaState,
  } = await import("../../web/mostrador/print_work_and_photocopy.js");
  const { listAll14PrintEditionsForLang, resolveEditionGeometrySpec } = await import(
    "../../web/mostrador/dosis.js"
  );

  assert.equal(normalizeStandardPaperFormat("US-LETTER"), "letter");
  assert.equal(formatStandardPaperBadge("letter"), "US-LETTER");
  assert.equal(resolveDuplexFlipEdge("portrait", "saddle_stitch", "es").labelEs, "borde corto");
  assert.equal(resolveDuplexFlipEdge("landscape", "single_sheet_20mm", "es").labelEs, "borde corto");
  assert.equal(resolveDuplexFlipEdge("portrait", "single_sheet_20mm", "es").labelEs, "borde largo");
  assert.equal(resolveEditionGeometrySpec("02_2col_pastoral", "a4").paperSize, "A4");
  assert.equal(resolveEditionGeometrySpec("01_1col_lectura", "letter").paperSize, "Letter");
  const listA4 = listAll14PrintEditionsForLang("es", "es", { paperFormat: "a4" });
  assert.equal(listA4.find((e) => e.id === "02_2col_pastoral")?.paperSize, "A4");

  const defSauvola = resolveUnifiedSauvolaState({});
  assert.equal(defSauvola.genIndex, 3);
  assert.equal(defSauvola.sauvolaK, 0.25);

  const bannerHtml = renderPrintActiveWorkBannerHtml({ activeWork: "felices", activeFelicesPlate: 7, uiLocale: "es" });
  assert.match(bannerHtml, /id="printActiveWorkBanner"/);
  assert.match(bannerHtml, /27/);

  const fieldHtml = renderFieldRefugeAndChecklistHtml(null, "es");
  assert.match(fieldHtml, /refugio_4_hojas\.pdf/);
  assert.match(fieldHtml, /checklist_80_bloques\.pdf/);

  const typoHtml = renderCompactTypologySelectorHtml({ branches: [{ id: "G_01_latin_extended" }], typologies: [{ id: "stp_typology", word_order: "VSO" }], activeBranchId: "G_01_latin_extended", activeTypologyId: "stp_typology", uiLocale: "es" });
  assert.match(typoHtml, /id="printBranchProfileSelect"/);
  assert.match(typoHtml, /id="printTypologyProfileSelect"/);

  assert.equal(INDEX_HTML.includes('id="printPhotocopyStressDetails"'), false);
  assert.ok(INDEX_HTML.includes('id="printFieldPdfsHost"'));
  assert.ok(INDEX_HTML.includes('id="printTypologyBridgeHost"'));
  assert.ok(INDEX_HTML.includes('id="tandaWorkerProgress"'));
  const idxOg = INDEX_HTML.indexOf('id="shareOpenGraphCardPanel"');
  const idxPostcard = INDEX_HTML.indexOf('id="stationeryCardPanel"');
  const idxVaultInHtml = INDEX_HTML.indexOf('id="vaultStorageManagerHost"');
  assert.ok(idxOg > 0 && idxPostcard > idxOg && idxVaultInHtml > idxPostcard, "SLICE-EKO-HIG15-17/21: Postal A6 sits inside Share 1. Tarjeta");

  const { renderAndBindContextualTypographyAndFontsVault } = await import("../../web/mostrador/print_unified_options.js");
  const vaultHostEl = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = v; } };
  renderAndBindContextualTypographyAndFontsVault({
    state: { uiLocale: "es", lang: "es" },
    getEl: (id) => (id === "printFontsVaultHost" ? vaultHostEl : null),
    summarizeOfflineFontsVaultCatalog: () => ({ totalFonts: 34 }),
  });
  assert.doesNotMatch(vaultHostEl.innerHTML, /id="btnPrintJumpToFontVault"/, "D8-HIG12: Print shows 34-fonts vault notice without cross-drawer teleport button");
  assert.match(vaultHostEl.innerHTML, /34 escrituras|34 scripts/i);
});

test("SLICE_R9_08_09: Share Vault promoted above accordions, Workshop audit moved to Revisión, Formulaic parallels exposed", async () => {
  const idxVault = INDEX_HTML.indexOf('id="vaultStorageManagerHost"');
  const idxOfflineAcc = INDEX_HTML.indexOf('id="shareOfflinePacksDetails"');
  const idxFontAcc = INDEX_HTML.indexOf('id="shareFontVaultDetails"');
  assert.ok(idxVault > 0 && idxOfflineAcc > idxVault && idxFontAcc > idxOfflineAcc);

  assert.match(
    INDEX_HTML,
    /<section id="shareAuthenticityUnifiedCard"[^>]*data-dosis-subtab-panel="graphics"[\s\S]*id="btnVerifyEd25519Signature"[\s\S]*id="editorialAuditStatusPanel"[\s\S]*id="editorialProvenanceCardHost"/,
  );

  const idxWorkshopAudit = INDEX_HTML.indexOf('id="tallerArtifactsCatalog"');
  const idxWorkshopDynamic = INDEX_HTML.indexOf('id="tallerArtifactsDynamicList"');
  assert.ok(idxWorkshopAudit > 0 && idxWorkshopDynamic > idxWorkshopAudit);
  assert.equal(INDEX_HTML.includes('id="externalAudit8LocksPanel"'), false);

  const { renderFormulaicParallelsCardHtml } = await import(
    "../../web/mostrador/study_onomasticon_and_ubs.js"
  );
  const fj = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/formulaic_index.json"), "utf8"),
  );
  const formHtml = renderFormulaicParallelsCardHtml({
    book: "MAT",
    chapter: 1,
    verse: 23,
    formulaicIndex: fj,
    uiLocale: "es",
  });
  assert.match(formHtml, /id="formulaicParallelsCard"/);
  assert.match(formHtml, /data-formulaic-ref="ISA\.7\.14"/);
  assert.equal(INDEX_HTML.includes('id="mostradorDoseCards"') && INDEX_HTML.includes('class="print-stage-sub"'), false);
});

test("SLICE_EKO_HIG3_09: shareAuthenticityUnifiedCard acts as single unified Editorial Certificate card", async () => {
  assert.match(INDEX_HTML, /id="shareAuthenticityUnifiedCard"[^>]*data-unified-authenticity-card="true"/);
  assert.match(INDEX_HTML, /share\.auth\.unifiedTitle/);
  const { renderEditorialAuditAttestationHtml, renderEditorialProvenanceCardHtml } = await import(
    "../../web/mostrador/provenance_and_support_panel.js"
  );
  const attHtml = renderEditorialAuditAttestationHtml({ uiLocale: "es" });
  const provHtml = renderEditorialProvenanceCardHtml(null, "es");
  assert.doesNotMatch(attHtml, /class="editorial-attestation-receipt ek-card/);
  assert.match(provHtml, /<details class="tech-details/);
});
