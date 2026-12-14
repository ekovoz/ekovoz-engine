// Pruebas del dosificador (Ronda 20, S11). Usan catalog.json y los índices por página reales.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import {
  BOOK_VECTORS_66,
  computeAnalyticalRegisterMetrics,
  hasDiachronicVariants,
  hydrateDiachronicRegister,
  resolveEffectiveCorpusTarget,
  syncDiachronicRegisterOrthogonality,
} from "../../web/mostrador/diachronic_register.js";
import {
  buildCanonical80BlocksPagesIndex,
  buildRelativePdfAssetUrl,
  CANONICAL_12_BRANCH_PROFILES,
  CANONICAL_14_PRINT_PROFILES,
  CANONICAL_16_MACRO_TANDAS,
  CANONICAL_80_BLOCKS_CATALOG,
  CANONICAL_9_TOML_PROFILES,
  chooseEdition,
  computeFoliationLayout,
  computeKindlePrintBudget,
  computeMultiSignatureImposition,
  doseFilename,
  effectiveThreatClassWeb,
  hydrateEditorialProfiles,
  listAll14PrintEditionsForLang,
  listCatalogEditionsForLang,
  locateVersePage,
  normalizeEditionSlug,
  ordinalOf,
  paperForRegion,
  planDose1,
  planDose2,
  planDose3,
  planSequential16MacroTandasGeneration,
  POCKET_REFUGE_4_SHEETS_SPEC,
  refOfOrdinal,
  renderCanonical16MacroTandasSelectorHtml,
  renderImpositionAndLayoutPreviewHtml,
  renderMultiSignatureAndPocketRefugeHtml,
  requiresLiveGeometrySynthesis,
  resolveEditionGeometrySpec,
  resolveMacroTandaForBlock,
  resolvePrintEditionPdfAssetUrl,
  simulateThirdGenPhotocopySauvola,
  syncDose2AndDose3LinksForActiveLang,
  syncPrintDrawerControlsFromEditionProfile
} from "../../web/mostrador/dosis.js";
import { resolveHybridPdfRoute } from "../../web/mostrador/evangelios_v2_core.js";

const here = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const webDir = path.resolve(here, "..");
const workspaceRoot = path.resolve(webDir, "..");
const resolveDiskAssetPath = (rel) => {
  const clean = String(rel || "").split("?")[0];
  if (fs.existsSync(path.join(webDir, clean))) return path.join(webDir, clean);
  if (fs.existsSync(path.join(workspaceRoot, clean))) return path.join(workspaceRoot, clean);
  if (fs.existsSync(path.join(workspaceRoot, "dist_federation", clean))) {
    return path.join(workspaceRoot, "dist_federation", clean);
  }
  return path.join(webDir, clean);
};
const readJson = (rel) => JSON.parse(fs.readFileSync(path.join(webDir, rel), "utf8"));
const catalog = readJson("data/catalog.json");

test("ordinal_roundtrip_all_31102", () => {
  let n = 0;
  for (const book of catalog.book_order) {
    catalog.verse_counts[book].forEach((count, idx) => {
      for (let v = 1; v <= count; v++) {
        n += 1;
        const o = ordinalOf(book, idx + 1, v, catalog);
        assert.equal(o, n);
        if (v === 1 || v === count) assert.deepEqual(refOfOrdinal(o, catalog), { book, chapter: idx + 1, verse: v });
      }
    });
  }
  assert.equal(n, 31102);
  assert.equal(ordinalOf("GEN", 1, 32, catalog), null);
  assert.equal(ordinalOf("ROM", 17, 1, catalog), null);
  assert.equal(refOfOrdinal(31103, catalog), null);
});

test("dose1_range_contains_verse_page_for_all_verses", () => {
  for (const [lang, edition] of [["es", "2col-letter"], ["stp", "2col-a4"], ["he", "2col-a4"]]) {
    const pages = buildCanonical80BlocksPagesIndex(catalog, lang, edition);
    for (let o = 1; o <= 31102; o++) {
      const loc = locateVersePage(pages, o);
      assert.ok(loc, `${lang} ordinal ${o} sin página`);
      assert.ok(loc.block.first_ordinal_per_page[loc.pageInBlock - 1] <= o);
      for (const sheets of [1, 2, 3]) {
        const plan = planDose1({ pageInBlock: loc.pageInBlock, pageCount: loc.block.page_count, sheets });
        assert.ok(plan.pages.includes(loc.pageInBlock), `${lang} ${o} hojas=${sheets}`);
      }
    }
  }
});

test("dose1_starts_on_odd_page_when_duplex", () => {
  for (let page = 1; page <= 17; page++) {
    for (const sheets of [1, 2, 3]) {
      const plan = planDose1({ pageInBlock: page, pageCount: 17, sheets, duplex: true });
      assert.equal(plan.pages[0] % 2, 1, `página ${page}, hojas ${sheets}`);
      assert.ok(plan.pages.length <= sheets * 2);
    }
  }
  const simplex = planDose1({ pageInBlock: 4, pageCount: 9, sheets: 3, duplex: false });
  assert.deepEqual(simplex.pages, [3, 4, 5]);
});

test("dose1_clips_at_edges", () => {
  assert.deepEqual(planDose1({ pageInBlock: 1, pageCount: 12, sheets: 3 }).pages, [1, 2, 3, 4, 5, 6]);
  assert.deepEqual(planDose1({ pageInBlock: 12, pageCount: 12, sheets: 3 }).pages, [7, 8, 9, 10, 11, 12]);
  assert.deepEqual(planDose1({ pageInBlock: 2, pageCount: 3, sheets: 3 }).pages, [1, 2, 3]);
  assert.equal(planDose1({ pageInBlock: 2, pageCount: 3, sheets: 3 }).sheets, 2);
});

test("dose2_and_dose3_from_real_index_and_manifest", () => {
  const pages = buildCanonical80BlocksPagesIndex(catalog, "es", "2col-letter");
  const manifest = readJson("downloads_manifest.json");
  const loc = locateVersePage(pages, ordinalOf("JHN", 3, 16, catalog));
  const d2 = planDose2(loc);
  assert.ok(fs.existsSync(resolveDiskAssetPath(d2.file.split("?")[0])), d2.file);
  assert.equal(d2.pageCount, loc.block.page_count);
  assert.equal(planDose3(manifest, "es", "2col-letter"), null);
  const fixtureD3 = [
    { kind: "full", lang: "es", edition: "2col-letter", path: "dist/es/v1/editions/2col-letter.pdf" },
  ];
  const d3 = planDose3(fixtureD3, "es", "2col-letter");
  assert.equal(d3.kind, "full");
  assert.equal(planDose3(fixtureD3, "xx", "2col-letter"), null);
});

test("paper_and_edition_choice", () => {
  assert.equal(paperForRegion("MX"), "letter");
  assert.equal(paperForRegion("ES"), "a4");
  assert.equal(chooseEdition(["2col-letter", "2col-a4"], "a4"), "2col-a4");
  assert.equal(chooseEdition(["2col-a4"], "letter"), "2col-a4");
  assert.equal(chooseEdition([], "a4"), null);
});

test("class_c_uses_neutral_filename", () => {
  assert.equal(effectiveThreatClassWeb("MX", "ar"), "CLASS_C_STEALTH");
  assert.equal(effectiveThreatClassWeb("MX", "es"), "CLASS_A_OPEN");
  const neutral = doseFilename({ dose: 1, lang: "ar", book: "JHN", chapter: 3, verse: 16, blockNumber: 61, edition: "2col-a4", threatClass: "CLASS_C_STEALTH" });
  assert.equal(neutral, "apuntes_lectura_61.pdf");
  assert.ok(!/biblia|bible|ar/i.test(neutral.replace("apuntes_lectura", "")));
  const open = doseFilename({ dose: 1, lang: "es", book: "JHN", chapter: 3, verse: 16, blockNumber: 61, edition: "2col-letter", threatClass: "CLASS_A_OPEN" });
  assert.equal(open, "ekovoz-es-JHN-3-16-2col-letter.pdf");
});

test("plan_dose2_normalizes_legacy_02_2col_pastoral_to_existing_disk_pdf", () => {
  assert.equal(normalizeEditionSlug("02_2col_pastoral", "a4"), "2col-a4");
  assert.equal(normalizeEditionSlug("02_2col_pastoral", "letter"), "2col-letter");
  for (const [lang, ed] of [
    ["es", "02_2col_pastoral"],
    ["es-1909", "2col-a4"],
    ["en", "02_2col_pastoral"],
    ["stp", "02_2col_pastoral"],
    ["he", "2col-a4"],
    ["grc", "2col-a4"],
  ]) {
    const d2 = planDose2("B01", lang, ed);
    assert.ok(!d2.url.includes("02_2col_pastoral"), `Legacy slug leaked for ${lang}: ${d2.url}`);
    assert.ok(!d2.url.includes("editions-01"), `Zero editions-01 references allowed: ${d2.url}`);
    assert.ok(fs.existsSync(resolveDiskAssetPath(d2.file.split("?")[0])), `Expected worker script for ${lang}: ${d2.file}`);
  }
  const manifest = readJson("downloads_manifest.json");
  const editionsEs = listCatalogEditionsForLang(manifest, "es");
  assert.equal(editionsEs.length, 15, "Expected all 13 active editions + 2 field PDFs consistently");
  assert.ok(editionsEs.some((e) => e.url === "obras/biblia/campo/refugio_4_hojas.pdf"));
  assert.ok(editionsEs.some((e) => e.url === "obras/biblia/campo/checklist_80_bloques.pdf"));

  // Tolerates legacy 1st-arg string call listCatalogEditionsForLang("es", "bloque_01")
  const editionsLegacyCall = listCatalogEditionsForLang("es", "bloque_01");
  assert.equal(editionsLegacyCall.length, 15);

  // 5B++: Metamorphic Kindle print budget calculation
  const bDefault = computeKindlePrintBudget({ fontPt: 9.5, columns: 2, paper: "A4" });
  assert.equal(bDefault.orientation, "Portrait");
  assert.match(bDefault.summaryText, /Vertical/);
  const bSmall = computeKindlePrintBudget({ fontPt: 8.5, columns: 3, orientation: "landscape", paper: "A4", uiLocale: "en" });
  const bLarge = computeKindlePrintBudget({ fontPt: 12.0, columns: 3, orientation: "portrait", paper: "Letter", uiLocale: "es" });
  assert.notEqual(bSmall.summaryText, bLarge.summaryText);
  assert.equal(bSmall.effectiveColumns, 3);
  assert.equal(bLarge.effectiveColumns, 2, "12pt with 3 cols must clamp to 2 cols");
  assert.ok(bLarge.estimatedPages > bSmall.estimatedPages);
  assert.match(bSmall.summaryText, /Landscape/);
  assert.match(bLarge.summaryText, /Vertical/);
});

test("foliation_layout_20mm_punch_marks_rtl_inversion_and_sauvola_3rd_gen_photocopy", () => {
  const singleLtr = computeFoliationLayout({ mode: "single_sheet_20mm", paper: "A4", pageCount: 8, dir: "ltr" });
  assert.equal(singleLtr.bindingMarginMm, 20.0);
  assert.equal(singleLtr.punchHoleDiameterMm, 4.0);
  assert.equal(singleLtr.bindingEdge, "left");

  const singleRtl = computeFoliationLayout({ mode: "single_sheet_20mm", paper: "A4", pageCount: 8, dir: "rtl" });
  assert.equal(singleRtl.bindingEdge, "right");

  const saddleLtr = computeFoliationLayout({ mode: "saddle_stitch", paper: "A4", pageCount: 8, dir: "ltr" });
  const saddleRtl = computeFoliationLayout({ mode: "saddle_stitch", paper: "A4", pageCount: 8, dir: "rtl" });
  assert.equal(saddleLtr.spineGutterMm, 9.215);
  assert.deepEqual(saddleLtr.spreads[0].front, [8, 1]);
  assert.deepEqual(saddleRtl.spreads[0].front, [1, 8]);

  const sauvolaPass = simulateThirdGenPhotocopySauvola({ strokePt: 0.85, k: 0.2, R: 128 });
  assert.equal(sauvolaPass.survives3rdGen, true);
  assert.equal(sauvolaPass.eulerCharacteristicDelta, 0);

  const sauvolaFail = simulateThirdGenPhotocopySauvola({ strokePt: 0.5, k: 0.2, R: 128 });
  assert.equal(sauvolaFail.survives3rdGen, false);
  assert.equal(sauvolaFail.eulerCharacteristicDelta, -1);

  const evaRoute = resolveHybridPdfRoute({ lang: "es", bookCode: "MRK", archiveIndex: { languages: { es: { MRK: { archive_pdf_url: "https://archive.org/download/a/b.pdf", engine_rev: 2 } } } }, online: true });
  assert.equal(evaRoute.mode, "fast-path");
});

test("d4_b_plus_multi_signature_4n_imposition_creep_bound_9_toml_profiles_and_80_blocks", () => {
  assert.equal(CANONICAL_9_TOML_PROFILES.length, 9);
  assert.ok(CANONICAL_9_TOML_PROFILES.every((p) => p.tomlPath.startsWith("obras/biblia/profiles/")));
  assert.equal(CANONICAL_80_BLOCKS_CATALOG.length, 80);
  assert.equal(CANONICAL_80_BLOCKS_CATALOG[0].blockId, "BLK-001");
  assert.equal(CANONICAL_80_BLOCKS_CATALOG[79].blockId, "BLK-080");
  assert.equal(POCKET_REFUGE_4_SHEETS_SPEC.klDivergence, 0.0);

  const imp = computeMultiSignatureImposition({
    totalPages: 160,
    maxSheetsPerSignature: 8,
    paperThicknessMm: 0.09,
    paperBulkFactor: 1.15,
    dir: "ltr",
  });
  assert.equal(imp.signatureCount, 5, "160 pages / 32 pages per signature = 5 signatures");
  assert.equal(imp.creepWithinBound, true);
  assert.ok(imp.maxCreepMm <= 2.45, `Expected creep <= 2.45mm, got ${imp.maxCreepMm}`);
  assert.equal(imp.signatures[0].sheetsCount, 8);
  assert.ok(imp.signatures[1].steppedCollationMarkYMm > imp.signatures[0].steppedCollationMarkYMm);

  const html = renderMultiSignatureAndPocketRefugeHtml({ totalPages: 160, activeBlockNumber: 5 });
  assert.match(html, /data-multi-signature="true"/);
  assert.match(html, /data-active-field-block="BLK-005"/);
  assert.match(html, /D_KL = 0\.0/);

  // D5-R+: 14 print profiles (01..14), 12 branch profiles (G_01..G_12), 80 real blocks, zero Object.freeze
  const profilesPath = path.join(webDir, "data", "editorial_profiles.json");
  if (fs.existsSync(profilesPath)) {
    hydrateEditorialProfiles(readJson("data/editorial_profiles.json"));
  }
  assert.equal(CANONICAL_14_PRINT_PROFILES.length, 13);
  assert.equal(CANONICAL_14_PRINT_PROFILES.some((p) => p.id === "11_braille_nemeth_b70"), false);
  assert.equal(CANONICAL_12_BRANCH_PROFILES.length, 12);
  assert.equal(CANONICAL_80_BLOCKS_CATALOG.length, 80);

  const dosisSrc = fs.readFileSync(path.join(webDir, "mostrador", "dosis.js"), "utf8");
  const diachronicSrc = fs.readFileSync(path.join(webDir, "mostrador", "diachronic_register.js"), "utf8");
  assert.equal(dosisSrc.includes("Object.freeze("), false, "D5-R+: zero Object.freeze in dosis.js");
  assert.equal(diachronicSrc.includes("Object.freeze("), false, "D3-R+: zero Object.freeze in diachronic_register.js");
});

test("D3-E+: Harel orthogonal product state (dL/dR = 0) and conditional visibility of classic register", () => {
  assert.equal(hasDiachronicVariants("es"), true);
  assert.equal(hasDiachronicVariants("es-1909"), true);
  assert.equal(hasDiachronicVariants("en"), false);
  assert.equal(hasDiachronicVariants("stp"), false);

  assert.equal(resolveEffectiveCorpusTarget("es", "clasica"), "es-1909");
  assert.equal(resolveEffectiveCorpusTarget("es", "intergeneracional"), "es");
  assert.equal(resolveEffectiveCorpusTarget("en", "clasica"), "en");

  const stateEs = { lang: "es-1909", register: "clasica" };
  const classicBtn = { hidden: false, style: { display: "" } };
  const mockDom = {
    getElementById: (id) => (id === "btnRegClasica" ? classicBtn : null),
  };

  const resEs = syncDiachronicRegisterOrthogonality(mockDom, stateEs);
  assert.equal(stateEs.lang, "es", "state.lang must remain canonical 'es' even in 'clasica' register");
  assert.equal(resEs.effectiveCorpusLang, "es-1909");
  assert.equal(classicBtn.hidden, false);

  const stateStp = { lang: "stp", register: "clasica" };
  const resStp = syncDiachronicRegisterOrthogonality(mockDom, stateStp);
  assert.equal(stateStp.lang, "stp");
  assert.equal(stateStp.register, "intergeneracional");
  assert.equal(resStp.effectiveCorpusLang, "stp");
  assert.equal(classicBtn.hidden, true);
  assert.equal(classicBtn.style.display, "", "D3-R6A: visibility controlled via .hidden without .style.display override");
});

test("D4-C+_and_D5-C+_80_blocks_zero_synthetic_AT_Bloque_and_66_book_diachronic_vectors", () => {
  const profilesPath = path.join(webDir, "data", "editorial_profiles.json");
  if (fs.existsSync(profilesPath)) {
    hydrateEditorialProfiles(readJson("data/editorial_profiles.json"));
  }
  assert.equal(CANONICAL_80_BLOCKS_CATALOG.length, 80);
  for (const blk of CANONICAL_80_BLOCKS_CATALOG) {
    assert.equal(
      String(blk.rangeLabel || "").includes("AT Bloque "),
      false,
      `Block ${blk.blockId} must not contain synthetic 'AT Bloque ': ${blk.rangeLabel}`,
    );
    assert.equal(
      String(blk.rangeLabel || "").includes("NT Bloque "),
      false,
      `Block ${blk.blockId} must not contain synthetic 'NT Bloque ': ${blk.rangeLabel}`,
    );
    assert.ok(String(blk.rangeLabel || "").length >= 4);
  }

  const diachronicPath = path.join(webDir, "data", "diachronic_register_es.json");
  if (fs.existsSync(diachronicPath)) {
    hydrateDiachronicRegister(readJson("data/diachronic_register_es.json"));
    if (Object.keys(BOOK_VECTORS_66).length > 0) {
      assert.equal(Object.keys(BOOK_VECTORS_66).length, 66);
      const revMetrics = computeAnalyticalRegisterMetrics("He aquí yo vengo pronto.", "REV.22.12");
      assert.ok(revMetrics.bookVector || revMetrics.baselineAudit);
    }
  }
});

test("R36_SLICE_110_relative_pdf_asset_urls_and_14_differentiated_print_profiles", () => {
  assert.equal(
    buildRelativePdfAssetUrl("/data/blocks/es/lectura-continua/B65.pdf"),
    "data/blocks/es/lectura-continua/B65.pdf",
  );
  assert.equal(
    buildRelativePdfAssetUrl("/data/full/es-2col-a4.pdf"),
    "data/full/es-2col-a4.pdf",
  );
  const manifest = readJson("downloads_manifest.json");
  const all15 = listAll14PrintEditionsForLang(manifest, "es");
  assert.equal(all15.length, 15);
  const printProfiles = all15.filter((e) => e.kind === "edition");
  assert.equal(printProfiles.length, 13);
  for (const p of printProfiles) {
    assert.equal(p.url.startsWith("/"), false, `Profile ${p.id} URL must be relative: ${p.url}`);
    assert.equal(
      p.profileUrl.includes("?profile="),
      false,
      `DEB-V2C-11: Static PDF must never spoof layout via ?profile= query param: ${p.profileUrl}`,
    );
    assert.equal(p.requiresLiveWorkerSynthesis, true, `Profile ${p.id} must use live Worker synthesis`);
    assert.equal(p.availabilityMode, "bimodal_client_print");
    assert.ok(p.profileUrl.startsWith("mostrador/tanda_print_worker.js?"));
    assert.equal(p.profileUrl.includes("editions-01"), false);
    assert.ok(p.summarySpec && p.summarySpec.includes("col") && p.summarySpec.includes("pt"));
  }
});

test("R37_SLICE_118_resolvePrintEditionPdfAssetUrl_syncPrintDrawerControls_and_imposition_preview", () => {
  assert.equal(
    resolvePrintEditionPdfAssetUrl("10_refugio_4_hojas", "es"),
    "obras/biblia/campo/refugio_4_hojas.pdf",
  );
  assert.equal(
    resolvePrintEditionPdfAssetUrl("11_checklist_80_bloques", "es"),
    "obras/biblia/campo/checklist_80_bloques.pdf",
  );
  for (const p of CANONICAL_14_PRINT_PROFILES) {
    const resolvedPath = resolvePrintEditionPdfAssetUrl(p.id, "es", p.paperSize, "B01");
    assert.equal(resolvedPath.startsWith("/"), false);
    assert.equal(resolvedPath.includes("editions-01"), false);
    assert.ok(
      fs.existsSync(resolveDiskAssetPath(resolvedPath.split("?")[0])),
      `Expected worker entrypoint on disk for ${p.id}: ${resolvedPath}`,
    );
  }

  const domControls = {
    kindleFontSizeSlider: { value: "" },
    kindleColumnSelector: { value: "" },
    kindlePaperFormatSelector: { value: "" },
    kindleOrientationSelector: { value: "" },
    bibleFoliationModeSelect: { value: "" },
    kindleBudgetOutput: { textContent: "" },
  };
  const mockDoc = {
    getElementById: (id) => domControls[id] || null,
  };
  const synced = syncPrintDrawerControlsFromEditionProfile("02_2col_pastoral", mockDoc);
  assert.equal(synced.columns, 2);
  assert.equal(synced.foliationMode, "single_sheet_20mm");
  assert.equal(domControls.kindleColumnSelector.value, "2");
  assert.equal(domControls.bibleFoliationModeSelect.value, "single_sheet_20mm");
  assert.ok(domControls.kindleBudgetOutput.textContent.includes("col"));

  const syncedBooklet = syncPrintDrawerControlsFromEditionProfile("03_3col_compacta", mockDoc);
  assert.equal(syncedBooklet.columns, 3);
  assert.equal(syncedBooklet.foliationMode, "saddle_stitch");
  assert.equal(domControls.bibleFoliationModeSelect.value, "saddle_stitch");

  const impHtml = renderImpositionAndLayoutPreviewHtml({ mode: "imposition", paper: "A4", pageCount: 16 });
  assert.match(impHtml, /data-print-preview-mode="imposition"/);
  assert.match(impHtml, /9\.215/);

  // 2-col A4..A3 active web print profiles resolve to distinct PDF paths (0 identical-path collisions)
  const resolvedPathsWeb = CANONICAL_14_PRINT_PROFILES.map((p) =>
    resolvePrintEditionPdfAssetUrl(p.id, "es", p.paperSize, "B01"),
  );
  const uniquePathsWeb = new Set(resolvedPathsWeb);
  assert.equal(
    uniquePathsWeb.size,
    CANONICAL_14_PRINT_PROFILES.length,
    `D4-HIG15: All ${CANONICAL_14_PRINT_PROFILES.length} active web print profiles must resolve to distinct PDF paths, got ${uniquePathsWeb.size}`,
  );
  assert.equal(CANONICAL_14_PRINT_PROFILES.some((p) => p.id === "11_braille_nemeth_b70"), false);
});









test("D8_R44_canonical_ordinal_is_exact_1_to_31102_and_drives_atomic_batches", async () => {
  const { canonicalOrdinalOf, canonicalRefOfOrdinal, CANONICAL_VERSIFICATION, CANONICAL_TOTAL_VERSES } = await import(
    "../../web/mostrador/canonical_versification.js"
  );
  const { resolveAtomicBatchForPassage } = await import("../../web/mostrador/drawer_workshop.js");
  const fs = await import("node:fs");
  const path = await import("node:path");
  const { fileURLToPath } = await import("node:url");
  const webDir = path.resolve(path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador"), "..");
  const catalog = JSON.parse(fs.readFileSync(path.join(webDir, "data", "catalog.json"), "utf8"));
  assert.deepEqual(CANONICAL_VERSIFICATION.book_order, catalog.book_order, "versificación embebida = catalog.json");
  assert.deepEqual({ ...CANONICAL_VERSIFICATION.verse_counts }, catalog.verse_counts);
  const expected = { "GEN 1 1": 1, "PSA 23 1": 14237, "MAT 1 1": 23146, "JHN 3 16": 26137, "ROM 8 28": 28145, "REV 22 21": 31102 };
  for (const [k, ord] of Object.entries(expected)) {
    const [b, c, v] = k.split(" ");
    assert.equal(canonicalOrdinalOf(b, Number(c), Number(v)), ord, k);
    assert.deepEqual(canonicalRefOfOrdinal(ord), { book: b, chapter: Number(c), verse: Number(v) });
  }
  assert.equal(CANONICAL_TOTAL_VERSES, 31102);
  assert.equal(canonicalOrdinalOf("GEN", 1, 32), null, "GEN 1 tiene 31 versículos");
  assert.equal(resolveAtomicBatchForPassage("GEN", 1, 1).batchId, "BLK-0001");
  assert.equal(resolveAtomicBatchForPassage("PSA", 23, 1).batchNumber, Math.floor((14237 - 1) / 25) + 1);
  assert.equal(resolveAtomicBatchForPassage("ROM", 8, 28).batchNumber, Math.floor((28145 - 1) / 25) + 1);
  assert.equal(resolveAtomicBatchForPassage("REV", 22, 21).batchId, "BLK-1245");
});

test("D8_R44_eco_preview_truncates_at_word_boundary", async () => {
  const { truncateAtWordBoundary, renderOfflineMeshEcoCardHtml } = await import("../../web/mostrador/offline_mesh.js");
  const gen128 =
    "Y los bendijo Dios, y les dijo: Fructificad y multiplicaos; llenad la tierra, y sojuzgadla, y señoread en los peces del mar, en las aves de los cielos, y en todas las bestias que se mueven sobre la tierra.";
  const cut = truncateAtWordBoundary(gen128, 120);
  assert.ok(cut.endsWith("…"));
  assert.ok(cut.length <= 121, `longitud ${cut.length}`);
  const lastWord = cut.slice(0, -1).split(" ").pop();
  assert.ok(gen128.split(/[\s,;:.]+/).includes(lastWord), `palabra cortada a la mitad: «${lastWord}»`);
  assert.equal(truncateAtWordBoundary("Jesús lloró.", 120), "Jesús lloró.");
  const html = renderOfflineMeshEcoCardHtml({
    activeLang: "es",
    activeVerseOrdinal: 27,
    activeVerseRef: "GEN.1.28",
    activeVerseText: gen128,
    uiLocale: "es",
  });
  assert.ok(!html.includes("llenad la tie»"), "la vista previa no debe cortar «tierra»");
});

test("R45_SLICE_179_live_canonical_block_B01_B80_is_selected_and_field_pdfs_exposed", async () => {
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const { renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");

  assert.equal(
    "CANONICAL_9_PLUS_2_EDITIONS_CATALOG" in dosisMod,
    false,
    "DEB-R45-04: CANONICAL_9_PLUS_2_EDITIONS_CATALOG must be deleted/unexported",
  );

  const epJson = readJson("data/editorial_profiles.json");
  dosisMod.hydrateEditorialProfiles(epJson);

  const blkGen = dosisMod.resolveCanonicalBlockCode("GEN", 1, 1);
  const blkPsa = dosisMod.resolveCanonicalBlockCode("PSA", 23, 1);
  const blkRev = dosisMod.resolveCanonicalBlockCode("REV", 22, 21);
  assert.equal(blkGen.blockCode, "B01");
  assert.ok(blkPsa.blockNumber > 1 && blkPsa.blockNumber < 80, `PSA 23 block=${blkPsa.blockCode}`);
  assert.equal(blkRev.blockCode, "B80");

  const els = new Map();
  const mkEl = (id) => {
    const el = {
      id,
      innerHTML: "",
      textContent: "",
      href: "",
      value: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
      addEventListener() { },
    };
    els.set(id, el);
    return el;
  };
  for (const id of ["linkDose2BlockPdf", "linkDose3FullBiblePdf", "printUnified13Plus2Host", "printFieldPdfsHost", "kindleBudgetOutput"]) {
    mkEl(id);
  }
  const targetDoc = { getElementById: (id) => els.get(id) || null };
  const state = {
    lang: "es",
    uiLocale: "en",
    book: "REV",
    chapter: 22,
    verse: 21,
    activePrintProfileId: "04_1col_letra_grande",
  };
  renderPrintDrawerPanelsSyncInDrawer({
    state,
    targetDoc,
    getEl: (id, d = targetDoc) => d.getElementById(id),
    hydratePrintDrawerPanels: () => { },
  });

  assert.equal(els.get("linkDose2BlockPdf").getAttribute("data-block-code"), "B80");
  assert.ok(
    els.get("linkDose2BlockPdf").getAttribute("data-dose-mode") === "wasm-on-demand" ||
    /^(?:data:application\/pdf;base64,|blob:)/.test(els.get("linkDose2BlockPdf").href),
  );
  const canonicalIds = CANONICAL_14_PRINT_PROFILES.map((p) => p.id);
  const canonicalTomls = new Set(CANONICAL_14_PRINT_PROFILES.map((p) => p.tomlPath).filter(Boolean));
  assert.equal(canonicalTomls.size, 13, "All 13 active web print profiles must map 1:1 to 13 distinct TOML files");
  const epRawIds = (epJson.print_profiles_14 || epJson.print_profiles || []).map((p) => p.id);
  assert.equal(epRawIds.length, 14);
  assert.equal(canonicalIds.length, 13);

  const unifiedHtml = els.get("printUnified13Plus2Host").innerHTML;
  assert.match(unifiedHtml, /<option value="04_1col_letra_grande" selected>/);
  const expectedRefugioBytes = fs.statSync(resolveDiskAssetPath("obras/biblia/campo/refugio_4_hojas.pdf")).size;
  const expectedChecklistBytes = fs.statSync(resolveDiskAssetPath("obras/biblia/campo/checklist_80_bloques.pdf")).size;
  assert.equal(epJson.field_pdfs.refugio_4_hojas.bytes, expectedRefugioBytes);
  assert.equal(epJson.field_pdfs.checklist_80_bloques.bytes, expectedChecklistBytes);
  const fieldHtml = els.get("printFieldPdfsHost").innerHTML;
  assert.match(`${unifiedHtml}\n${fieldHtml}`, /checklist_80_bloques\.pdf|refugio_4_hojas\.pdf/);
  assert.match(`${unifiedHtml}\n${fieldHtml}`, /B80|80/);
});


test("BIB_V2_19_planBimodalClientPrint_zero_240char_truncation_and_zero_false_es_redirects", async () => {
  const dosisMod = await import("../../web/mostrador/dosis.js");
  const { countPdfPages } = await import("../../web/mostrador/pdf_pages.js");
  const { runWorkerTandaJob } = await import("../../web/mostrador/tanda_print_worker.js");

  assert.equal(
    "synthesizeLiveChapterDose1PdfBytes" in dosisMod,
    false,
    "DEB-V2-17c: synthesizeLiveChapterDose1PdfBytes (.slice(0, 240) stub) must be physically removed",
  );

  // Cero redirecciones silenciosas a español ("es") para lenguas sin PDF precompilado
  for (const uncompiledLang of ["pt", "sw", "quz", "ar", "tlh"]) {
    const d2 = dosisMod.planDose2("B01", uncompiledLang, "2col-a4");
    assert.equal(d2.hasPrecompiledPdf, false);
    assert.equal(d2.url.includes("/es/"), false, `Uncompiled ${uncompiledLang} must never point to /es/: ${d2.url}`);
    const assetUrl = dosisMod.resolvePrintEditionPdfAssetUrl("02_2col_pastoral", uncompiledLang, "A4", "B01");
    assert.equal(assetUrl.includes("/es/"), false, `Profile asset URL for ${uncompiledLang} must never alias /es/: ${assetUrl}`);
  }

  // Capítulo largo de 31 versículos (> 4,000 caracteres) con saltillo O'dam U+A78C
  const longChapterVerses = {};
  for (let v = 1; v <= 31; v += 1) {
    longChapterVerses[String(v)] =
      `Versículo íntegro ${v} en lengua materna guꞌ xoiꞌkam kɨɨꞌ sin truncamiento a doscientos cuarenta caracteres para lectura comunitaria completa en papel.`;
  }

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(workspaceRoot, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const laneA = dosisMod.planBimodalClientPrint({
    dose: 1,
    lang: "quz",
    book: "GEN",
    chapter: 1,
    verse: 1,
    verses: longChapterVerses,
    sheets: 3,
    duplex: true,
    columns: 2,
    fontPt: 10.0,
    paper: "letter",
    wasmBytes,
    fontBytes,
  });
  assert.equal(laneA.lane, "A");
  assert.equal(laneA.truncated, false);
  assert.equal(laneA.verseCount, 31);
  assert.ok(laneA.emittedChars > 3500, `Expected >3500 emitted chars, got ${laneA.emittedChars}`);
  assert.match(laneA.printHtml, /@media print/);
  assert.match(laneA.printHtml, /Versículo íntegro 31/);

  const pdfAscii = new TextDecoder().decode(laneA.pdfBytes);
  assert.ok(pdfAscii.startsWith("%PDF-1.7"));
  assert.ok(pdfAscii.includes("/Font") && pdfAscii.includes("/ToUnicode") && pdfAscii.includes("xref") && pdfAscii.endsWith("%%EOF\n"));
  assert.ok(countPdfPages(laneA.pdfBytes) >= 1 && countPdfPages(laneA.pdfBytes) <= 12);

  // Carril B: Worker de Tandas Canónicas <= 50 páginas y techo < 14 MB RAM
  const progressEvents = [];
  const workerRes = await runWorkerTandaJob(
    {
      lang: "sw",
      book: "PSA",
      chapter: 119,
      verses: longChapterVerses,
      columns: 2,
      fontPt: 9.5,
      paper: "a4",
      maxPagesPerTanda: 50,
      wasmBytes: new Uint8Array(fs.readFileSync(path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm"))),
      fontBytes: new Uint8Array(fs.readFileSync(path.join(workspaceRoot, "assets", "fonts", "CharisSIL-Regular.ttf"))),
    },
    (ev) => progressEvents.push(ev),
  );
  assert.equal(workerRes.type, "tanda-complete");
  assert.ok(progressEvents.length >= 1);
  assert.ok(workerRes.peakRamBytes < 14 * 1024 * 1024);
  assert.ok(countPdfPages(workerRes.pdfBytes) >= 1 && countPdfPages(workerRes.pdfBytes) <= 50);
  const workerPdfStr = new TextDecoder().decode(workerRes.pdfBytes);
  assert.ok(
    workerPdfStr.includes("/FontFile2 6 0 R"),
    "SLICE-V2R-15: Worker tanda PDF must embed subsetted /FontFile2 via ekovoz_typeset_worker.wasm",
  );
});

test("SLICE_V2R_16_zero_http_404_across_all_14_editions_including_es1909_and_full_book_worker_doses", async () => {
  const { hydratePrintDrawerPanelsInDrawer, renderPrintDrawerPanelsSyncInDrawer } = await import("../../web/mostrador/drawer_print.js");
  const { createDataLayer } = await import("../../web/mostrador/data_layer.js");

  const makeMockDom = () => {
    const els = new Map();
    const mk = (id) => {
      const el = {
        id,
        href: "",
        innerHTML: "",
        textContent: "",
        attrs: {},
        setAttribute(k, v) { this.attrs[k] = String(v); },
        getAttribute(k) { return this.attrs[k] ?? null; },
        addEventListener() { },
      };
      els.set(id, el);
      return el;
    };
    for (const id of ["linkDose2BlockPdf", "linkDose3FullBiblePdf", "printUnified13Plus2Host", "printFieldPdfsHost", "kindleBudgetOutput"]) {
      mk(id);
    }
    return { els, doc: { getElementById: (id) => els.get(id) || null } };
  };

  for (const testLang of ["es", "en", "stp", "he", "grc", "es-1909", "pt", "kgv"]) {
    const { els, doc } = makeMockDom();
    renderPrintDrawerPanelsSyncInDrawer({
      state: {
        lang: testLang,
        effectiveCorpusLang: testLang,
        uiLocale: "es",
        book: "RUT",
        chapter: 1,
        verse: 1,
        lastNavResult: { chapter: { verses: { "1": "Texto íntegro de prueba editorial." } } },
      },
      targetDoc: doc,
      getEl: (id, d = doc) => d.getElementById(id),
      hydratePrintDrawerPanels: () => { },
    });
    const editions = listAll14PrintEditionsForLang(testLang, testLang, { uiLocale: "es", paperFormat: "a4" });
    assert.equal(editions.length, 15, `Expected 13+2 edition cards for ${testLang}`);
    assert.ok(els.get("printUnified13Plus2Host").innerHTML.includes("printEdition13Plus2Select"));
    for (const ed of editions) {
      const cleanRel = String(ed.tomlPath || ed.assetRelPath || "").split("?")[0];
      if (cleanRel) {
        assert.ok(
          fs.existsSync(resolveDiskAssetPath(cleanRel)),
          `Zero HTTP 404 violation for ${testLang}: missing ${cleanRel}`,
        );
      }
    }
  }

  // Hydrate full-book Dosis 2 and 50-page Bible tanda Dosis 3 for es-1909 from Frame 67 RLZ
  const diskSource = {
    async getBytes(rel) {
      const clean = String(rel || "").replace(/^\//, "");
      const p = resolveDiskAssetPath(clean);
      return fs.existsSync(p) ? new Uint8Array(fs.readFileSync(p)) : null;
    },
    async getRangeBytes(rel, start, end) {
      const all = await this.getBytes(rel);
      return all ? all.subarray(start, Math.min(all.byteLength, end + 1)) : null;
    },
    async getText(rel) {
      const b = await this.getBytes(rel);
      return b ? new TextDecoder().decode(b) : null;
    },
    async getJson(rel) {
      const t = await this.getText(rel);
      return t ? JSON.parse(t) : null;
    },
  };
  const dl = createDataLayer({ source: diskSource });
  const { els, doc } = makeMockDom();
  const state1909 = {
    lang: "es-1909",
    effectiveCorpusLang: "es-1909",
    uiLocale: "es",
    book: "RUT",
    chapter: 1,
    verse: 1,
    lastNavResult: { chapter: { verses: { "1": "Aconteció en los días que gobernaban los jueces." } } },
  };
  await hydratePrintDrawerPanelsInDrawer({
    state: state1909,
    dataLayer: dl,
    targetDoc: doc,
    getEl: (id, d = doc) => d.getElementById(id),
    hydratePrintDrawerPanels: () => { },
  });
  assert.ok(Array.isArray(state1909.fullBookVerses) && state1909.fullBookVerses.length >= 80, "RUT has 85 verses across 4 chapters");
  assert.ok(Array.isArray(state1909.bibleTandaVerses) && state1909.bibleTandaVerses.length > state1909.fullBookVerses.length);
  assert.equal(els.get("linkDose2BlockPdf").getAttribute("data-tanda-scope"), "full-book");
  assert.equal(els.get("linkDose3FullBiblePdf").getAttribute("data-tanda-scope"), "bible-tanda-50p");
  assert.notEqual(els.get("linkDose2BlockPdf").href, els.get("linkDose3FullBiblePdf").href);
});

test("root mostrador entrypoint exports have non-empty contracts across sibling modules", async () => {
  const bc = await import("../../web/mostrador/bridge_and_chapter.js");
  const dl = await import("../../web/mostrador/data_layer.js");
  const ds = await import("../../web/mostrador/dosis.js");
  const i18n = await import("../../web/mostrador/i18n.js");
  const lf = await import("../../web/mostrador/lang_funnel.js");
  const mj = await import("../../web/mostrador/mejorar.js");
  const rf = await import("../../web/mostrador/reference.js");
  const sb = await import("../../web/mostrador/stage_dom_bindings.js");
  assert.ok(bc.POETIC_BOOKS && typeof bc.syncOrthographyPillsVisibilityInDom === "function" && typeof bc.toUnicodeSuperscript === "function" && bc.REGIONAL_BRIDGE_LANGUAGES_10 !== null);
  assert.equal(typeof dl.createFetchSource, "function");
  assert.equal(typeof ds.stealthNeutralFilenameWeb, "function");
  assert.ok(typeof i18n.pseudoLocalizeCatalog === "function" && typeof i18n.localizeWorkChromeLabels === "function");
  assert.ok(lf.GEOGRAPHIC_MACRO_REGIONS && typeof lf.suggestLayer0Languages === "function");
  assert.ok(mj.CRDT_WAL_SEMILATTICE && mj.PATCH_JOURNAL_LOCK_P2 && mj.ROOT_NOTES_STP && mj.STP_LEDGER_SUMMARY && mj.IMPROVE_I18N_FALLBACKS && mj.IMPROVE_I18N_FALLBACKS_ES);
  assert.ok(typeof rf.normalizeBookAliasToken === "function" && typeof rf.resolveBookCodeByAliasOrName === "function");
  assert.equal(typeof sb.bindStageDomEvents, "function");
});

test("SLICE_V2C_13_16_canonical_macro_tandas_80_blocks_bijection_and_live_1col_3col_worker_synthesis", () => {
  assert.equal(CANONICAL_16_MACRO_TANDAS.length, 16);
  const coveredBlocks = CANONICAL_16_MACRO_TANDAS.flatMap((mt) => mt.blockIds);
  assert.equal(coveredBlocks.length, 80);
  assert.equal(new Set(coveredBlocks).size, 80, "16 Macro-Tandas must partition BLK-001..BLK-080 bijectively");
  assert.equal(coveredBlocks[0], "BLK-001");
  assert.equal(coveredBlocks[79], "BLK-080");
  for (const mt of CANONICAL_16_MACRO_TANDAS) {
    assert.equal(mt.maxSheetsPerSignature, 8);
    assert.equal(mt.creepWithinBound, true);
    assert.ok(mt.maxCreepMm > 0 && mt.maxCreepMm <= 2.45);
    assert.equal(mt.workerRamSafeUnder14Mb, true);
  }
  assert.equal(resolveMacroTandaForBlock(1).macroTandaId, "MT-01");
  assert.equal(resolveMacroTandaForBlock("B80").macroTandaId, "MT-16");

  const seqPlan = planSequential16MacroTandasGeneration({ lang: "es", columns: 3, fontPt: 8.5, paper: "a4" });
  assert.equal(seqPlan.length, 16);
  assert.equal(seqPlan[0].columns, 3);
  assert.equal(seqPlan[15].macroTandaId, "MT-16");

  const selectorHtml = renderCanonical16MacroTandasSelectorHtml({ activeMacroTandaNumber: 13, lang: "stp", columns: 1, fontPt: 13.5 });
  assert.match(selectorHtml, /data-macro-tandas-count="16"/);
  assert.match(selectorHtml, /data-active-macro-tanda="MT-13"/);
  assert.match(selectorHtml, /id="btnGenerateAll16MacroTandas"/);
  assert.doesNotMatch(selectorHtml.split("<details")[0], /\bMacro-Tandas\b/);

  assert.equal(requiresLiveGeometrySynthesis({ columns: 1, fontPt: 10.5 }), true);
  assert.equal(requiresLiveGeometrySynthesis({ columns: 3, fontPt: 8.0 }), true);
  assert.equal(requiresLiveGeometrySynthesis({ columns: 2, fontPt: 12.0 }), true);
  assert.equal(requiresLiveGeometrySynthesis({ columns: 2, fontPt: 9.5 }), false);

  const syncedLive1Col = syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      book: "MAT",
      chapter: 5,
      verse: 3,
      columns: 1,
      fontSizePt: 13.5,
      activeMacroTandaNumber: 13,
      lastNavResult: { chapter: { verses: { "3": "Felices los que reconocen su necesidad espiritual." } } },
    },
  });
  assert.equal(syncedLive1Col.mode, "bimodal-tanda", "1col/13.5pt on es must synthesize live via Worker instead of static 2col PDF");
  assert.equal(syncedLive1Col.macroTandaId, "MT-13");
});

test("D3-V2D (GAP-01): resolveFederatedAssetUrl + single memoized RFC 8305 HEAD probe + auto-healing without losing User Gesture", async () => {
  const {
    getCachedFederationReachability,
    probeFederationShardReachabilityOnce,
    resolveFederatedAssetUrl,
    syncDose2AndDose3LinksForActiveLang,
  } = await import("../../web/mostrador/dosis.js");

  // 1) Meta tag resolution
  const mockDocWithMeta = {
    querySelector(sel) {
      if (sel === 'meta[name="ekovoz-federation-base"]') {
        return { getAttribute: (k) => (k === "content" ? "https://fed.ekovoz.org/v2/" : "") };
      }
      return null;
    },
  };
  assert.equal(
    resolveFederatedAssetUrl("packs-mirror", "data/packs/es.ekpack", mockDocWithMeta),
    "https://fed.ekovoz.org/v2/packs-mirror/data/packs/es.ekpack",
  );

  // 2) Global EKOVOZ_FEDERATION_BASE_URL override
  const prevBase = globalThis.EKOVOZ_FEDERATION_BASE_URL;
  try {
    globalThis.EKOVOZ_FEDERATION_BASE_URL = "https://mirror.ekovoz.org/shards/";
    assert.equal(
      resolveFederatedAssetUrl("packs-01", "es.ekpack"),
      "https://mirror.ekovoz.org/shards/packs-01/es.ekpack",
    );
  } finally {
    if (prevBase === undefined) delete globalThis.EKOVOZ_FEDERATION_BASE_URL;
    else globalThis.EKOVOZ_FEDERATION_BASE_URL = prevBase;
  }

  // 3) Memoized HEAD probe: 14 queries -> strictly 1 network call
  let headCalls200 = 0;
  const mockFetch200 = async (_url, opts) => {
    assert.equal(opts?.method, "HEAD");
    headCalls200 += 1;
    return { ok: true, status: 200 };
  };
  const firstOk = await probeFederationShardReachabilityOnce({
    fetchImpl: mockFetch200,
    forceRefresh: true,
  });
  assert.equal(firstOk, true);
  assert.equal(getCachedFederationReachability(), true);
  for (let i = 0; i < 14; i += 1) {
    const cached = await probeFederationShardReachabilityOnce({ fetchImpl: mockFetch200 });
    assert.equal(cached, true);
  }
  assert.equal(headCalls200, 1, "Must execute strictly 1 HEAD probe across 14+ queries");

  // 4) Standalone 404 -> preventive auto-healing to live bimodal-tanda PDF Data-URI
  let headCalls404 = 0;
  const mockFetch404 = async () => {
    headCalls404 += 1;
    return { ok: false, status: 404 };
  };
  const standaloneReachable = await probeFederationShardReachabilityOnce({
    fetchImpl: mockFetch404,
    forceRefresh: true,
  });
  assert.equal(standaloneReachable, false);
  assert.equal(headCalls404, 1);

  const syncedStandalone = syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: false,
      lastNavResult: { chapter: { verses: { "1": "En el principio creó Dios los cielos y la tierra." } } },
    },
  });
  assert.equal(syncedStandalone.mode, "bimodal-tanda");
  assert.ok(
    syncedStandalone.dose2Href === "#" ||
    /^data:application\/pdf;base64,/.test(syncedStandalone.dose2Href),
  );
  assert.ok(
    syncedStandalone.dose3Href === "#" ||
    /^data:application\/pdf;base64,/.test(syncedStandalone.dose3Href),
  );
  const workerStandalonePdf = new TextEncoder().encode("%PDF-1.7\n%%EOF\n");
  const syncedHydratedStandalone = syncDose2AndDose3LinksForActiveLang({
    state: {
      lang: "es",
      book: "GEN",
      chapter: 1,
      verse: 1,
      federationReachable: false,
      dose2WorkerPdfBytes: workerStandalonePdf,
      dose3WorkerPdfBytes: workerStandalonePdf,
      lastNavResult: { chapter: { verses: { "1": "En el principio creó Dios los cielos y la tierra." } } },
    },
  });
  assert.match(syncedHydratedStandalone.dose2Href, /^data:application\/pdf;base64,/);
  assert.match(syncedHydratedStandalone.dose3Href, /^data:application\/pdf;base64,/);

  // Restore cached state to reachable so subsequent tests see default behavior
  await probeFederationShardReachabilityOnce({ fetchImpl: mockFetch200, forceRefresh: true });
});

test("D5-R7 (SLICE-R7A-07): DEFAULT_PRINT_CONFIG SSOT A4 y 9.5pt en 02_2col_pastoral", async () => {
  const { DEFAULT_PRINT_CONFIG } = await import("../../web/mostrador/dosis_profiles_schema.js");
  assert.equal(DEFAULT_PRINT_CONFIG.paperSize, "A4");
  assert.equal(DEFAULT_PRINT_CONFIG.paperFormat, "a4");
  assert.equal(DEFAULT_PRINT_CONFIG.fontPt, 9.5);
  assert.equal(DEFAULT_PRINT_CONFIG.columns, 2);
  const pastoral = CANONICAL_9_TOML_PROFILES.find((p) => p.id === "02_2col_pastoral");
  assert.ok(pastoral, "02_2col_pastoral debe existir en CANONICAL_9_TOML_PROFILES");
  assert.equal(pastoral.fontPt, 9.5);
  const schemaPath = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador/dosis_profiles_schema.js");
  const schemaSrc = fs.readFileSync(schemaPath, "utf8");
  assert.match(schemaSrc, /id:\s*"02_2col_pastoral"[\s\S]*?paperSize:\s*DEFAULT_PRINT_CONFIG\.paperSize/);
});

test("SLICE_EKO_EXIT_08: drawer_print stays <750 LOC and auto-resolves Grambank typology", async () => {
  const drawerPrintSrc = fs.readFileSync(path.join(here, "drawer_print.js"), "utf8");
  assert.ok(drawerPrintSrc.split(/\r?\n/).length < 750);
  assert.match(drawerPrintSrc, /data-print-progressive",\s*"2-step"/);
  const { ensureDirectEditionsAndGrambankControls } = await import("../../web/mostrador/print_config_projector.js");
  const bar = { id: "direct14Plus2EditionBar", innerHTML: "", className: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); } };
  const state = { lang: "stp", uiLocale: "es", columns: 1, fontSizePt: 10.5, paperFormat: "a4" };
  ensureDirectEditionsAndGrambankControls({
    state, targetDoc: { createElement: () => bar },
    getEl: (id) => (id === "bibleKindleConfigurator" ? { appendChild() { } } : id === "direct14Plus2EditionBar" ? bar : null),
  });
  assert.equal(bar.attrs["data-auto-typology"], "true");
  assert.ok(state.activeBranchId && state.activeTypologyId);
});

test("SLICE_EKO_HIG3_08: pocket_refuge and field kits surfaced cleanly without wrapper clutter", () => {
  const src = fs.readFileSync(path.join(here, "drawer_print.js"), "utf8");
  assert.ok(POCKET_REFUGE_4_SHEETS_SPEC.anchors.length >= 4 && /renderFieldRefugeAndChecklistHtml|renderStaticPdfPortalsHtml/.test(src));
});

test("SLICE_MA_B01_B02: Step 1 Print has 1 primary CTA + 13+2/05_interlineal + Braille->18pt note, Step 2 absorbs 3. Calidad Sauvola", async () => {
  const html = fs.readFileSync(path.resolve(here, "../index.html"), "utf8");
  const { renderUnified13Plus2SelectorHtml } = await import("../../web/mostrador/print_unified_options.js");
  const { formatPhotocopyPassageScopeNote } = await import("../../web/mostrador/print_work_and_photocopy.js");

  assert.doesNotMatch(html, /id="btnPrintSubtabStationery"/, "DEBRIS-RC-01: ghost tab 3. Calidad must stay removed");
  assert.match(html, /id="photocopyResilienceUnifiedSection"[^>]*data-print-subtab-panel="imposition"/);
  assert.equal((html.match(/id="btnDose1Sheets"[^>]*class="ek-btn-primary/g) || []).length, 1);

  const selHtml = renderUnified13Plus2SelectorHtml({
    state: { activePrintProfileId: "05_interlineal_estudio" },
    archiveFullEditions: { total_editions: 6 },
    uiLocale: "es",
  });
  assert.match(selHtml, /value="05_interlineal_estudio"/);
  assert.doesNotMatch(selHtml, /11_braille_nemeth_b70|diseño web|Archive\.org/);
  assert.match(selHtml, /13_baja_vision_18pt/);
  assert.match(selHtml, /Alta visibilidad: letra grande \(18 pt\)/);
  assert.match(formatPhotocopyPassageScopeNote({ book: "MAT", chapter: 5, verse: 6, uiLocale: "es" }), /MAT 5:6/);
});
