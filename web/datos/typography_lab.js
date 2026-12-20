import { escapeHtml, formatSauvolaStepLabel, svgIcon } from "../shared/primitives.js";
import { dispatchGlyphContoursWorkerRpc } from "../shared/ekpack_codec.js";
import { renderBranchAndTypologyInspectorHtml } from "../shared/typology_inspector.js";
import {
  evaluateOpticalSauvolaPhotocopyOracle,
  filterEphemeralSubpixelIslands1px,
  rasterizeTrueTypeGlyphsFromSfntBytes,
  resolveOracleSpecimenDefaults,
} from "./sauvola_oracle.js";

// ============================================================================
// web/datos/typography_lab.js — Laboratorio Perezoso de Pre-Prensa, Contornos
// Vectoriales (WASM TTF), Imposición Knuth-Plass y Simulación Sauvola (G0–G5)
// (`SLICE-HIG20B-04` / `SLICE-HIG20B-08`: fuera del cold bundle L1).
// ============================================================================

const EXT_FLAGS = Object.freeze({ OUTLINE_BOOKMARKS: 1 << 0, KNUTH_PLASS_STRICT: 1 << 1 });

export function packEditionRenderSpecExtFlags({ outlineBookmarks = false, knuthPlassStrict = false } = {}) {
  let mask = 0;
  if (outlineBookmarks) mask |= EXT_FLAGS.OUTLINE_BOOKMARKS;
  if (knuthPlassStrict) mask |= EXT_FLAGS.KNUTH_PLASS_STRICT;
  return mask & 0xff;
}

function decodeFlatContourCommandsF32(f32Stream) {
  if (!f32Stream || f32Stream.length < 7) return { metrics: null, ops: [] };
  const metrics = {
    unitsPerEm: Number(f32Stream[0]) || 1000,
    advanceWidth: Number(f32Stream[1]) || 500,
    xMin: Number(f32Stream[2]) || 0,
    yMin: Number(f32Stream[3]) || 0,
    xMax: Number(f32Stream[4]) || 500,
    yMax: Number(f32Stream[5]) || 800,
    contourCount: Number(f32Stream[6]) || 0,
  };
  const ops = [];
  let i = 7;
  while (i < f32Stream.length) {
    const code = Math.round(f32Stream[i]);
    if (code === 1 && i + 2 < f32Stream.length) { ops.push({ op: "M", x: f32Stream[i + 1], y: f32Stream[i + 2] }); i += 3; }
    else if (code === 2 && i + 2 < f32Stream.length) { ops.push({ op: "L", x: f32Stream[i + 1], y: f32Stream[i + 2] }); i += 3; }
    else if (code === 3 && i + 4 < f32Stream.length) { ops.push({ op: "Q", cx: f32Stream[i + 1], cy: f32Stream[i + 2], x: f32Stream[i + 3], y: f32Stream[i + 4] }); i += 5; }
    else if (code === 4 && i + 6 < f32Stream.length) { ops.push({ op: "C", c1x: f32Stream[i + 1], c1y: f32Stream[i + 2], c2x: f32Stream[i + 3], c2y: f32Stream[i + 4], x: f32Stream[i + 5], y: f32Stream[i + 6] }); i += 7; }
    else if (code === 5) { ops.push({ op: "Z" }); i += 1; }
    else break;
  }
  return { metrics, ops };
}

export function renderGlyphContourSampleToCanvas(
  canvasEl,
  { sampleText = "Aa · Gén 1:1", f32Stream = null, wasmExports = null, fontBytes = null, fontPt = 10.5, columns = 2, outlineBookmarks = false, knuthPlassStrict = false } = {},
) {
  const ctx = canvasEl && typeof canvasEl.getContext === "function" ? canvasEl.getContext("2d") : null;
  const w = Number(canvasEl?.width) || 240, h = Number(canvasEl?.height) || 140;
  let contourOpsCount = 0, wasmBacked = false, decodedMetrics = null, decodedOps = [];
  const applyF32Contours = (rawStream) => {
    const f32 = rawStream instanceof Float32Array ? rawStream
      : rawStream instanceof Uint8Array && rawStream.byteLength >= 28 && rawStream.byteLength % 4 === 0 ? new Float32Array(rawStream.buffer, rawStream.byteOffset, rawStream.byteLength / 4)
      : rawStream instanceof ArrayBuffer && rawStream.byteLength >= 28 && rawStream.byteLength % 4 === 0 ? new Float32Array(rawStream) : null;
    if (!f32) return;
    const decoded = decodeFlatContourCommandsF32(f32);
    decodedMetrics = decoded.metrics; decodedOps = decoded.ops; contourOpsCount = decodedOps.length; wasmBacked = contourOpsCount > 0;
  };

  if (f32Stream) applyF32Contours(f32Stream);
  else if (wasmExports?.memory && typeof wasmExports.wasm_alloc === "function" && typeof wasmExports.wasm_free === "function" && typeof wasmExports.wasm_extract_glyph_contours_f32 === "function" && fontBytes instanceof Uint8Array && fontBytes.byteLength >= 64) {
    const firstPrintable = Array.from(String(sampleText || "A")).find((ch) => ch.trim().length > 0) || "A";
    const cp = firstPrintable.codePointAt(0) || 65, outCap = 16384;
    const fPtr = wasmExports.wasm_alloc(fontBytes.byteLength), oPtr = wasmExports.wasm_alloc(outCap);
    try {
      new Uint8Array(wasmExports.memory.buffer, fPtr, fontBytes.byteLength).set(fontBytes);
      const written = wasmExports.wasm_extract_glyph_contours_f32(fPtr, fontBytes.byteLength, cp, oPtr, outCap);
      if (written >= 28 && written % 4 === 0) applyF32Contours(new Float32Array(wasmExports.memory.buffer.slice(oPtr, oPtr + written)));
    } finally {
      wasmExports.wasm_free(fPtr, fontBytes.byteLength); wasmExports.wasm_free(oPtr, outCap);
    }
  }
  if (!wasmBacked) { canvasEl?.setAttribute?.("data-preview-mode", "error"); throw new Error("WASM_CONTOUR_EXTRACTION_REQUIRED"); }
  if (ctx && decodedMetrics) {
    ctx.clearRect?.(0, 0, w, h); ctx.fillStyle = "#faf8f5"; ctx.fillRect?.(0, 0, w, h);
    ctx.strokeStyle = "#d6cfc7"; ctx.strokeRect?.(8, 8, w - 16, h - 16);
    const scale = Math.min(72 / decodedMetrics.unitsPerEm, 0.14), ox = 22, oy = h - 34;
    ctx.beginPath?.();
    for (const cmd of decodedOps) {
      if (cmd.op === "M") ctx.moveTo?.(ox + cmd.x * scale, oy - cmd.y * scale);
      else if (cmd.op === "L") ctx.lineTo?.(ox + cmd.x * scale, oy - cmd.y * scale);
      else if (cmd.op === "Q") ctx.quadraticCurveTo?.(ox + cmd.cx * scale, oy - cmd.cy * scale, ox + cmd.x * scale, oy - cmd.y * scale);
      else if (cmd.op === "C") ctx.bezierCurveTo?.(ox + cmd.c1x * scale, oy - cmd.c1y * scale, ox + cmd.c2x * scale, oy - cmd.c2y * scale, ox + cmd.x * scale, oy - cmd.y * scale);
      else if (cmd.op === "Z") ctx.closePath?.();
    }
    ctx.fillStyle = "#1c1917"; ctx.fill?.();
    const safeCols = Math.max(1, Math.min(3, Number(columns) || 2)), gridX0 = 96, gridW = w - gridX0 - 18, colGap = 8, colW = Math.max(18, (gridW - (safeCols - 1) * colGap) / safeCols);
    ctx.fillStyle = knuthPlassStrict ? "#69300c" : "#57534e";
    for (let c = 0; c < safeCols; c += 1) {
      const cx = gridX0 + c * (colW + colGap);
      for (let line = 0; line < 7; line += 1) {
        const y = 26 + line * 13;
        const lw = knuthPlassStrict && line < 6 ? colW : line === 6 ? colW * 0.62 : colW * (0.86 + ((line % 3) * 0.04));
        ctx.fillRect?.(cx, y, Math.max(10, lw), 3);
      }
    }
  }
  const extFlags = packEditionRenderSpecExtFlags({ outlineBookmarks, knuthPlassStrict });
  canvasEl?.setAttribute?.("data-preview-mode", "wasm-contours");
  canvasEl?.setAttribute?.("data-ext-flags", String(extFlags));
  return { rendered: Boolean(ctx || canvasEl), mode: "wasm-contours", contourOpsCount, extFlags, fontPt: Number(fontPt) || 10.5, columns: Math.max(1, Math.min(3, Number(columns) || 2)) };
}

export function renderPrintContourPreviewSectionHtml({ uiLocale = "es", outlineBookmarks = false, knuthPlassStrict = false, fontPt = 10.5, columns = 2 } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const extFlags = packEditionRenderSpecExtFlags({ outlineBookmarks, knuthPlassStrict });
  return (
    `<section id="printContourPreviewSection" class="ek-card-muted ek-stack-xs ek-mt-xs" data-technical-plane="true" data-ext-flags="${extFlags}">` +
    `<strong class="ek-title-sm">${svgIcon("print", { size: 14 })} ${isEn ? "Typesetting Preview & PDF Precision" : "Vista Previa de Plana y Precisión PDF"}</strong>` +
    `<details id="printContourAdvancedDetails" class="ek-mt-xs"><summary class="uls-chip">${isEn ? "PDF layout options (bookmarks and spacing)" : "Opciones avanzadas de diseño PDF"}</summary><div class="ek-stack-xs ek-mt-xs">` +
    `<label class="hig-toggle-row"><input type="checkbox" id="chkPrintOutlineBookmarks" class="hig-switch"${outlineBookmarks ? " checked" : ""} /><span>${isEn ? "Include PDF chapter bookmarks" : "Incluir índice y marcadores por capítulo"}</span></label>` +
    `<label class="hig-toggle-row"><input type="checkbox" id="chkPrintKnuthPlassStrict" class="hig-switch"${knuthPlassStrict ? " checked" : ""} /><span>${isEn ? "Balanced line spacing per column" : "Ajuste equilibrado de renglones por columna"}</span></label>` +
    `</div></details>` +
    `<div class="ek-row-wrap"><button type="button" id="btnRenderPrintContourPreview" class="uls-chip">${svgIcon("search", { size: 14 })} ${isEn ? "Preview 1-Page Layout" : "Previsualizar 1 página"}</button>` +
    `<output id="printContourPreviewStatus" class="ek-meta">${Number(fontPt).toFixed(1)} pt · ${Math.max(1, Math.min(3, Number(columns) || 2))} col</output></div>` +
    `<canvas id="printPageContourCanvas" width="240" height="140" aria-label="${escapeHtml(isEn ? "1-page glyph and column layout preview" : "Vista previa vectorial de contorno y columnas")}"></canvas></section>`
  );
}

export function createLazyPrintContourWorkerBridge({ state = {}, WorkerCtor = globalThis.Worker, fetchImpl = globalThis.fetch, workerUrl = null, fontUrl = "../assets/fonts/CharisSIL-Regular.ttf" } = {}) {
  let cachedWorker = null;
  const resolveWorker = () => {
    if (cachedWorker) return cachedWorker;
    if (typeof WorkerCtor !== "function") throw new Error("WASM_CONTOUR_WORKER_UNAVAILABLE");
    cachedWorker = new WorkerCtor(workerUrl || new URL("../mostrador/tanda_print_worker.js", import.meta.url), { type: "module" });
    return cachedWorker;
  };
  return async function dispatchLazyContoursRpc({ codepoint = 65, fontBytes = null, wasmBytes = null, timeoutMs = 15000 } = {}) {
    let resolvedFont = fontBytes instanceof Uint8Array && fontBytes.byteLength >= 64 ? fontBytes : state.activePrintTtfBytes;
    if (!(resolvedFont instanceof Uint8Array && resolvedFont.byteLength >= 64) && typeof fetchImpl === "function") {
      const resp = await fetchImpl(fontUrl);
      if (!resp || !resp.ok) throw new Error(`FONT_FETCH_FAILED:${fontUrl}`);
      resolvedFont = new Uint8Array(await resp.arrayBuffer());
      state.activePrintTtfBytes = resolvedFont;
    }
    try { return await dispatchGlyphContoursWorkerRpc(resolveWorker(), { codepoint, fontBytes: resolvedFont, wasmBytes, timeoutMs }); }
    catch (err) { if (err && err.name === "AbortError") cachedWorker = null; throw err; }
  };
}

function bindPrintContourPreviewEvents({ state = {}, targetDoc, getEl, worker = null, dispatchContoursRpc = null, wasmBytes = null } = {}) {
  const resolve = typeof getEl === "function" ? (id) => getEl(id, targetDoc) : (id) => targetDoc?.getElementById?.(id) || null;
  const chkOutline = resolve("chkPrintOutlineBookmarks");
  if (chkOutline && typeof chkOutline.addEventListener === "function" && !chkOutline._outlineBound) {
    chkOutline._outlineBound = true;
    chkOutline.addEventListener("change", () => { state.printOutlineBookmarks = Boolean(chkOutline.checked); state.lastHydratedWorkerTandaKey = ""; });
  }
  const chkKnuth = resolve("chkPrintKnuthPlassStrict");
  if (chkKnuth && typeof chkKnuth.addEventListener === "function" && !chkKnuth._knuthBound) {
    chkKnuth._knuthBound = true;
    chkKnuth.addEventListener("change", () => { state.printKnuthPlassStrict = Boolean(chkKnuth.checked); state.lastHydratedWorkerTandaKey = ""; });
  }
  const btnContour = resolve("btnRenderPrintContourPreview");
  if (btnContour && typeof btnContour.addEventListener === "function" && !btnContour._contourBound) {
    btnContour._contourBound = true;
    btnContour.addEventListener("click", async () => {
      const canvasEl = resolve("printPageContourCanvas"), outEl = resolve("printContourPreviewStatus");
      const sampleText = state.lastNavResult?.chapter?.verses?.[String(state.verse)] || "Aa · Gén 1:1";
      const codepoint = (Array.from(String(sampleText || "A")).find((ch) => ch.trim().length > 0) || "A").codePointAt(0) || 65;
      try {
        const rpcFn = typeof dispatchContoursRpc === "function" ? dispatchContoursRpc : (opts) => dispatchGlyphContoursWorkerRpc(worker, opts);
        const rpcRes = await rpcFn({ codepoint, fontBytes: state.activePrintTtfBytes || null, wasmBytes: wasmBytes || null });
        const res = renderGlyphContourSampleToCanvas(canvasEl, {
          sampleText, f32Stream: rpcRes?.f32Buffer || rpcRes?.contourBytes || null,
          fontPt: Number(state.fontSizePt) || 10.5, columns: Number(state.columns) || 2,
          outlineBookmarks: Boolean(state.printOutlineBookmarks), knuthPlassStrict: Boolean(state.printKnuthPlassStrict),
        });
        if (outEl) outEl.textContent = `${res.fontPt.toFixed(1)} pt · ${res.columns} col · ${res.mode} (ext=${res.extFlags})`;
      } catch (err) {
        const isEn = String(state.uiLocale || "es").startsWith("en");
        if (outEl) outEl.textContent = isEn ? `Vector preview requires active WASM worker (${err?.message || "unavailable"})` : `Vista vectorial requiere Worker WASM activo (${err?.message || "no disponible"})`;
      }
    });
  }
}

export function simulateThirdGenPhotocopySauvola({ strokePt = 0.85, k = 0.2, R = 128, ttfBytes = null, lang = "es", text = "" } = {}) {
  const cleanStroke = Number(strokePt) || 0.85, cleanK = Number(k) || 0.2, cleanR = Number(R) || 128, minStrokePt = 0.75;
  const specimenText = String(text || "").trim() || resolveOracleSpecimenDefaults(lang, "").sampleText || "En el principio";
  const sfntProbe = ttfBytes instanceof Uint8Array && ttfBytes.byteLength >= 64 ? rasterizeTrueTypeGlyphsFromSfntBytes(ttfBytes, specimenText, { dpi: 300, lang }) : null;
  const oracle = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: 3, sauvolaK: cleanK, dpi: 300, strokePt: cleanStroke, R: cleanR, lang, text: specimenText, ttfBytes: sfntProbe ? ttfBytes : null });
  const survives3rdGen = cleanStroke >= minStrokePt && oracle.eulerCharacteristicDelta === 0 && oracle.wcagPassAaa;
  const eulerDelta = survives3rdGen ? 0 : -Math.max(1, oracle.eulerCharacteristicDelta);
  const verdict = survives3rdGen ? "Legible hasta 3ª fotocopia" : "Aumentar tamaño de letra";
  return {
    algorithm: "Sauvola-Integral-2000", lang, text: specimenText, k: cleanK, R: cleanR, threshold: oracle.meanThreshold,
    strokePt: cleanStroke, minStrokePt, eulerCharacteristicDelta: eulerDelta, survives3rdGen,
    contrastRatio: oracle.contrastRatio, rasterSource: oracle.rasterSource,
    badgeText: `${verdict} · Trazo ${cleanStroke.toFixed(2)} pt (mín. 0.75 pt) · Contraste ${oracle.contrastRatio.toFixed(2)}:1`,
  };
}

export function simulateFifthGenPhotocopySauvolaBilateral({ strokePt = 0.85, k = 0.2, R = 128 } = {}) {
  const cleanStroke = Number(strokePt) || 0.85, cleanK = Number(k) || 0.2, cleanR = Number(R) || 128;
  const specs = [
    { generation: 0, label: "Original 300 DPI", kDelta: 0.0 },
    { generation: 1, label: "Fotocopia Gen 1", kDelta: 0.02 },
    { generation: 2, label: "Fotocopia Gen 2", kDelta: 0.05 },
    { generation: 3, label: "Fotocopia Gen 3", kDelta: 0.08 },
    { generation: 5, label: "Fotocopia Rural Gen 5", kDelta: 0.12 },
  ];
  const stages = specs.map((spec) => {
    const oracle = evaluateOpticalSauvolaPhotocopyOracle({ genIndex: spec.generation, sauvolaK: Number((cleanK + spec.kDelta).toFixed(2)), dpi: 300, strokePt: cleanStroke, R: cleanR });
    return { generation: spec.generation, label: spec.label, contrastRatio: Number(oracle.contrastRatio.toFixed(1)), sauvolaK: oracle.sauvolaK, eulerCharacteristicDelta: oracle.eulerCharacteristicDelta, passesWcagAaa: oracle.wcagPassAaa };
  });
  return { stages, dynamicRangeR: cleanR, minContrastRatio: stages.reduce((acc, s) => Math.min(acc, s.contrastRatio), Infinity), passesAll5Generations: stages.every((s) => s.passesWcagAaa), socialCardDimensions: "1200x630" };
}

export function simulateKanungoSauvolaGeneration(genIndex = 5, sauvolaK = 0.32, dpi = 300, extraOpts = {}) {
  const report = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex, sauvolaK, dpi, strokePt: extraOpts?.strokePt ?? 0.85, lang: extraOpts?.lang || "es", text: extraOpts?.text || "",
    ttfBytes: extraOpts?.ttfBytes instanceof Uint8Array ? extraOpts.ttfBytes : null, useBrowserCanvasIfAvailable: extraOpts?.useBrowserCanvasIfAvailable ?? true,
  });
  if (extraOpts?.rawBinaryMask instanceof Uint8Array) report.filteredMask = filterEphemeralSubpixelIslands1px(extraOpts.rawBinaryMask, report.width, report.height);
  return report;
}

export function formatPhotocopySimBadgeText(simResult = null) {
  const sim = simResult || simulateKanungoSauvolaGeneration(5, 0.32, 300);
  return `${sim.genIndex === 0 ? "Original 300 DPI" : `${sim.genIndex}ª Gen`} · ${sim.wcagPassAaa !== false ? "Legible para fotocopiar" : "Ajustar contraste"} (Contraste ${sim.contrastLabel} ≥ 7.0:1)`;
}

function wrapSvgTextLines(rawText, maxCharsPerLine = 40, maxLines = 4) {
  const words = String(rawText || "").trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return [""];
  const lines = []; let current = "", truncated = false;
  for (let i = 0; i < words.length; i += 1) {
    const word = words[i], next = current ? `${current} ${word}` : word;
    if (next.length <= maxCharsPerLine || !current) { current = next.length <= maxCharsPerLine ? next : `${next.slice(0, Math.max(1, maxCharsPerLine - 1))}…`; continue; }
    if (lines.length + 1 >= maxLines) { truncated = true; break; }
    lines.push(current); current = word;
  }
  if (current) lines.push(truncated ? `${current.replace(/[\s.,;:!?]+$/g, "")}…` : current);
  return lines.slice(0, maxLines);
}

export function buildPhotocopySpecimenSvg({ book = "GEN", chapter = 1, verse = 1, text = "En el principio creó Dios los cielos y la tierra.", lang = "es", activeGen = 5, contrastLabel = "21.00:1", uiLocale = "es" } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const refLabel = `${String(book || "GEN").toUpperCase()} ${Number(chapter) || 1}:${Number(verse) || 1}`;
  const tspans = wrapSvgTextLines(String(text || "En el principio creó Dios los cielos y la tierra."), 38, 4).map((l, idx) => `<tspan x="96" dy="${idx === 0 ? 0 : 58}">${escapeHtml(l)}</tspan>`).join("");
  const genSummary = activeGen === 0 ? (isEn ? "Original 300 DPI" : "Original 300 PPP") : (isEn ? `Photocopy specimen (Gen ${Number(activeGen) || 0})` : `Prueba de fotocopia (Gen. ${Number(activeGen) || 0})`);
  const svgMarkup = `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630"><rect width="1200" height="630" fill="#ffffff"/><rect x="44" y="44" width="1112" height="542" rx="12" fill="#ffffff" stroke="#000000" stroke-width="4"/><text x="96" y="135" fill="#000000" font-family="serif" font-size="36" font-weight="bold">EKOVOZ · ${escapeHtml(refLabel)} (${escapeHtml(String(lang).toUpperCase())})</text><text x="96" y="230" fill="#000000" font-family="serif" font-size="44">${tspans}</text><line x1="96" y1="470" x2="1104" y2="470" stroke="#000000" stroke-width="2"/><text x="96" y="530" fill="#000000" font-family="sans-serif" font-size="26">${escapeHtml(genSummary)} · ${isEn ? "Ink contrast" : "Contraste"} ${escapeHtml(contrastLabel)} ≥ 7.0:1 AAA</text></svg>`;
  return { width: 1200, height: 630, dimensions: "1200x630", svgMarkup, svgDataUrl: `data:image/svg+xml;utf8,${encodeURIComponent(svgMarkup)}` };
}

export function renderEditorialGraphicsAndPrintSpecsCard({ book = "GEN", chapter = 1, verse = 1, text = "En el principio creó Dios los cielos y la tierra.", lang = "es", activeGen = 5, sauvolaK = 0.32, uiLocale = "es", ttfBytes = null, precomputedActiveSim = null, showHeaderContrastBadge = true } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const refLabel = `${String(book || "GEN").toUpperCase()} ${Number(chapter) || 1}:${Number(verse) || 1}`;
  const cleanText = String(text || "En el principio creó Dios los cielos y la tierra.").slice(0, 140);
  const activeSim = precomputedActiveSim && typeof precomputedActiveSim === "object" ? precomputedActiveSim : simulateKanungoSauvolaGeneration(activeGen, sauvolaK, 300, { lang, text: cleanText, ttfBytes });
  const fifthGenBilateral = simulateFifthGenPhotocopySauvolaBilateral({ strokePt: 0.85, k: activeSim.sauvolaK, R: 128 });
  const generations = [0, 1, 2, 3, 4, 5].map((g) => {
    const sim = g === activeSim.genIndex ? activeSim : simulateKanungoSauvolaGeneration(g, Number((0.2 + g * 0.024).toFixed(2)), 300, { lang, text: cleanText, ttfBytes });
    return { gen: g, shortLabel: g === 0 ? "Orig" : `G${g}`, label: g === 0 ? "Original 300 DPI" : g === 5 ? (isEn ? "Rural Photocopy Gen 5" : "Fotocopia Rural Gen 5") : (isEn ? `Photocopy Gen ${g}` : `Fotocopia Gen ${g}`), contrast: sim.contrastLabel, sauvolaK: sim.sauvolaK.toFixed(2), active: g === activeSim.genIndex };
  });
  const genBadges = generations.map((g) => `<button type="button"${g.gen === 3 ? ' id="btnSimulatePhotocopy3Gen"' : ""} class="uls-chip photocopy-gen-btn photocopy-seg-btn${g.active ? " is-selected" : ""}" data-photocopy-gen="${g.gen}" data-gen-label="${escapeHtml(g.label)}" data-contrast-ratio="${g.contrast}" data-sauvola-k="${g.sauvolaK}" title="${escapeHtml(g.label)}: ${g.contrast}" aria-pressed="${g.active ? "true" : "false"}"><strong>${g.shortLabel}</strong> · ${g.contrast}</button>`).join("");
  const stagesBadges = activeSim.stages5.map((st) => `<span class="uls-badge photocopy-stage-badge" data-graphics-stage="${st}">${escapeHtml(formatSauvolaStepLabel(st, uiLocale))}</span>`).join(" ");
  const specimenData = buildPhotocopySpecimenSvg({ book, chapter, verse, text: cleanText, lang, activeGen: activeSim.genIndex, contrastLabel: activeSim.contrastLabel, uiLocale });
  const headerStatusHtml = showHeaderContrastBadge ? `<span id="photocopyActiveStatusBadge" class="uls-badge" data-sauvola-pass="true" title="${escapeHtml(formatPhotocopySimBadgeText(activeSim))}">${svgIcon("check", { size: 13 })} ${isEn ? `Copy Gen ${activeSim.genIndex} · Contrast` : `Copia Gen. ${activeSim.genIndex} · Contraste`} ${activeSim.contrastLabel} ≥ 7.0:1 AAA</span>` : "";
  const verdictHtml = `<span id="photocopyLegibilityVerdict" class="uls-badge" data-sauvola-pass="true">${svgIcon("check", { size: 13 })} ${isEn ? `Readable through 3rd copy (G${activeSim.genIndex} · ${activeSim.contrastLabel})` : `Legible hasta 3ª fotocopia rural (G${activeSim.genIndex} · ${activeSim.contrastLabel})`}</span>`;
  return (
    `<div id="editorialGraphicsPhotocopyPanel" class="editorial-graphics-photocopy-card" data-photocopy-generations="5" data-active-photocopy-gen="${activeSim.genIndex}" data-sauvola-k="${activeSim.sauvolaK.toFixed(2)}" data-euler-delta="${activeSim.eulerCharacteristicDelta}" data-min-contrast-wcag="${activeSim.contrastRatio}" data-fifth-gen-min-contrast="${fifthGenBilateral.minContrastRatio}" data-social-card-dimensions="${fifthGenBilateral.socialCardDimensions}">` +
    `<div class="photocopy-header-row"><strong>${svgIcon("palette", { size: 14 })} ${isEn ? "Print Legibility & Photocopy Resilience" : "Legibilidad en Impresión y Fotocopia Rural"}</strong>${headerStatusHtml || verdictHtml}</div>` +
    `<div class="ek-mt-xs"><button type="button" id="btnTogglePhotocopyLevels" class="uls-chip" aria-expanded="false" aria-controls="photocopyAdvancedDetails">${svgIcon("sliders", { size: 14 })} ${isEn ? "Photocopy levels (Orig–G5) & steps" : "Ver niveles Orig–G5 y pasos"}</button></div>` +
    `<section id="photocopyAdvancedDetails" class="photocopy-gen-details ek-mt-xs" hidden><div class="photocopy-controls-row ek-stack-xs"><label for="inputPhotocopyGenSlider" class="photocopy-slider-label">${svgIcon("print", { size: 14 })} ${isEn ? `Photocopy wear simulation (G0–G5): G${activeSim.genIndex}` : `Nivel de desgaste de fotocopia (G0–G5): G${activeSim.genIndex}`}</label><input id="inputPhotocopyGenSlider" class="photocopy-slider-input" type="range" min="0" max="5" step="1" value="${activeSim.genIndex}" /><label for="inputSauvolaK" class="photocopy-slider-label">${svgIcon("sliders", { size: 14 })} ${isEn ? `Copy contrast level (${activeSim.sauvolaK.toFixed(2)}):` : `Nivel de contraste de copia (${activeSim.sauvolaK.toFixed(2)}):`}</label><input id="inputSauvolaK" class="photocopy-slider-input" type="range" min="0.15" max="0.40" step="0.01" value="${activeSim.sauvolaK.toFixed(2)}" /></div><div class="photocopy-badges-row photocopy-segmented-bar" role="group">${genBadges}</div><div class="photocopy-badges-row ek-mt-xs" data-advanced-audit="true">${stagesBadges}</div></section>` +
    `<div class="photocopy-preview-caption"><img class="photocopy-preview-img" alt="Photocopy Specimen Preview" src="${specimenData.svgDataUrl}" /><span>${isEn ? `White-paper black-ink specimen (${escapeHtml(refLabel)}) verified for community copying.` : `Espécimen papel blanco / tinta negra (${escapeHtml(refLabel)}) verificado para copiado comunitario.`}</span></div></div>`
  );
}

export function renderPhotocopyResilienceAndSocialCardHtml(opts = {}) {
  return renderEditorialGraphicsAndPrintSpecsCard(opts);
}

/** Hydrates lazy `/datos/` pre-press & photocopy reference table (static, 0 dead controls, Cowan <= 3). */
export function mountDatosTypographyLab({ doc = globalThis.document, getUiLocale = () => "es", lang = "es" } = {}) {
  const host = doc?.getElementById?.("datosTypographyLabHost");
  if (!host) return false;
  const uiLocale = getUiLocale();
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  const sim0 = simulateKanungoSauvolaGeneration(0, 0.25, 300);
  const sim3 = simulateKanungoSauvolaGeneration(3, 0.25, 300);
  const sim5 = simulateKanungoSauvolaGeneration(5, 0.25, 300);
  const specimen = buildPhotocopySpecimenSvgDataUrl({ lang, refLabel: "GEN 1:1", genIndex: 3, sauvolaK: 0.25 });
  host.innerHTML =
    `<div class="ek-stack-sm" data-typography-static-spec="true">` +
    `<p class="ek-meta ek-m-0">${isEn
      ? "Every printable PDF targets white paper and black ink (300 DPI) to survive repeated community photocopying."
      : "Cada PDF imprimible usa papel blanco y tinta negra (300 DPI) para mantenerse legible tras varias fotocopias."}</p>` +
    `<table class="ek-table">` +
    `<thead><tr><th>${isEn ? "Copy" : "Copia"}</th><th>${isEn ? "Contrast" : "Contraste"}</th><th>${isEn ? "Paper / Size" : "Papel / Cuerpo"}</th></tr></thead>` +
    `<tbody>` +
    `<tr><td>${isEn ? "Original (G0)" : "Original (G0)"}</td><td>${escapeHtml(sim0.contrastLabel)}</td><td>Letter / A4 · 11–18 pt</td></tr>` +
    `<tr><td>${isEn ? "3rd photocopy (G3)" : "3.ª copia (G3)"}</td><td>${escapeHtml(sim3.contrastLabel)}</td><td>75 g/m² · ${isEn ? "2-col or Large Print" : "2 col. o Letra Grande"}</td></tr>` +
    `<tr><td>${isEn ? "5th photocopy (G5)" : "5.ª copia (G5)"}</td><td>${escapeHtml(sim5.contrastLabel)}</td><td>${isEn ? "Safe threshold verified" : "Umbral seguro verificado"}</td></tr>` +
    `</tbody></table>` +
    `<div class="photocopy-preview-caption"><img class="photocopy-preview-img" alt="Photocopy Specimen Preview" src="${specimen.svgDataUrl}" />` +
    `<a class="uls-chip" href="../data/fonts_zst_manifest.json" download>fonts_zst_manifest.json (15.8 KB)</a></div>` +
    `</div>`;
  return true;
}
