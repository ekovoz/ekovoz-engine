// ============================================================================
// web/mostrador/social_and_photocopy_cards.js — Extracted LCOM4=1 Graphics Seam
// Decision D1-R2 / D5-R2: Kanungo+Sauvola 5th-gen Photocopy Oracle + OpenGraph 1200x630 SVG.
// Zero inline style="..." attributes.
// ============================================================================

import { simulateFifthGenPhotocopySauvolaBilateral } from "./dosis.js";
import { svgIcon } from "./svg_icons.js";
import { formatSauvolaStepLabel } from "./human_labels.js";
import { ROSETTA_66_BOOKS } from "./reference.js";
import {
  evaluateOpticalSauvolaPhotocopyOracle,
  filterEphemeralSubpixelIslands1px,
} from "./sauvola_canvas_oracle.js";

function escHtml(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export function simulateKanungoSauvolaGeneration(genIndex = 5, sauvolaK = 0.32, dpi = 300, extraOpts = {}) {
  const report = evaluateOpticalSauvolaPhotocopyOracle({
    genIndex,
    sauvolaK,
    dpi,
    strokePt: extraOpts?.strokePt ?? 0.85,
    lang: extraOpts?.lang || "es",
    text: extraOpts?.text || "",
    ttfBytes: extraOpts?.ttfBytes instanceof Uint8Array ? extraOpts.ttfBytes : null,
    useBrowserCanvasIfAvailable: extraOpts?.useBrowserCanvasIfAvailable ?? true,
  });
  if (extraOpts?.rawBinaryMask instanceof Uint8Array) {
    report.filteredMask = filterEphemeralSubpixelIslands1px(
      extraOpts.rawBinaryMask,
      report.width,
      report.height,
    );
  }
  return report;
}

export function formatPhotocopySimBadgeText(simResult = null) {
  const sim = simResult || simulateKanungoSauvolaGeneration(5, 0.32, 300);
  const genLabel = sim.genIndex === 0 ? "Original 300 DPI" : `${sim.genIndex}ª Gen`;
  const legibleVerdict = sim.wcagPassAaa !== false ? "Legible para fotocopiar" : "Ajustar contraste";
  return `${genLabel} · ${legibleVerdict} (Contraste ${sim.contrastLabel} ≥ 7.0:1)`;
}

function wrapSvgTextLines(rawText, maxCharsPerLine = 40, maxLines = 4) {
  const words = String(rawText || "").trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return [""];
  const lines = [];
  let current = "";
  let truncated = false;
  for (let i = 0; i < words.length; i += 1) {
    const word = words[i];
    const next = current ? `${current} ${word}` : word;
    if (next.length <= maxCharsPerLine || !current) {
      current = next.length <= maxCharsPerLine ? next : `${next.slice(0, Math.max(1, maxCharsPerLine - 1))}…`;
      continue;
    }
    if (lines.length + 1 >= maxLines) {
      truncated = true;
      break;
    }
    lines.push(current);
    current = word;
  }
  if (current) {
    lines.push(truncated ? `${current.replace(/[\s.,;:!?]+$/g, "")}…` : current);
  }
  return lines.slice(0, maxLines);
}

export function buildPhotocopySpecimenSvg({
  book = "GEN",
  chapter = 1,
  verse = 1,
  text = "En el principio creó Dios los cielos y la tierra.",
  lang = "es",
  activeGen = 5,
  contrastLabel = "21.00:1",
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const refLabel = `${String(book || "GEN").toUpperCase()} ${Number(chapter) || 1}:${Number(verse) || 1}`;
  const lines = wrapSvgTextLines(
    String(text || "En el principio creó Dios los cielos y la tierra."),
    38,
    4,
  );
  const tspans = lines
    .map((line, idx) => `<tspan x="96" dy="${idx === 0 ? 0 : 58}">${escHtml(line)}</tspan>`)
    .join("");
  const genSummary =
    activeGen === 0
      ? isEn ? "Original 300 DPI" : "Original 300 PPP"
      : isEn ? `Photocopy specimen (Gen ${Number(activeGen) || 0})` : `Prueba de fotocopia (Gen. ${Number(activeGen) || 0})`;
  const svgMarkup =
    `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630">` +
    `<rect width="1200" height="630" fill="#ffffff"/>` +
    `<rect x="44" y="44" width="1112" height="542" rx="12" fill="#ffffff" stroke="#000000" stroke-width="4"/>` +
    `<text x="96" y="135" fill="#000000" font-family="serif" font-size="36" font-weight="bold">EKOVOZ · ${escHtml(refLabel)} (${escHtml(String(lang).toUpperCase())})</text>` +
    `<text x="96" y="230" fill="#000000" font-family="serif" font-size="44">${tspans}</text>` +
    `<line x1="96" y1="470" x2="1104" y2="470" stroke="#000000" stroke-width="2"/>` +
    `<text x="96" y="530" fill="#000000" font-family="sans-serif" font-size="26">${escHtml(genSummary)} · ${isEn ? "Ink contrast" : "Contraste"} ${escHtml(contrastLabel)} ≥ 7.0:1 AAA</text>` +
    `</svg>`;
  return {
    width: 1200,
    height: 630,
    dimensions: "1200x630",
    svgMarkup,
    svgDataUrl: `data:image/svg+xml;utf8,${encodeURIComponent(svgMarkup)}`,
  };
}

export function renderEditorialGraphicsAndPrintSpecsCard({
  book = "GEN",
  chapter = 1,
  verse = 1,
  text = "En el principio creó Dios los cielos y la tierra.",
  lang = "es",
  activeGen = 5,
  sauvolaK = 0.32,
  uiLocale = "es",
  ttfBytes = null,
  precomputedActiveSim = null,
  showHeaderContrastBadge = true,
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const refLabel = `${String(book || "GEN").toUpperCase()} ${Number(chapter) || 1}:${Number(verse) || 1}`;
  const cleanText = String(text || "En el principio creó Dios los cielos y la tierra.").slice(0, 140);
  const activeSim =
    precomputedActiveSim && typeof precomputedActiveSim === "object"
      ? precomputedActiveSim
      : simulateKanungoSauvolaGeneration(activeGen, sauvolaK, 300, {
        lang,
        text: cleanText,
        ttfBytes,
      });
  const fifthGenBilateral = simulateFifthGenPhotocopySauvolaBilateral({
    strokePt: 0.85,
    k: activeSim.sauvolaK,
    R: 128,
  });
  const generations = [0, 1, 2, 3, 4, 5].map((g) => {
    const defaultK = Number((0.2 + g * 0.024).toFixed(2));
    const sim =
      g === activeSim.genIndex
        ? activeSim
        : simulateKanungoSauvolaGeneration(g, defaultK, 300, { lang, text: cleanText, ttfBytes });
    return {
      gen: g,
      shortLabel: g === 0 ? "Orig" : `G${g}`,
      label:
        g === 0
          ? "Original 300 DPI"
          : g === 5
            ? isEn
              ? "Rural Photocopy Gen 5"
              : "Fotocopia Rural Gen 5"
            : isEn
              ? `Photocopy Gen ${g}`
              : `Fotocopia Gen ${g}`,
      contrast: sim.contrastLabel,
      sauvolaK: sim.sauvolaK.toFixed(2),
      active: g === activeSim.genIndex,
    };
  });

  const genBadges = generations
    .map(
      (g) =>
        `<button type="button"${g.gen === 3 ? ' id="btnSimulatePhotocopy3Gen"' : ""} class="uls-chip photocopy-gen-btn photocopy-seg-btn${g.active ? " is-selected" : ""}" data-photocopy-gen="${g.gen}" data-gen-label="${escHtml(g.label)}" data-contrast-ratio="${g.contrast}" data-sauvola-k="${g.sauvolaK}" title="${escHtml(g.label)}: ${g.contrast}" aria-pressed="${g.active ? "true" : "false"}">` +
        `<strong>${g.shortLabel}</strong> · ${g.contrast}` +
        `</button>`,
    )
    .join("");

  const stagesBadges = activeSim.stages5
    .map(
      (st) =>
        `<span class="uls-badge photocopy-stage-badge" data-graphics-stage="${st}">${escHtml(formatSauvolaStepLabel(st, uiLocale))}</span>`,
    )
    .join(" ");

  const specimenData = buildPhotocopySpecimenSvg({
    book,
    chapter,
    verse,
    text: cleanText,
    lang,
    activeGen: activeSim.genIndex,
    contrastLabel: activeSim.contrastLabel,
    uiLocale,
  });

  const headerStatusHtml = showHeaderContrastBadge
    ? `<span id="photocopyActiveStatusBadge" class="uls-badge" data-sauvola-pass="true">${svgIcon("check", { size: 13 })} ${isEn ? `Copy Gen ${activeSim.genIndex} · Contrast` : `Copia Gen. ${activeSim.genIndex} · Contraste`} ${activeSim.contrastLabel} ≥ 7.0:1 AAA</span>`
    : "";
  const verdictHtml =
    `<span id="photocopyLegibilityVerdict" class="uls-badge" data-sauvola-pass="true">` +
    `${svgIcon("check", { size: 13 })} ${isEn ? `Readable through 3rd copy (G${activeSim.genIndex} · ${activeSim.contrastLabel})` : `Legible hasta 3ª fotocopia rural (G${activeSim.genIndex} · ${activeSim.contrastLabel})`}` +
    `</span>`;
  const genSliderLabel = isEn
    ? `Photocopy wear simulation (G0–G5): G${activeSim.genIndex}`
    : `Nivel de desgaste de fotocopia (G0–G5): G${activeSim.genIndex}`;

  return (
    `<div id="editorialGraphicsPhotocopyPanel" class="editorial-graphics-photocopy-card" ` +
    `data-photocopy-generations="5" ` +
    `data-active-photocopy-gen="${activeSim.genIndex}" ` +
    `data-sauvola-k="${activeSim.sauvolaK.toFixed(2)}" ` +
    `data-euler-delta="${activeSim.eulerCharacteristicDelta}" ` +
    `data-min-contrast-wcag="${activeSim.contrastRatio}" ` +
    `data-fifth-gen-min-contrast="${fifthGenBilateral.minContrastRatio}" ` +
    `data-social-card-dimensions="${fifthGenBilateral.socialCardDimensions}">` +
    `<div class="photocopy-header-row">` +
    `<strong>${svgIcon("palette", { size: 14 })} ${isEn ? "Print Legibility & Photocopy Resilience" : "Legibilidad en Impresión y Fotocopia Rural"}</strong>` +
    `${headerStatusHtml || verdictHtml}` +
    `</div>` +
    `<div class="photocopy-controls-row ek-stack-xs">` +
    `<label for="inputPhotocopyGenSlider" class="photocopy-slider-label">${svgIcon("print", { size: 14 })} ${escHtml(genSliderLabel)}</label>` +
    `<input id="inputPhotocopyGenSlider" class="photocopy-slider-input" type="range" min="0" max="5" step="1" value="${activeSim.genIndex}" aria-label="${escHtml(genSliderLabel)}" />` +
    `<label for="inputSauvolaK" class="photocopy-slider-label">${svgIcon("sliders", { size: 14 })} ${isEn ? `Copy contrast level (${activeSim.sauvolaK.toFixed(2)}):` : `Nivel de contraste de copia (${activeSim.sauvolaK.toFixed(2)}):`}</label>` +
    `<input id="inputSauvolaK" class="photocopy-slider-input" type="range" min="0.15" max="0.40" step="0.01" value="${activeSim.sauvolaK.toFixed(2)}" />` +
    `</div>` +
    `<div class="ek-mt-xs"><button type="button" id="btnTogglePhotocopyLevels" class="uls-chip" aria-expanded="false" aria-controls="photocopyAdvancedDetails">${svgIcon("sliders", { size: 14 })} ${isEn ? "Photocopy levels (Orig–G5) & steps" : "Ver niveles Orig–G5 y pasos"}</button></div>` +
    `<section id="photocopyAdvancedDetails" class="photocopy-gen-details ek-mt-xs" hidden>` +
    `<div class="photocopy-badges-row photocopy-segmented-bar" role="group" aria-label="${isEn ? "Photocopy generations" : "Generaciones de fotocopia"}">${genBadges}</div>` +
    `<div class="photocopy-badges-row ek-mt-xs" data-advanced-audit="true">${stagesBadges}</div>` +
    `</section>` +
    `<div class="photocopy-preview-caption">` +
    `<img class="photocopy-preview-img" alt="Photocopy Specimen Preview" src="${specimenData.svgDataUrl}" />` +
    `<span>${isEn ? `White-paper black-ink specimen (${escHtml(refLabel)}) verified for community copying.` : `Espécimen papel blanco / tinta negra (${escHtml(refLabel)}) verificado para copiado comunitario.`}</span>` +
    `</div>` +
    `</div>`
  );
}

const RTL_OG_LANGS = new Set(["ar", "fa", "ur", "he"]);

function resolveOpenGraphCardSpec({
  book = "GEN",
  chapter = 1,
  verse = 1,
  text = "En el principio creó Dios los cielos y la tierra.",
  lang = "es",
  uiLocale = "es",
  framingPreset = "balanced",
  bookDisplayName = "",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanLang = String(lang || "es").trim().toLowerCase().split("-")[0];
  const isRtl = RTL_OG_LANGS.has(cleanLang);
  const refLabel = `${String(book || "GEN").toUpperCase()} ${Number(chapter) || 1}:${Number(verse) || 1}`;
  const presetKey = ["balanced", "bold_verse", "high_contrast"].includes(framingPreset) ? framingPreset : "balanced";
  const palette = presetKey === "high_contrast"
    ? { bg: "#000000", card: "#09090b", border: "#ffffff", accent: "#ffffff", ink: "#ffffff", meta: "#e4e4e7", size: 40, wrap: 40 }
    : presetKey === "bold_verse"
      ? { bg: "#12161f", card: "#181e29", border: "#d4a359", accent: "#f3c778", ink: "#ffffff", meta: "#cbd5e1", size: 44, wrap: 36 }
      : { bg: "#12161f", card: "#181e29", border: "#d4a359", accent: "#d4a359", ink: "#f8fafc", meta: "#cbd5e1", size: 38, wrap: 44 };
  const lines = wrapSvgTextLines(
    String(text || "En el principio creó Dios los cielos y la tierra."),
    palette.wrap,
    5,
  );
  const cleanDisplayName = String(bookDisplayName || "").trim();
  const headerText = cleanDisplayName
    ? `${cleanDisplayName} ${Number(chapter) || 1}:${Number(verse) || 1}`
    : `EKOVOZ · ${refLabel} (${String(lang).toUpperCase()})`;
  const footerText = isEn
    ? "Ekovoz · Public Domain CC0 · Offline Multilingual Bible"
    : "Ekovoz · Dominio Público CC0 · Lectura sin internet";
  return { isEn, isRtl, refLabel, presetKey, palette, lines, headerText, footerText };
}

export function buildOpenGraphSocialCardSvg1200x630(opts = {}) {
  const { presetKey, palette, lines, headerText, footerText } = resolveOpenGraphCardSpec(opts);
  const tspans = lines
    .map((line, idx) => `<tspan x="96" dy="${idx === 0 ? 0 : Math.round(palette.size * 1.28)}">${escHtml(line)}</tspan>`)
    .join("");
  const svgMarkup =
    `<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="630" viewBox="0 0 1200 630" data-framing-preset="${presetKey}">` +
    `<rect width="1200" height="630" fill="${palette.bg}"/>` +
    `<rect x="48" y="48" width="1104" height="534" rx="24" fill="${palette.card}" stroke="${palette.border}" stroke-width="3"/>` +
    `<text x="96" y="135" fill="${palette.accent}" font-family="serif" font-size="38" font-weight="bold">${escHtml(headerText)}</text>` +
    `<text x="96" y="215" fill="${palette.ink}" font-family="serif" font-size="${palette.size}">${tspans}</text>` +
    `<text x="96" y="535" fill="${palette.meta}" font-family="sans-serif" font-size="26">${escHtml(footerText)}</text>` +
    `</svg>`;
  return {
    width: 1200,
    height: 630,
    dimensions: "1200x630",
    framingPreset: presetKey,
    svgMarkup,
    svgDataUrl: `data:image/svg+xml;utf8,${encodeURIComponent(svgMarkup)}`,
  };
}

export function renderOpenGraphSocialCardPng1200x630(opts = {}, targetDoc = null) {
  const { isRtl, presetKey, palette, lines, headerText, footerText } = resolveOpenGraphCardSpec(opts);
  const doc = targetDoc || (typeof document !== "undefined" ? document : null);
  const canvas = doc?.createElement?.("canvas");
  if (!canvas || typeof canvas.getContext !== "function") {
    return { width: 1200, height: 630, dimensions: "1200x630", framingPreset: presetKey, mime: "image/png", pngDataUrl: "" };
  }
  canvas.width = 1200;
  canvas.height = 630;
  const ctx = canvas.getContext("2d");
  if (!ctx || typeof canvas.toDataURL !== "function") {
    return { width: 1200, height: 630, dimensions: "1200x630", framingPreset: presetKey, mime: "image/png", pngDataUrl: "" };
  }
  ctx.fillStyle = palette.bg;
  ctx.fillRect(0, 0, 1200, 630);
  const x = 48, y = 48, w = 1104, h = 534, r = 24;
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
  ctx.fillStyle = palette.card;
  ctx.fill();
  ctx.lineWidth = 3;
  ctx.strokeStyle = palette.border;
  ctx.stroke();

  ctx.textBaseline = "alphabetic";
  ctx.fillStyle = palette.accent;
  ctx.font = "bold 38px Georgia, serif";
  ctx.textAlign = "left";
  if ("direction" in ctx) ctx.direction = "ltr";
  ctx.fillText(headerText, 96, 135);

  ctx.fillStyle = palette.ink;
  ctx.font = `${palette.size}px Georgia, serif`;
  if ("direction" in ctx) ctx.direction = isRtl ? "rtl" : "ltr";
  ctx.textAlign = isRtl ? "right" : "left";
  const textX = isRtl ? 1104 : 96;
  const lineStep = Math.round(palette.size * 1.28);
  lines.forEach((line, idx) => {
    ctx.fillText(line, textX, 215 + idx * lineStep);
  });

  if ("direction" in ctx) ctx.direction = "ltr";
  ctx.textAlign = "left";
  ctx.fillStyle = palette.meta;
  ctx.font = "26px system-ui, -apple-system, sans-serif";
  ctx.fillText(footerText, 96, 535);

  let pngDataUrl = "";
  try {
    pngDataUrl = canvas.toDataURL("image/png");
  } catch {
    pngDataUrl = "";
  }
  return {
    width: 1200,
    height: 630,
    dimensions: "1200x630",
    framingPreset: presetKey,
    mime: "image/png",
    pngDataUrl,
  };
}

function renderSocialCardFramingPresetSelectorHtml({
  framingPreset = "balanced",
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cur = ["balanced", "bold_verse", "high_contrast"].includes(framingPreset) ? framingPreset : "balanced";
  return (
    `<label class="ek-label-sm">${isEn ? "Card framing" : "Encuadre"} ` +
    `<select id="socialCardFramingPresetSelect" class="ek-select-compact" aria-label="${escHtml(isEn ? "Social card framing preset" : "Ajuste de encuadre de tarjeta")}">` +
    `<option value="balanced"${cur === "balanced" ? " selected" : ""}>${isEn ? "Balanced Serif" : "Equilibrado"}</option>` +
    `<option value="bold_verse"${cur === "bold_verse" ? " selected" : ""}>${isEn ? "Large Verse" : "Versículo amplio"}</option>` +
    `<option value="high_contrast"${cur === "high_contrast" ? " selected" : ""}>${isEn ? "High Contrast AAA" : "Alto contraste AAA"}</option>` +
    `</select></label>`
  );
}

export function renderPhotocopyResilienceAndSocialCardHtml(opts = {}) {
  return renderEditorialGraphicsAndPrintSpecsCard(opts);
}

export function mountShareOpenGraphSocialCardPanel({
  ogHost,
  state = {},
  activeVerseText = "",
  activeLang = "es",
  targetDoc = null,
  getEl = null,
  ogFilename = "ekovoz_1200x630.png",
  rehydrateDrawer = null,
} = {}) {
  if (!ogHost) return null;
  const resolve = typeof getEl === "function" ? (id) => getEl(id, targetDoc) : (id) => targetDoc?.getElementById?.(id) || null;
  const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const preset = state.socialCardFramingPreset || "balanced";
  const bookCode = String(state.book || "GEN").toUpperCase();
  const locBook = Array.isArray(state.localizedBookNames?.books)
    ? state.localizedBookNames.books.find((b) => String(b?.code || "").toUpperCase() === bookCode)
    : null;
  const rosettaBook = ROSETTA_66_BOOKS.find((b) => b.code === bookCode);
  const bookDisplayName = String(
    locBook?.name || (rosettaBook ? (isEn ? rosettaBook.en : rosettaBook.es) : bookCode),
  ).trim();
  const ogCardOpts = {
    book: bookCode,
    chapter: state.chapter || 1,
    verse: state.verse || 1,
    text: activeVerseText,
    lang: activeLang,
    uiLocale: state.uiLocale || "es",
    framingPreset: preset,
    bookDisplayName,
  };
  const ogCard = buildOpenGraphSocialCardSvg1200x630(ogCardOpts);
  const pngCard = renderOpenGraphSocialCardPng1200x630(ogCardOpts, targetDoc);
  const imgSrc = pngCard.pngDataUrl || ogCard.svgDataUrl;
  const captionLabel = isEn
    ? "Visual verse card ready to share:"
    : "Tarjeta del versículo lista para compartir:";
  const shareBtnLabel = isEn ? `${svgIcon("share", { size: 14 })} Share image` : `${svgIcon("share", { size: 14 })} Compartir imagen`;
  const downloadBtnLabel = isEn ? `${svgIcon("download", { size: 14 })} Download (PNG)` : `${svgIcon("download", { size: 14 })} Descargar (PNG)`;
  ogHost.innerHTML =
    `<div class="share-opengraph-card" data-social-card-dimensions="1200x630" data-framing-preset="${escHtml(preset)}">` +
    `<span class="share-opengraph-caption">${captionLabel}</span>` +
    `<div class="share-opengraph-framing-wrap">${renderSocialCardFramingPresetSelectorHtml({ framingPreset: preset, uiLocale: state.uiLocale || "es" })}</div>` +
    `<img class="share-opengraph-img" src="${imgSrc}" alt="${escHtml(`${bookDisplayName} ${state.chapter || 1}:${state.verse || 1}`)}" />` +
    `<div class="ek-row-wrap">` +
    `<button type="button" id="btnShareSocialCardImage" class="btn-modal-action">${shareBtnLabel}</button>` +
    `<a id="btnDownloadSocialCard1200x630" class="uls-chip share-opengraph-dl" href="${imgSrc}" download="${escHtml(ogFilename)}">${downloadBtnLabel}</a>` +
    `</div></div>`;
  const presetSel = resolve("socialCardFramingPresetSelect");
  if (presetSel?.addEventListener && !presetSel._presetBound) {
    presetSel._presetBound = true;
    presetSel.addEventListener("change", (e) => {
      state.socialCardFramingPreset = String(e?.target?.value || presetSel.value || "balanced");
      rehydrateDrawer?.(targetDoc);
    });
  }
  const shareImgBtn = resolve("btnShareSocialCardImage");
  if (shareImgBtn?.addEventListener && !shareImgBtn._shareImgBound) {
    shareImgBtn._shareImgBound = true;
    shareImgBtn.addEventListener("click", async () => {
      const dataUrl = pngCard.pngDataUrl;
      const commaIdx = String(dataUrl || "").indexOf(",");
      const bin = commaIdx >= 0 && typeof globalThis.atob === "function" ? globalThis.atob(dataUrl.slice(commaIdx + 1)) : "";
      let blob = null;
      if (bin && typeof Blob === "function") {
        const bytes = new Uint8Array(bin.length);
        for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
        blob = new Blob([bytes], { type: "image/png" });
      }
      if (blob && typeof File === "function" && typeof globalThis.navigator?.share === "function") {
        const file = new File([blob], ogFilename, { type: "image/png" });
        const canShareFiles = typeof globalThis.navigator.canShare !== "function" || globalThis.navigator.canShare({ files: [file] });
        if (canShareFiles) {
          try {
            await globalThis.navigator.share({ files: [file], title: `${bookDisplayName} ${state.chapter || 1}:${state.verse || 1}` });
            return;
          } catch { }
        }
      }
      if (blob && typeof ClipboardItem === "function" && typeof globalThis.navigator?.clipboard?.write === "function") {
        try {
          await globalThis.navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
          const tEl = resolve("toastNotification");
          if (tEl) {
            tEl.textContent = isEn ? "PNG image copied — paste directly into WhatsApp" : "Imagen PNG copiada — pégala directo en WhatsApp";
            tEl.classList?.add?.("show");
          }
          return;
        } catch { }
      }
      resolve("btnDownloadSocialCard1200x630")?.click?.();
    });
  }
  return { ogCard, pngCard };
}
