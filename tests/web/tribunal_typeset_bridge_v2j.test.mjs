// ============================================================================
// tests/web/tribunal_typeset_bridge_v2j.test.mjs — Split suite keeping tribunal_typeset_bridge.test.mjs < 950 LOC
// ============================================================================

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("SLICE_EKO_V2J_01_12_streamed_xref_startxref_booklet4n_and_disk_sauvola_otto", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const { evaluateOpticalSauvolaPhotocopyOracle, rasterizeTrueTypeGlyphsFromSfntBytes } = await import(
    "../../web/mostrador/sauvola_canvas_oracle.js"
  );
  const { hydratePrintDrawerPanelsInDrawer } = await import("../../web/mostrador/drawer_print.js");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const boldFontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Bold-Subset.ttf")));

  const verses180 = {};
  for (let v = 1; v <= 180; v += 1) {
    verses180[String(v)] = `En el principio creó Dios los cielos y la tierra, versículo real ${v}.`;
  }

  for (const bookletMode of [false, true]) {
    const job = await workerMod.runWorkerTandaJob({
      lang: "es",
      book: "GEN",
      chapter: 1,
      verses: verses180,
      columns: 2,
      fontPt: 9.5,
      paper: "a4",
      orientation: "portrait",
      booklet4n: bookletMode,
      maxPagesPerTanda: 2,
      includeBoldFont: true,
      wasmBytes,
      fontBytes,
      boldFontBytes,
    });
    assert.equal(job.type, "tanda-complete");
    assert.equal(job.streamingSessionUsed, true);
    const pdfStr = new TextDecoder("latin1").decode(job.pdfBytes);
    const m = pdfStr.match(/startxref\s+(\d+)\s+%%EOF/);
    assert.ok(m, `Missing startxref in booklet4n=${bookletMode} PDF`);
    const xrefOff = Number(m[1]);
    assert.equal(
      pdfStr.slice(xrefOff, xrefOff + 4),
      "xref",
      `startxref (${xrefOff}) must point to exact xref keyword without +15B drift (booklet4n=${bookletMode}, got ${JSON.stringify(pdfStr.slice(xrefOff, xrefOff + 16))})`,
    );
  }

  const rasterTtf = rasterizeTrueTypeGlyphsFromSfntBytes(fontBytes, "Dios", { dpi: 300 });
  assert.ok(rasterTtf && rasterTtf.grayPixels instanceof Uint8Array && rasterTtf.grayPixels.length > 0);
  assert.equal(rasterTtf.source, "sfnt_ttf_300dpi");
  const oracle = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.25,
    dpi: 300,
    lang: "es",
    text: "En el principio creó Dios los cielos y la tierra.",
    ttfBytes: fontBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(oracle.wcagPassAaa, true);

  const sauvolaSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "sauvola_canvas_oracle.js"), "utf8");
  assert.ok(sauvolaSrc.includes("0x4f54544f"), "sauvola_canvas_oracle must support OTTO (CFF) SFNT fonts");

  const zstFontPath = path.resolve(WEB_DIR, "..", "packs", "fonts", "CharisSIL-Regular.ttf.zst");
  const zstFontBytes = new Uint8Array(fs.readFileSync(zstFontPath));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerWasmMod = {
    exports: new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports,
  };
  const mockState = { lang: "es", book: "GEN", chapter: 1, verse: 1, federationReachable: false };
  await hydratePrintDrawerPanelsInDrawer({
    state: mockState,
    dataLayer: {
      async loadBytes(rel) {
        return rel.endsWith(".ttf.zst") ? zstFontBytes : null;
      },
      async loadWasmModule(name) {
        return name === "ekovoz_player_wasm" ? playerWasmMod : null;
      },
    },
    targetDoc: {},
    getEl: () => null,
  });
  assert.ok(
    mockState.activePrintTtfBytes instanceof Uint8Array && mockState.activePrintTtfBytes.byteLength > 100000,
    "hydratePrintDrawerPanelsInDrawer must fall back to packs/fonts/CharisSIL-Regular.ttf.zst via Zstd decompression",
  );
});

test("SLICE_EKO_V2K_21_b70_zero_copy_blobparts_interlineal_bilingual_and_macro_tanda_reset", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const { resolveEditionSubstrateForProfile, hydratePrintDrawerPanelsInDrawer } = await import(
    "../../web/mostrador/drawer_print.js"
  );

  assert.equal(workerMod.encodePaperFormatCode("b70", "portrait"), 4);
  assert.equal(workerMod.encodePaperFormatCode("braille_b70", "portrait"), 4);
  assert.equal(workerMod.encodePaperFormatCode("b70", "landscape"), 0x84);

  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");
  assert.equal(
    /executeWasmStreamingPdfSession[\s\S]*?const fullPdf = concatUint8Chunks/.test(workerSrc),
    false,
    "executeWasmStreamingPdfSession must not eagerly concatenate blobParts chunks",
  );

  // 06_bilingue_paralela reads state.lastBridgeChapter (not state.lastNavResult.bridgeChapter) and never emits fake [EN] duplicate
  const bilingualSub = await resolveEditionSubstrateForProfile("06_bilingue_paralela", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: {
      lastNavResult: { chapter: { verses: { 1: "En el principio creó Dios los cielos y la tierra." } } },
      lastBridgeChapter: { verses: { 1: "In the beginning God created the heaven and the earth." } },
      lastBridgeLang: "en",
    },
  });
  assert.equal(bilingualSub.bridgeVerses.length, 1);
  assert.equal(bilingualSub.bridgeVerses[0].text, "In the beginning God created the heaven and the earth.");

  const noFakeBridgeSub = await resolveEditionSubstrateForProfile("06_bilingue_paralela", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: {
      lastNavResult: { chapter: { verses: { 1: "En el principio creó Dios los cielos y la tierra." } } },
    },
  });
  assert.equal(noFakeBridgeSub.bridgeVerses, null);

  // 05_interlineal_estudio reads state.lastNavResult.matrix and preserves all > 12 tokens without slice truncation
  const twentyTokens = Array.from({ length: 20 }, (_, i) => [1, `tok${i + 1}`, `lem${i + 1}`, `H${100 + i}`, "N", "", `gloss${i + 1}`, `glosa${i + 1}`]);
  const interlinearSub = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: {
      lastNavResult: {
        chapter: { verses: { 1: "Versículo completo de prueba" } },
        matrix: { rows: twentyTokens },
      },
    },
  });
  assert.ok(interlinearSub.verses[0].text.includes("[tok20|"), "05_interlineal_estudio must not truncate tokens at .slice(0, 12)");

  // generateFull66BookBible resets cleanly only after hydratePrintDrawerPanelsInDrawer completes
  const mockMacroState = {
    lang: "es",
    book: "GEN",
    chapter: 1,
    verse: 1,
    federationReachable: false,
    generateFull66BookBible: true,
    fullBible16MacroTandasPlan: Array.from({ length: 16 }, (_, idx) => ({
      macroTandaNumber: idx + 1,
      booksIncluded: ["GEN"],
    })),
  };
  await hydratePrintDrawerPanelsInDrawer({
    state: mockMacroState,
    dataLayer: null,
    targetDoc: {},
    getEl: () => null,
  });
  assert.equal(mockMacroState.generateFull66BookBible, false);
});

test("SLICE_EKO_V2I_10_zero_type3_rectangles_blobparts_f3_bold_and_a3_folio_landscape", async () => {
  const bimodalSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "bimodal_tanda_print.js"), "utf8");
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "tanda_print_worker.js"), "utf8");
  assert.equal(
    bimodalSrc.includes("70 60 360 560 re S"),
    false,
    "DEBRIS-V2I-01: Empty Type3 rectangle 70 60 360 560 re S must be physically purged",
  );
  assert.equal(
    bimodalSrc.includes("buildEmbeddedType3VectorSeedPdf"),
    false,
    "DEBRIS-V2I-01: buildEmbeddedType3VectorSeedPdf must be physically purged",
  );
  assert.equal(
    bimodalSrc.includes("hersheyGlyphStrokeOps") || bimodalSrc.includes("buildDistinctHersheyStrokeFallbackPdf"),
    false,
    "DEB-V2LB-04: Hershey Type3 fallback must be physically purged from bimodal_tanda_print.js",
  );
  assert.equal(
    bimodalSrc.includes("/Subtype /Type3"),
    false,
    "DEB-V2LB-04: Zero /Subtype /Type3 operators may remain in bimodal_tanda_print.js",
  );
  assert.equal(
    workerSrc.includes("tandas[0]?.pdfBytes"),
    false,
    "DEBRIS-V2I-04: Silent fallback discarding tandas[1..N] must be physically purged",
  );

  const bimodalMod = await import("../../web/mostrador/bimodal_tanda_print.js");
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");

  assert.equal(workerMod.encodePaperFormatCode("a4", "portrait"), 0);
  assert.equal(workerMod.encodePaperFormatCode("letter", "portrait"), 1);
  assert.equal(workerMod.encodePaperFormatCode("a3", "portrait"), 2);
  assert.equal(workerMod.encodePaperFormatCode("folio", "portrait"), 3);
  assert.equal(workerMod.encodePaperFormatCode("a4", "landscape"), 0x80);
  assert.equal(workerMod.encodePaperFormatCode("a3", "landscape"), 0x82);

  assert.throws(
    () =>
      bimodalMod.typesetTandaPdfBytes({
        lang: "ar",
        book: "GEN",
        chapter: 1,
        paper: "a3-landscape",
        versesMap: { "1": "في البدء خلق الله السماوات والأرض" },
        wasmBytes: null,
        fontBytes: null,
      }),
    (err) => err && err.code === "ERR_WASM_TYPESET_REQUIRED",
    "DEB-V2LB-04: Calling typesetTandaPdfBytes without cached/passed font+WASM must throw ERR_WASM_TYPESET_REQUIRED (no Hershey fallback)",
  );

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const boldFontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Bold-Subset.ttf")));

  const syncPdf = bimodalMod.typesetTandaPdfBytes({
    lang: "es",
    book: "GEN",
    chapter: 1,
    paper: "a3-landscape",
    versesMap: { "1": "AiW Principio con OpenType real" },
    wasmBytes,
    fontBytes,
  });
  const syncAscii = new TextDecoder().decode(syncPdf);
  assert.equal(syncAscii.includes("70 60 360 560 re S"), false);
  assert.equal(syncAscii.includes("/Subtype /Type3"), false);
  assert.match(syncAscii, /\/FontFile2/);
  assert.match(syncAscii, /\/MediaBox \[0 0 1190\.55 841\.89\]/);

  const contoursRaw = workerMod.extractGlyphContoursWithWorkerWasm(fontBytes, "á".codePointAt(0), wasmBytes);
  assert.ok(contoursRaw instanceof Uint8Array && contoursRaw.byteLength >= 32, "Composite glyph á contours must extract via Worker WASM");

  const verses150 = {};
  for (let v = 1; v <= 150; v += 1) {
    verses150[String(v)] = `En el principio creó Dios los cielos y la tierra, versículo íntegro ${v}.`;
  }
  const streamedJob = await workerMod.runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: verses150,
    columns: 2,
    fontPt: 9.5,
    paper: "a3",
    orientation: "landscape",
    maxPagesPerTanda: 2,
    includeBoldFont: true,
    wasmBytes,
    fontBytes,
    boldFontBytes,
  });
  assert.equal(streamedJob.type, "tanda-complete");
  assert.equal(streamedJob.streamingSessionUsed, true);
  assert.ok(Array.isArray(streamedJob.blobParts) && streamedJob.blobParts.length >= 3, "Must stream per-tanda chunks + tail in blobParts[]");
  assert.ok(streamedJob.peakRamBytes <= 8 * 1024 * 1024, `Expected <= 8 MiB peak RAM, got ${streamedJob.peakRamBytes}`);
  const streamedAscii = new TextDecoder().decode(streamedJob.pdfBytes);
  assert.match(streamedAscii, /\/MediaBox \[0 0 1190\.55 841\.89\]/, "A3 Landscape MediaBox must be honored by WASM kernel");
  assert.match(streamedAscii, /\/F3 13 0 R/, "Bold font /F3 must be embedded once in Resources");
});

test("SLICE_EKO_V2LB_10_braille_b70_wasm_emits_marburg_vector_circles_zero_tofu", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const brailleJob = await workerMod.runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    verses: [
      {
        ref: "GEN 1:1",
        text: "⠠⠑⠝⠀⠑⠇⠀⠏⠗⠊⠝⠉⠊⠏⠊⠕ — En el principio [BRF: GEN #A3A ,EN EL PRINCIPIO]",
      },
    ],
    columns: 1,
    fontPt: 16.0,
    paper: "b70",
    orientation: "portrait",
    maxPagesPerTanda: 2,
    includeBoldFont: false,
    wasmBytes,
    fontBytes,
  });
  assert.equal(brailleJob.type, "tanda-complete");
  assert.ok(brailleJob.pdfBytes instanceof Uint8Array && brailleJob.pdfBytes.byteLength > 800);
  const { inflateRawSync, inflateSync } = await import("node:zlib");
  const rawStr = Buffer.from(brailleJob.pdfBytes).toString("latin1");
  let pageStreams = "";
  for (const match of rawStr.matchAll(/stream\r?\n([\s\S]*?)\r?\nendstream/g)) {
    const chunkBuf = Buffer.from(match[1], "latin1");
    for (const inflateFn of [inflateSync, inflateRawSync]) {
      try {
        const dec = inflateFn(chunkBuf).toString("latin1");
        if (!dec.includes("begincodespacerange")) {
          pageStreams += dec;
        }
        break;
      } catch {
        // Non-deflated font or binary stream
      }
    }
  }
  assert.match(pageStreams, / c h f\n/, "B70 Braille WASM PDF must emit Marburg filled raised dots");
  assert.match(pageStreams, / c h S\n/, "B70 Braille WASM PDF must emit subtle Marburg guide dots");
  assert.equal(pageStreams.includes("<0000>"), false, "B70 Braille WASM PDF must emit 0 <0000> GID-0 tofu in page streams");
});

test("SLICE_EKO_V2LEA_12_all_edition_specs_propagate_and_saddle_stitch_imposition_plans", async () => {
  const workerMod = await import("../../web/mostrador/tanda_print_worker.js");
  const { computeSaddleStitchImpositionPlan } = await import("../../web/mostrador/print_imposition_and_duplex_svg.js");
  const { buildEditionRenderSpecBytes16 } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { CANONICAL_14_PLUS_2_EDITIONS_CATALOG } = await import("../../web/mostrador/dosis_profiles_schema.js");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));

  for (const ed of CANONICAL_14_PLUS_2_EDITIONS_CATALOG.filter((e) => e.id !== 11)) {
    const res = await workerMod.runWorkerTandaJob({
      lang: "es",
      book: "GEN",
      chapter: 1,
      verses: [{ ref: "GEN 1:1", text: "En el principio creó Dios los cielos y la tierra con sabiduría." }],
      editionId: ed.id,
      columns: ed.columns,
      fontPt: ed.fontPt,
      paper: ed.paperSize || "a4",
      maxPagesPerTanda: 2,
      wasmBytes,
      fontBytes,
    });
    assert.equal(res.type, "tanda-complete", `Edition ${ed.id} must complete via WASM`);
    assert.ok(res.editionSpecBytes16 instanceof Uint8Array && res.editionSpecBytes16.byteLength === 16);
    assert.equal(res.editionSpecBytes16[0], buildEditionRenderSpecBytes16(ed.id)[0]);
  }

  const plan = computeSaddleStitchImpositionPlan(16);
  assert.equal(plan.sheets.length, 4);
  assert.deepEqual(plan.sheets[0].front, [16, 1]);
  assert.deepEqual(plan.sheets[0].back, [2, 15]);
});

test("SLICE_EKO_RC18_RC19: Contour preview reserved[0] flags, WASM contours, and bicanonical LXX<->MT + 1909 diff", async () => {
  const { packEditionRenderSpecExtFlags, renderGlyphContourSampleToCanvas, renderPrintContourPreviewSectionHtml } = await import("../../web/mostrador/print_page_contour_preview.js");
  const { buildEditionRenderSpecBytes16 } = await import("../../web/mostrador/dosis_editions_catalog.js");
  const { renderStudyBicanonicalAndDiachronicPanelHtml } = await import("../../web/mostrador/study_bicanonical_and_diachronic.js");
  const { hydrateStudyDrawerPanel } = await import("../../web/mostrador/drawer_study.js");

  const extMask = packEditionRenderSpecExtFlags({ outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(extMask, 3);
  const specBytes = buildEditionRenderSpecBytes16(2, { outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(specBytes[14], 3, "reserved[0] must pack OUTLINE_BOOKMARKS | KNUTH_PLASS_STRICT");

  const workerWasm = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador", "ekovoz_typeset_worker.wasm")));
  const workerExports = new WebAssembly.Instance(new WebAssembly.Module(workerWasm), {}).exports;
  const charisBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const canvasOps = [];
  const mockCanvas = {
    width: 240,
    height: 140,
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getContext() {
      return {
        clearRect() { }, fillRect() { }, strokeRect() { }, beginPath() { }, closePath() { }, fill() { },
        moveTo(x, y) { canvasOps.push(["M", x, y]); },
        lineTo(x, y) { canvasOps.push(["L", x, y]); },
        quadraticCurveTo() { canvasOps.push(["Q"]); },
        bezierCurveTo() { },
      };
    },
  };
  const contourRes = renderGlyphContourSampleToCanvas(mockCanvas, { sampleText: "A", wasmExports: workerExports, fontBytes: charisBytes, fontPt: 11, columns: 2, outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(contourRes.mode, "wasm-contours");
  assert.ok(contourRes.contourOpsCount > 5 && canvasOps.length > 5);
  assert.match(renderPrintContourPreviewSectionHtml({ outlineBookmarks: true }), /chkPrintOutlineBookmarks/);

  const panelHtml = renderStudyBicanonicalAndDiachronicPanelHtml({ book: "PSA", chapter: 23, verse: 1, verseText: "Jehová es mi pastor; mas vosotros oíd aquesto.", uiLocale: "es" });
  assert.match(panelHtml, /data-lxx-diverged="true"/);
  assert.match(panelHtml, /PSA\.22\.1|VRS-PSA/);
  assert.match(panelHtml, /id="studyDiachronic1909VsActualCard"/);
  const diachronicEl = { innerHTML: "" };
  await hydrateStudyDrawerPanel({
    state: { lang: "es", uiLocale: "es", book: "PSA", chapter: 23, verse: 1, surfacePlane: "editorial", lastNavResult: { chapter: { verses: { 1: "Jehová es mi pastor." } } } },
    dataLayer: { loadMatrixChapter: async () => ({ rows: [] }) },
    loadStudyModule: () => import("../../web/mostrador/estudio.js"),
    targetDoc: {},
    getEl: (id) => (id === "diachronicRegisterAuditPanel" ? diachronicEl : null),
  });
  assert.match(panelHtml, /studyBicanonicalDiachronicPanel/);
  assert.equal(typeof diachronicEl.innerHTML, "string");
});
