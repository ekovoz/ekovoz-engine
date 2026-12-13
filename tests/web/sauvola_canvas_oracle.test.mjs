// ============================================================================
// tests/web/sauvola_canvas_oracle.test.mjs — Suite determinista de SLICE-V2C-14 (D9B+ / DEB-V2C-09)
// Paridad bit a bit Shafait Float64Array O(1)/px vs Sauvola O(W^2), topología de Euler por bit-quads 2×2 de Gray,
// degradación de Kanungo, presupuesto < 1.5 ms y purga total de la fórmula lineal en drawer_print.js.
// ============================================================================

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  binarizeSauvolaShafaitIntegral,
  computeEulerCharacteristic8GrayLut,
  convolveXerographicMtfGaussian,
  evaluateOpticalSauvolaPhotocopyOracle,
  filterEphemeralSubpixelIslands1px,
  rasterizeTypographicSpecimenGrayscale,
} from "../../web/mostrador/sauvola_canvas_oracle.js";
import {
  renderEditorialGraphicsAndPrintSpecsCard,
  simulateKanungoSauvolaGeneration,
} from "../../web/mostrador/drawer_print.js";

function binarizeSauvolaDirectReferenceO_W2(
  grayPixels,
  width,
  height,
  { windowSize = 15, k = 0.2, R = 128 } = {},
) {
  const w = width | 0;
  const h = height | 0;
  const radius = Math.max(1, (windowSize - 1) >> 1);
  const outMask = new Uint8Array(w * h);
  const invR = 1.0 / (R || 128.0);
  for (let y = 0; y < h; y += 1) {
    const y0 = Math.max(0, y - radius);
    const y1 = Math.min(h, y + radius + 1);
    for (let x = 0; x < w; x += 1) {
      const x0 = Math.max(0, x - radius);
      const x1 = Math.min(w, x + radius + 1);
      let s1 = 0.0;
      let s2 = 0.0;
      let area = 0;
      for (let yy = y0; yy < y1; yy += 1) {
        for (let xx = x0; xx < x1; xx += 1) {
          const val = grayPixels[yy * w + xx];
          s1 += val;
          s2 += val * val;
          area += 1;
        }
      }
      const mean = s1 / area;
      const variance = Math.max(0.0, s2 / area - mean * mean);
      const stdDev = Math.sqrt(variance);
      const threshold = mean * (1.0 + k * (stdDev * invR - 1.0));
      outMask[y * w + x] = grayPixels[y * w + x] <= threshold ? 1 : 0;
    }
  }
  return outMask;
}

const here = path.dirname(fileURLToPath(import.meta.url));
const webDir = path.resolve(here, "../../web");

test("SLICE_V2C_14_shafait_float64_integral_matches_direct_O_W2_sauvola_bit_for_bit", () => {
  const specimen = rasterizeTypographicSpecimenGrayscale({
    width: 88,
    height: 28,
    dpi: 300,
    strokePt: 0.85,
    lang: "stp",
    text: "guꞌ xoiꞌkam",
  });
  for (const k of [0.15, 0.2, 0.32, 0.4]) {
    const fastMask = binarizeSauvolaShafaitIntegral(specimen.grayPixels, specimen.width, specimen.height, {
      windowSize: 15,
      k,
      R: 128,
    });
    const refMask = binarizeSauvolaDirectReferenceO_W2(specimen.grayPixels, specimen.width, specimen.height, {
      windowSize: 15,
      k,
      R: 128,
    });
    assert.deepEqual(
      fastMask,
      refMask,
      `Shafait Float64Array O(1)/px mask must match direct O(W^2) Sauvola bit-for-bit for k=${k}`,
    );
  }
});

test("SLICE_V2C_14_gray_2x2_bit_quad_lut_computes_exact_8_connected_euler_topology", () => {
  const w = 16;
  const h = 16;

  // 1) Disco sólido 5×5 -> C_8 = 1, H_4 = 0 => chi_8 = 1
  const solidDisk = new Uint8Array(w * h);
  for (let y = 5; y <= 9; y += 1) {
    for (let x = 5; x <= 9; x += 1) solidDisk[y * w + x] = 1;
  }
  assert.equal(computeEulerCharacteristic8GrayLut(solidDisk, w, h), 1);

  // 2) Anillo cerrado 5×5 con agujero interior 3×3 -> C_8 = 1, H_4 = 1 => chi_8 = 0
  const singleRing = new Uint8Array(solidDisk);
  for (let y = 6; y <= 8; y += 1) {
    for (let x = 6; x <= 8; x += 1) singleRing[y * w + x] = 0;
  }
  assert.equal(computeEulerCharacteristic8GrayLut(singleRing, w, h), 0);

  // 3) Figura en '8' (1 componente conexa con 2 agujeros interiores) -> C_8 = 1, H_4 = 2 => chi_8 = -1
  const figureEight = new Uint8Array(w * h);
  for (let y = 2; y <= 12; y += 1) {
    for (let x = 4; x <= 10; x += 1) {
      const border = y === 2 || y === 7 || y === 12 || x === 4 || x === 10;
      if (border) figureEight[y * w + x] = 1;
    }
  }
  assert.equal(computeEulerCharacteristic8GrayLut(figureEight, w, h), -1);

  // 4) Tres puntos diacríticos disjuntos -> C_8 = 3, H_4 = 0 => chi_8 = 3
  const threeDots = new Uint8Array(w * h);
  threeDots[2 * w + 2] = 1;
  threeDots[2 * w + 12] = 1;
  threeDots[12 * w + 7] = 1;
  assert.equal(computeEulerCharacteristic8GrayLut(threeDots, w, h), 3);
});

test("SLICE_V2C_14_kanungo_sauvola_oracle_preserves_topology_deterministically_and_purges_DEB_V2C_09", () => {
  const iterations = 20;
  let firstReport = null;
  let lastReport = null;
  for (let i = 0; i < iterations; i += 1) {
    const rep = evaluateOpticalSauvolaPhotocopyOracle({
      genIndex: 2,
      sauvolaK: 0.22,
      dpi: 300,
      lang: "stp",
      text: "Ꞌeoꞌa",
    });
    if (i === 0) firstReport = rep;
    lastReport = rep;
    assert.equal(
      rep.eulerCharacteristicDelta,
      0,
      `Iteration ${i}: Generations 0..2 at 300 DPI must preserve exact Euler topology (Delta chi = 0)`,
    );
    assert.equal(rep.wcagPassAaa, true);
  }
  const stripVolatile = ({ elapsedMs: _elapsedMs, cacheHit: _cacheHit, ...deterministic }) => deterministic;
  assert.deepEqual(
    stripVolatile(firstReport),
    stripVolatile(lastReport),
    "Shafait-Sauvola + Gray Euler oracle must be deterministic across repeated runs without wall-clock flakiness",
  );
  assert.equal(lastReport.cacheHit, true, "Repeated oracle runs must hit deterministic LRU memoization cache");
  assert.equal(lastReport.eulerCharacteristicDelta, 0, "Generations 0..2 at 300 DPI must preserve exact Euler topology (Delta chi = 0)");
  assert.equal(lastReport.wcagPassAaa, true);

  // Derivadas jacobianas no nulas en drawer_print.js (conectado al oráculo real)
  const simGen0 = simulateKanungoSauvolaGeneration(0, 0.25, 300);
  const simGen5 = simulateKanungoSauvolaGeneration(5, 0.25, 300);
  const simKLow = simulateKanungoSauvolaGeneration(3, 0.16, 300);
  const simKHigh = simulateKanungoSauvolaGeneration(3, 0.38, 300);
  assert.ok(simGen0.contrastRatio > simGen5.contrastRatio, "Contrast must decrease across photocopy generations");
  assert.notEqual(simKLow.contrastRatio, simKHigh.contrastRatio, "Contrast must respond to Sauvola parameter k");
  assert.equal(simGen5.eulerCharacteristicDelta, 0);

  // Verificación de purga física de DEB-V2C-09
  const drawerPrintSrc = fs.readFileSync(path.join(webDir, "mostrador", "drawer_print.js"), "utf8");
  assert.equal(
    drawerPrintSrc.includes("14.8 - gen * 1.38"),
    false,
    "DEB-V2C-09: Linear mock formula '14.8 - gen * 1.38' must be completely purged from drawer_print.js",
  );
  assert.equal(
    drawerPrintSrc.includes("Δχ=0</text>"),
    false,
    "DEB-V2D-08: Hardcoded 'Δχ=0</text>' must be purged from SVG 1200x630 in drawer_print.js",
  );
});

test("SLICE_V2D_08_html5_canvas_2d_default_subpixel_persistence_filter_and_dynamic_svg_delta_chi", () => {
  // 1) Persistencia morfológica 1px: elimina polvo anti-aliasing aislado y cierra micro-poro 1px sin tocar ojales 3x3
  const w = 16;
  const h = 16;
  const noisyRing = new Uint8Array(w * h);
  for (let y = 4; y <= 10; y += 1) {
    for (let x = 4; x <= 10; x += 1) {
      noisyRing[y * w + x] = 1;
    }
  }
  for (let y = 6; y <= 8; y += 1) {
    for (let x = 6; x <= 8; x += 1) {
      noisyRing[y * w + x] = 0;
    }
  }
  // Polvo sub-píxel aislado de 1px + micro-poro cardinal de 1px dentro del trazo
  noisyRing[1 * w + 1] = 1;
  noisyRing[14 * w + 14] = 1;
  noisyRing[5 * w + 5] = 0; // rodeado por (4,5)=1, (6,5)=1, (5,4)=1, (5,6)=1
  assert.notEqual(computeEulerCharacteristic8GrayLut(noisyRing, w, h), 0);
  const cleanedRing = filterEphemeralSubpixelIslands1px(noisyRing, w, h);
  assert.equal(
    computeEulerCharacteristic8GrayLut(cleanedRing, w, h),
    0,
    "1px persistence filter must stabilize ring topology (chi_8 = 0) against subpixel dust and 1px pinholes",
  );

  // 2) Rasterización real HTML5 <canvas> 2D activa por defecto + invariancia DirectWrite vs FreeType (±16 niveles gris)
  const baseSdf = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    useBrowserCanvasIfAvailable: false,
  });
  const origDocument = globalThis.document;
  const makeMockCanvasDoc = (fringeBias) => ({
    createElement(tag) {
      if (String(tag).toLowerCase() !== "canvas") return {};
      let cw = 220;
      let ch = 64;
      return {
        get width() {
          return cw;
        },
        set width(v) {
          cw = v;
        },
        get height() {
          return ch;
        },
        set height(v) {
          ch = v;
        },
        getContext(kind) {
          if (kind !== "2d") return null;
          return {
            fillStyle: "#fff",
            font: "14px serif",
            textBaseline: "middle",
            fillRect() {},
            fillText() {},
            getImageData(_x, _y, reqW, reqH) {
              const rgba = new Uint8ClampedArray(reqW * reqH * 4);
              for (let p = 0; p < reqW * reqH; p += 1) {
                let g = baseSdf.grayPixels[p] ?? 247;
                if (g > 24 && g < 235) {
                  g = Math.max(0, Math.min(255, g + fringeBias));
                }
                rgba[p * 4] = g;
                rgba[p * 4 + 1] = g;
                rgba[p * 4 + 2] = g;
                rgba[p * 4 + 3] = 255;
              }
              return { data: rgba };
            },
          };
        },
      };
    },
  });

  try {
    globalThis.document = makeMockCanvasDoc(-16); // Subpixel DirectWrite
    const repDirectWrite = evaluateOpticalSauvolaPhotocopyOracle({
      genIndex: 2,
      sauvolaK: 0.24,
      dpi: 300,
      lang: "stp",
      text: "DirectWr",
    });
    globalThis.document = makeMockCanvasDoc(+16); // Subpixel FreeType
    const repFreeType = evaluateOpticalSauvolaPhotocopyOracle({
      genIndex: 2,
      sauvolaK: 0.24,
      dpi: 300,
      lang: "stp",
      text: "FreeType",
    });
    assert.equal(repDirectWrite.rasterSource, "html5_canvas");
    assert.equal(repFreeType.rasterSource, "html5_canvas");
    assert.equal(repDirectWrite.eulerCharacteristicDelta, 0);
    assert.equal(repFreeType.eulerCharacteristicDelta, 0);

    const cardHtml = renderEditorialGraphicsAndPrintSpecsCard({
      book: "JHN",
      chapter: 1,
      verse: 1,
      lang: "stp",
      activeGen: 2,
      sauvolaK: 0.24,
    });
    assert.match(cardHtml, /data-euler-delta="0"/);
    const decodedSvg = decodeURIComponent(cardHtml);
    assert.match(decodedSvg, /Contraste\s+\d+\.\d+:1\s+≥\s+7\.0:1\s+AAA<\/text>/);
    assert.match(cardHtml, /5_EULER_TOPOLOGY_GUARD/);
  } finally {
    if (origDocument === undefined) {
      delete globalThis.document;
    } else {
      globalThis.document = origDocument;
    }
  }
});

test("SLICE_EKO_V2E_09_lru32_memoization_and_mean_threshold_parity", () => {
  const r1 = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.27,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "LRU32Test",
    useBrowserCanvasIfAvailable: false,
  });
  const r2 = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.27,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "LRU32Test",
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(r1.cacheHit, false);
  assert.equal(r2.cacheHit, true);
  assert.equal(r1.meanThreshold, r2.meanThreshold);
  assert.ok(r1.meanThreshold > 100 && r1.meanThreshold < 250);
  assert.equal(r1.contrastRatio, r2.contrastRatio);
});

test("SLICE_EKO_V2G_19_separable_mtf3_gaussian_convolution_and_zero_synthetic_toner_gain", () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/mostrador/sauvola_canvas_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("strokeTonerGain"),
    false,
    "DEBRIS-V2G-15: synthetic strokeTonerGain = gen * 4.4 must be physically purged",
  );

  const specimen = rasterizeTypographicSpecimenGrayscale({
    width: 88,
    height: 28,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "MTF3",
    useBrowserCanvasIfAvailable: false,
  });
  const mtf3 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, {
    genIndex: 3,
    dpi: 300,
    strokePt: 0.85,
  });
  assert.ok(Math.abs(mtf3.sigmaMm - 0.26) < 0.005, `Expected sigma_3 ≈ 0.26 mm, got ${mtf3.sigmaMm}`);
  assert.ok(mtf3.blurredPixels instanceof Uint8Array && mtf3.blurredPixels.length === 88 * 28);
});

test("SLICE_EKO_V2H_19_real_sfnt_ttf_300dpi_glyph_contours_and_21x21_gaussian_zero_magic_018", () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/mostrador/sauvola_canvas_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("0.18"),
    false,
    "DEBRIS-V2H-16: magic 0.18 attenuation factor must be physically purged from sauvola_canvas_oracle.js",
  );

  const charisBytes = new Uint8Array(
    fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")),
  );
  const sfntSpecimen = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "guꞌ",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(sfntSpecimen.source, "sfnt_ttf_300dpi");
  assert.equal(sfntSpecimen.width, 220);
  assert.equal(sfntSpecimen.height, 64);

  const mtf3 = convolveXerographicMtfGaussian(sfntSpecimen.grayPixels, 220, 64, {
    genIndex: 3,
    dpi: 300,
    strokePt: 0.85,
  });
  assert.equal(mtf3.kernelRadiusPx, 10, "300 DPI Gen 3 Gaussian radius ceil(3 * 3.0709) must be 10 px (21x21)");
  assert.ok(Math.abs(mtf3.sigmaPx - (0.26 * 300) / 25.4) < 0.01);

  const oracleRep = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.24,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "guꞌ xoiꞌkam",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(oracleRep.rasterSource, "sfnt_ttf_300dpi");
  assert.equal(oracleRep.eulerCharacteristicDelta, 0);
  assert.equal(oracleRep.wcagPassAaa, true);
});

test("SLICE_EKO_V2I_13_composite_glyph_diacritics_in_charissil_and_zero_meanThresholdApprox_tautology", () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/mostrador/sauvola_canvas_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("meanThresholdApprox"),
    false,
    "DEBRIS-V2I-06: Tautological px <= px + 64 (meanThresholdApprox) must be physically purged",
  );

  const charisBytes = new Uint8Array(
    fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")),
  );
  const baseA = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "a",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  const compositeAcuteA = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "á",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  const compositeTildeN = rasterizeTypographicSpecimenGrayscale({
    width: 220,
    height: 64,
    dpi: 300,
    lang: "es",
    text: "ñ",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(compositeAcuteA.source, "sfnt_ttf_300dpi");
  assert.equal(compositeTildeN.source, "sfnt_ttf_300dpi");

  const countDarkPixels = (buf) => buf.reduce((acc, v) => acc + (v < 100 ? 1 : 0), 0);
  const inkBaseA = countDarkPixels(baseA.grayPixels);
  const inkAcuteA = countDarkPixels(compositeAcuteA.grayPixels);
  const inkTildeN = countDarkPixels(compositeTildeN.grayPixels);
  assert.ok(
    inkAcuteA > inkBaseA,
    `Composite glyph á (${inkAcuteA} ink px) must include acute diacritic above base a (${inkBaseA} ink px)`,
  );
  assert.ok(inkTildeN > 20, `Composite glyph ñ must rasterize real contours (${inkTildeN} ink px)`);

  const cardWithTtf = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    text: "áéíóúñ",
    lang: "es",
    activeGen: 3,
    sauvolaK: 0.24,
    ttfBytes: charisBytes,
  });
  assert.match(cardWithTtf, /data-sauvola-pass="true"/);
});

test("SLICE_EKO_V2K_23_smooth_opc_bias_un_fudged_local_sauvola_and_script_fonts", async () => {
  const oracleFile = path.resolve(
    path.dirname(fileURLToPath(import.meta.url)),
    "../../web/mostrador/sauvola_canvas_oracle.js",
  );
  const oracleSrc = fs.readFileSync(oracleFile, "utf8");
  assert.equal(
    oracleSrc.includes("selectivityRatio"),
    false,
    "DEBRIS-V2K-11: Artificial selectivityRatio contrast fudge factor must be physically purged",
  );
  assert.equal(
    oracleSrc.includes('text = "eo"'),
    false,
    "DEBRIS-V2K-11: Synthetic default text 'eo' must be replaced by script-aware defaults",
  );
  const drawerPrintSrc = fs.readFileSync(
    path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador/drawer_print.js"),
    "utf8",
  );
  const dosisSrc = fs.readFileSync(
    path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador/dosis.js"),
    "utf8",
  );
  assert.equal(
    drawerPrintSrc.includes('"eo"') || dosisSrc.includes('"eo"'),
    false,
    "DEBRIS-V2LB-05 / V2LB-11: Synthetic sample text 'eo' must be purged from drawer_print.js and dosis.js",
  );

  const { resolveOracleSpecimenDefaults } = await import("../../web/mostrador/sauvola_canvas_oracle.js");
  const { simulateThirdGenPhotocopySauvola } = await import("../../web/mostrador/dosis.js");
  const heSim3 = simulateThirdGenPhotocopySauvola({ lang: "he", strokePt: 0.85, k: 0.24, R: 128 });
  assert.equal(heSim3.lang, "he");
  assert.ok(heSim3.text && !/^\s*eo\s*$/i.test(heSim3.text));
  const heDef = resolveOracleSpecimenDefaults("he", "");
  assert.ok(heDef.cssFontStack.includes("Cardo") && !heDef.cssFontStack.includes("Charis SIL"));
  const grcDef = resolveOracleSpecimenDefaults("grc", "");
  assert.ok(grcDef.cssFontStack.includes("Garamond") && !grcDef.cssFontStack.includes("Charis SIL"));
  const zhDef = resolveOracleSpecimenDefaults("zh-Hans", "");
  assert.ok(zhDef.cssFontStack.includes("Noto Sans SC"));

  const specimen = rasterizeTypographicSpecimenGrayscale({
    width: 88,
    height: 28,
    dpi: 300,
    lang: "es",
    text: "guꞌ",
    useBrowserCanvasIfAvailable: false,
  });
  const t74 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, { genIndex: 3, dpi: 300, strokePt: 0.74 }).opcBiasThreshold;
  const t75 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, { genIndex: 3, dpi: 300, strokePt: 0.75 }).opcBiasThreshold;
  const t76 = convolveXerographicMtfGaussian(specimen.grayPixels, 88, 28, { genIndex: 3, dpi: 300, strokePt: 0.76 }).opcBiasThreshold;
  assert.ok(t74 < t75 && t75 < t76, `opcBiasThreshold must increase monotonically: ${t74} < ${t75} < ${t76}`);
  assert.ok(t75 - t74 < 5.0 && t76 - t75 < 5.0, `opcBiasThreshold must be C1 smooth across 0.75 (got deltas ${t75 - t74}, ${t76 - t75})`);

  const charisBytes = new Uint8Array(
    fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")),
  );
  const rep = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex: 3,
    sauvolaK: 0.24,
    dpi: 300,
    strokePt: 0.85,
    lang: "es",
    text: "En el principio",
    ttfBytes: charisBytes,
    useBrowserCanvasIfAvailable: false,
  });
  assert.equal(rep.wcagPassAaa, true);
  assert.ok(rep.meanThreshold > 100 && rep.meanThreshold < 250);

  const cardHtml = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    text: "En el principio",
    lang: "es",
    activeGen: 3,
    sauvolaK: 0.25,
    uiLocale: "es",
  });
  assert.match(cardHtml, /class="photocopy-badges-row photocopy-segmented-bar"/);
  assert.match(cardHtml, /class="photocopy-preview-img"/);
  assert.match(cardHtml, /data-euler-delta="0"/);

  const g0 = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 0, sauvolaK: 0.20, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  const g1 = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 1, sauvolaK: 0.22, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  const g3 = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 3, sauvolaK: 0.27, dpi: 300, strokePt: 0.85, lang: "es", text: "En el principio", useBrowserCanvasIfAvailable: false });
  assert.ok(g0.contrastRatio >= g1.contrastRatio, `Orig contrast (${g0.contrastRatio}) must be >= G1 (${g1.contrastRatio})`);
  assert.ok(g1.contrastRatio >= g3.contrastRatio, `G1 contrast (${g1.contrastRatio}) must be >= G3 (${g3.contrastRatio})`);
  assert.equal(Array.isArray(rep.stages5Labels) && rep.stages5Labels.length === 5, true);
  assert.equal(rep.stages5Labels.some((lbl) => /_/.test(lbl)), false, "Sauvola labels must not leak UPPER_SNAKE_CASE");
});

test("SLICE_HIG4_B06: renderGlyphContourSampleToCanvas rechaza fallback silencioso y consume f32Stream WASM", async () => {
  const { renderGlyphContourSampleToCanvas } = await import("../../web/mostrador/print_page_contour_preview.js");
  const { extractGlyphContoursFromWasmF32 } = await import("../../web/mostrador/tanda_worker_wasm_exec.js");
  const previewSrc = fs.readFileSync(path.join(webDir, "mostrador", "print_page_contour_preview.js"), "utf8");
  assert.equal(previewSrc.includes("typesetWorkerWasmExports"), false, "Dead state.typesetWorkerWasmExports read must stay purged");
  assert.equal(previewSrc.includes("layout-wireframe"), false, "Silent wireframe fallback must stay purged");

  const mockCanvas = { attrs: {}, width: 240, height: 140, setAttribute(k, v) { this.attrs[k] = v; } };
  assert.throws(
    () => renderGlyphContourSampleToCanvas(mockCanvas, { sampleText: "A" }),
    /WASM_CONTOUR_EXTRACTION_REQUIRED/,
  );

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(webDir, "mostrador", "ekovoz_typeset_worker.wasm")));
  const fontBytes = new Uint8Array(fs.readFileSync(path.join(webDir, "assets", "fonts", "CharisSIL-Regular.ttf")));
  const f32Bytes = extractGlyphContoursFromWasmF32({ fontBytes, wasmBytes, codepoint: 65 });
  const okRes = renderGlyphContourSampleToCanvas(mockCanvas, { sampleText: "A", f32Stream: f32Bytes, outlineBookmarks: true, knuthPlassStrict: true });
  assert.equal(okRes.mode, "wasm-contours");
  assert.equal(okRes.extFlags, 3);
  assert.ok(okRes.contourOpsCount > 5);
});



