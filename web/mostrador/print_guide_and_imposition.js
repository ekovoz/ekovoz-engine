import { escapeHtml, svgIcon } from "./bridge_and_chapter.js";
import { SEED_PACKS_FALLBACK_COUNT } from "./data_layer_catalog.js";
import {
  resolveSafeDownloadFilename,
  NATURAL_PRINT_STAGE_PRESETS,
  renderPrintStageRibbonHtml,
  resolvePrintStageDescriptorsForTier,
  computeKindlePrintBudget,
  renderImpositionAndLayoutPreviewHtml,
  resolveMacroTandaForBlock,
  planSequential16MacroTandasGeneration,
} from "./dosis_editions_catalog.js";
import {
  buildCssPagedMediaPrintHtml,
  dispatchTandaWorkerJob,
  syncDose2AndDose3LinksForActiveLang,
  extractGlyphContoursWithWorkerWasm,
} from "./dosis.js";
import { storeWorkerTandaPdfResult, filterBookEntriesRange, renderPrintDrawerPanelsSyncInDrawer } from "./drawer_print.js";
import { mountOfflineFontNoticeWithLocalImporter } from "./font_vault_codec.js";
import { isRtlLocale } from "./i18n.js";
import { resolveActiveWorkDrawerContext } from "./state_store.js";
import { attachRovingTabindex } from "./surface_contracts.js";
import { encodePaperFormatCode } from "./tanda_print_worker.js";

// --- [print_work_and_photocopy.js] ---
// ============================================================================
// web/mostrador/print_work_and_photocopy.js — Submódulo de Contexto Multi-Obra,
// Papel SSOT (A4 / US-LETTER), Oráculo Unificado Sauvola y Vista Braille B70
// Decisiones D2-R9, D5-R9, D6-R9, D8-R9 · Cero estilos inline · Costura limpia
// ============================================================================

function normalizeStandardPaperFormat(raw = "a4") {
const clean = String(raw || "a4").trim().toLowerCase();
if (/^(letter|us[-_]?letter|carta)$/.test(clean)) return "letter";
if (clean.includes("a3")) return "a3";
if (clean.includes("folio") || clean.includes("oficio")) return "folio";
return "a4";
}

export function resolveUnifiedSauvolaState(state = {}) {
const genIndex = Number.isInteger(state?.photocopyGen)
? Math.max(0, Math.min(5, state.photocopyGen))
: 3;
const rawK = Number(state?.sauvolaK);
const sauvolaK =
Number.isFinite(rawK) && rawK > 0
? Math.max(0.15, Math.min(0.45, Number(rawK.toFixed(2))))
: 0.25;
return {
genIndex,
sauvolaK,
dpi: 300,
R: 128,
};
}

export function renderPrintActiveWorkBannerHtml(state = {}) {
const workCtx = resolveActiveWorkDrawerContext(state);
if (!workCtx.isSisterWork) return "";
const isEn = !String(state?.uiLocale || "es").trim().toLowerCase().startsWith("es");
const scopeCopy =
workCtx.activeWork === "felices"
? isEn
? "Prints 27 bilingual plates / selected paper format alongside the passage anchor."
: "Imprime las 27 láminas bilingües / tamaño activo junto con el pasaje bíblico ancla."
: isEn
? "Prints continuous Gospel manuals (1..N or 4N booklet) in the active paper format."
: "Imprime los manuales continuos de Evangelios (libro 1..N o cuadernillo 4N) en el papel activo.";
const paperNow = normalizeStandardPaperFormat(state?.paperFormat || "a4");
const paperNote = paperNow === "letter" ? (isEn ? "Letter" : "Carta") : paperNow.toUpperCase();
const bibleToggleBtn = `<button type="button" class="uls-chip" data-work-print-toggle-bible="true" aria-expanded="${state?.showBibleAnchorPrint ? "true" : "false"}">${svgIcon("book", { size: 14 })} ${isEn ? "Related Bible options" : "Lectura bíblica relacionada"}</button>`;
const workQuickHtml = workCtx.activeWork === "felices"
? `<div class="ek-row-wrap ek-mt-xs" data-work-print-controls="felices"><span class="ek-meta">${isEn ? `Paper (${paperNote}) & PDFs on main page` : `Papel (${paperNote}) y PDFs en la pantalla principal`}</span>${bibleToggleBtn}</div>`
: `<div class="ek-row-wrap ek-mt-xs" data-work-print-controls="evangelios">` +
`<button type="button" class="uls-chip" data-work-print-action="evangelios-1n">${isEn ? "Manual 1..N" : "Libro 1..N"}</button>` +
`<button type="button" class="uls-chip" data-work-print-action="evangelios-4n">${isEn ? "Folded 4N" : "Cuadernillo 4N"}</button>` +
bibleToggleBtn +
`</div>`;
return (
`<aside id="printActiveWorkBanner" class="work-context-drawer-banner" data-active-work="${escapeHtml(workCtx.activeWork)}">` +
`<strong>${escapeHtml(workCtx.bannerText)}</strong>` +
`<span class="ek-meta"> · ${escapeHtml(scopeCopy)}</span>${workQuickHtml}` +
`</aside>`
);
}

export function mountOrUpdatePrintActiveWorkBanner(sheetEl, targetDoc, state = {}) {
if (!sheetEl) return null;
const html = renderPrintActiveWorkBannerHtml(state);
sheetEl.setAttribute?.("data-print-work-mode", html ? String(state?.activeWork || "biblia").toLowerCase() : "biblia");
sheetEl.setAttribute?.("data-show-bible-anchor", state?.showBibleAnchorPrint ? "true" : "false");
let bannerEl =
typeof targetDoc?.getElementById === "function"
? targetDoc.getElementById("printActiveWorkBanner")
: null;
if (!html) {
if (bannerEl) bannerEl.hidden = true;
return null;
}
if (!bannerEl && typeof targetDoc?.createElement === "function" && typeof sheetEl.insertBefore === "function") {
bannerEl = targetDoc.createElement("aside");
bannerEl.id = "printActiveWorkBanner";
bannerEl.className = "work-context-drawer-banner";
sheetEl.insertBefore(bannerEl, sheetEl.firstChild || null);
}
if (bannerEl) {
bannerEl.hidden = false;
bannerEl.setAttribute?.("data-active-work", String(state?.activeWork || "biblia"));
const innerMatch = html.match(/^<aside[^>]*>([\s\S]*)<\/aside>$/i);
bannerEl.innerHTML = innerMatch ? innerMatch[1] : html;
}
return bannerEl;
}

export function renderFieldRefugeAndChecklistHtml(profilesArtifact = null, uiLocale = "es", { surfacePlane = "editorial" } = {}) {
const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
const isStudio = surfacePlane === "technical";
const fieldPdfs = profilesArtifact?.field_pdfs || {};
const refugePath = String(fieldPdfs?.refugio_4_hojas?.path || "obras/biblia/campo/refugio_4_hojas.pdf");
const refugeKb = Math.max(1, Math.round((Number(fieldPdfs?.refugio_4_hojas?.bytes) || 54304) / 1024));
const checkPath = String(fieldPdfs?.checklist_80_bloques?.path || "obras/biblia/campo/checklist_80_bloques.pdf");
const checkKb = Math.max(1, Math.round((Number(fieldPdfs?.checklist_80_bloques?.bytes) || 12312) / 1024));
const defaultAnchors = [
"Hoja 1: Creación, Caída y Promesa (Génesis 1–3 · Salmo 23 · Isaías 53)",
"Hoja 2: Las 12 Dichas de Jesús y el Sermón del Monte (Mateo 5–7 · Lucas 15)",
"Hoja 3: Cruz, Resurrección y Nueva Creación (Juan 1, 3, 19–20 · Romanos 8)",
"Hoja 4: La Mesa, Consuelo e Iglesia en Casa (Salmo 91 · 1 Corintios 13 · Apocalipsis 21–22)",
];
const anchors =
Array.isArray(profilesArtifact?.pocket_refuge_4_sheets_spec?.anchors) &&
profilesArtifact.pocket_refuge_4_sheets_spec.anchors.length > 0
? profilesArtifact.pocket_refuge_4_sheets_spec.anchors
: defaultAnchors;
const anchorItemsHtml = anchors.map((a) => `<li>${escapeHtml(a)}</li>`).join("");

return (
`<details id="fieldRefugeChecklistDetails" class="r9-stratum-accordion ek-mt-sm" data-field-pdfs="true">` +
`<summary class="ek-title-sm">${svgIcon("offline", { size: 14 })} ${isEn ? "4-Sheet Pocket Refuge & 80-Booklet Checklist" : "Refugio de Bolsillo (4 hojas) y Lista de 80 Cuadernillos"}</summary>` +
`<section id="printFieldPdfsCard" class="ek-card ek-stack-sm ek-mt-xs" data-field-pdfs="true">` +
`<div class="ek-row-wrap">` +
`<a id="linkFieldRefuge4SheetsPdf" class="uls-chip ek-btn-link" href="${escapeHtml(refugePath)}" download="refugio_4_hojas.pdf">` +
`${svgIcon("shield", { size: 14 })} ${isEn ? `4-Sheet Pocket Refuge (${refugeKb} KB PDF)` : `Refugio de Bolsillo 4 Hojas (${refugeKb} KB PDF)`}</a>` +
`<a id="linkFieldChecklist80Pdf" class="uls-chip ek-btn-link" href="${escapeHtml(checkPath)}" download="checklist_80_bloques.pdf">` +
`${svgIcon("check", { size: 14 })} ${isEn ? `80-Booklet Checklist (${checkKb} KB PDF)` : `Lista de 80 Cuadernillos (${checkKb} KB PDF)`}</a>` +
`</div>` +
`<ul class="ek-list-compact ek-mt-xs">${anchorItemsHtml}</ul>` +
`</section></details>`
);
}

export function renderDuplexAssistantCardHtml({
  slug = "02_2col_pastoral",
  duplex = true,
  foliation = {},
  flipEdgeInfo = {},
  budgetSummary = "",
  multiSigHtml = "",
  macroTandas16Html = "",
  isEn = false,
} = {}) {
  const duplexHeader = isEn
    ? `Duplex Assistant (${duplex ? `2-sided · ${flipEdgeInfo.labelEn || "short edge"}` : "1-sided"}) · ${escapeHtml(foliation.summary || "")}`
    : `Asistente Dúplex (${duplex ? `2 caras · ${flipEdgeInfo.labelEs || "borde corto"}` : "1 cara"}) · ${escapeHtml(foliation.summary || "")}`;
  const duplexBody = `${escapeHtml(flipEdgeInfo.step2Text || "")} · ${escapeHtml(budgetSummary || "")}.`;
  const physicalGuideHtml = renderPhysicalPrintGuideHtml(
    foliation?.paper || "a4",
    isEn ? "en" : "es",
  );
  const techDetailsTitle = isEn
    ? "Technical booklet & imposition details"
    : "Detalles técnicos de pliegos e imposición";
  const macroDetailsSummary = isEn
    ? "Booklet volumes & 80 parts"
    : "Tomos por volumen y 80 cuadernillos";
  const prepressLabel = isEn ? "Folding geometry & booklet imposition" : "Geometría de doblado e imposición";
  return `<div class="mostrador-duplex-assistant" data-edition="${escapeHtml(slug)}" data-foliation-mode="${escapeHtml(foliation.mode || "saddle_stitch")}" data-binding-edge="${escapeHtml(foliation.bindingEdge || "left")}" data-flip-edge="${escapeHtml(flipEdgeInfo.edge || "short")}">${physicalGuideHtml}<details class="ek-disclosure ek-mt-xs"><summary class="ek-title-sm">${escapeHtml(prepressLabel)}</summary><div class="ek-stack-xs ek-mt-xs"><strong class="ek-title-sm">${techDetailsTitle}</strong><strong>${duplexHeader}</strong><p class="duplex-summary-text">${duplexBody}</p><strong class="ek-title-sm">${macroDetailsSummary}</strong>${multiSigHtml}${macroTandas16Html}</div></details></div>`;
}

export function bindPagedMediaPrintButton({
state,
targetDoc,
getEl,
buildCssPagedMediaPrintHtml,
stealthBlkNum,
} = {}) {
const btnPagedMedia = getEl("btnPrintCssPagedMedia", targetDoc);
if (!btnPagedMedia || typeof btnPagedMedia.addEventListener !== "function" || btnPagedMedia._pagedMediaBound) return;
btnPagedMedia._pagedMediaBound = true;
btnPagedMedia.addEventListener("click", () => {
const chapVerses = state.lastNavResult?.chapter?.verses || {};
const entries = Object.keys(chapVerses)
.sort((a, b) => (Number(a) || 0) - (Number(b) || 0))
.map((vNum) => ({ ref: `${state.book || "GEN"} ${state.chapter || 1}:${vNum}`, text: String(chapVerses[vNum] || "") }));
const pagedHtml = buildCssPagedMediaPrintHtml({
lang: state.lang || "es",
book: state.book || "GEN",
chapter: state.chapter || 1,
verse: state.verse || 1,
verses: entries.length > 0 ? entries : null,
columns: state.columns || 2,
fontPt: state.fontSizePt || 9.5,
paper: state.paperFormat || "a4",
duplex: state.duplex !== false,
dir: isRtlLocale(state.lang) ? "rtl" : "ltr",
});
const dlFilename = resolveSafeDownloadFilename(state, { kind: "paged_media", blockNumber: stealthBlkNum });
btnPagedMedia.setAttribute?.("data-paged-media-ready", "true");
btnPagedMedia.setAttribute?.("data-paged-media-filename", dlFilename);
const dataUrl = `data:text/html;charset=utf-8,${encodeURIComponent(pagedHtml)}`;
if (typeof targetDoc?.createElement === "function" && targetDoc?.body?.appendChild) {
try {
const frame = targetDoc.createElement("iframe");
if (frame && frame.style) {
frame.hidden = true;
frame.setAttribute?.("aria-hidden", "true");
frame.style.position = "fixed";
frame.style.width = "0";
frame.style.height = "0";
frame.style.border = "0";
frame.srcdoc = pagedHtml;
targetDoc.body.appendChild(frame);
const triggerIframePrint = () => {
try {
if (typeof frame.contentWindow?.print === "function") {
frame.contentWindow.focus?.();
frame.contentWindow.print();
} else if (typeof globalThis.print === "function") {
globalThis.print();
}
} catch { /* Non-fatal in headless DOM */ }
setTimeout(() => { try { frame.remove?.(); } catch { } }, 1500);
};
frame.addEventListener?.("load", triggerIframePrint, { once: true });
return;
}
} catch { /* Fall back to HTML download below */ }
}
if (typeof targetDoc?.createElement === "function") {
try {
const a = targetDoc.createElement("a");
if (a) {
a.href = dataUrl;
a.download = dlFilename;
a.click?.();
}
} catch {
// Non-fatal in headless DOM
}
}
});
}

/**
 * Renderiza bajo demanda las 6 láminas tipográficas reales (`web/preview/*.png`),
 * las especificaciones TOML crudas (`print_profiles_14[].raw_preview`) y telemetría de motores Rust (`SLICE-EKO-HIG6-12`).
 */
export function renderCompactPdfPortalsSelectHtml(portalsRawHtml = "", uiLocale = "es", { directSimplex = null } = {}) {
const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
const primaryLinkMatch = String(portalsRawHtml).match(/<a class="btn-modal-action" href="([^"]+)">([^<]+)<\/a>/);
if (!primaryLinkMatch) return String(portalsRawHtml || "");
const opts = Array.from(String(portalsRawHtml).matchAll(/href="(pdf\/([^"]+)\/index\.html)"[^>]*>([^<]+)<\/a>/g))
.slice(1)
.map((m) => `<option value="${m[1]}">${m[2]} · PDF</option>`).join("");
const simplexBtnHtml = directSimplex?.release_url
  ? `<a class="btn-modal-action" href="${escapeHtml(directSimplex.release_url)}" target="_blank" rel="noopener">${svgIcon("download", { size: 14 })} ${isEn ? "Direct 1-sided Printable PDF" : "PDF listo para imprimir (1 cara)"}</a>`
  : "";
const archiveBtnHtml = directSimplex?.archive_url
  ? `<a class="uls-chip ek-btn-link" href="${escapeHtml(directSimplex.archive_url)}" target="_blank" rel="noopener">Archive.org</a>`
  : "";
const regionalZipBtnHtml = directSimplex?.regionalZipUrl
  ? `<a class="uls-chip ek-btn-link" href="${escapeHtml(directSimplex.regionalZipUrl)}" target="_blank" rel="noopener">${isEn ? "Regional ZIP mirror" : "ZIP regional"}</a>`
  : "";
return `<div class="ek-subcard ek-row-wrap"><strong class="ek-title-sm">${isEn ? `Direct PDFs & ${SEED_PACKS_FALLBACK_COUNT}-Language Library` : `PDFs Directos y Biblioteca (${SEED_PACKS_FALLBACK_COUNT} idiomas)`}</strong><a class="btn-modal-secondary" href="${primaryLinkMatch[1]}">${primaryLinkMatch[2]}</a>${simplexBtnHtml}${archiveBtnHtml}${regionalZipBtnHtml}` +
`<a class="uls-chip ek-btn-link" href="pdf/">${svgIcon("book", { size: 14 })} ${isEn ? `All ${SEED_PACKS_FALLBACK_COUNT} languages` : `Ver ${SEED_PACKS_FALLBACK_COUNT} idiomas`}</a>` +
`<a id="linkOpenTypoInDatos" class="uls-chip ek-btn-link" href="datos/#tipografia">${svgIcon("palette", { size: 14 })} ${isEn ? "Typography lab in Open Data →" : "Laboratorio tipográfico en Datos →"}</a>` +
`<select id="printPdfPortalSelect" class="ek-select-compact" aria-label="${isEn ? "Open PDF portal in another language" : "Abrir portada PDF en otro idioma"}"><option value="">${isEn ? "Switch quick portal…" : "Cambiar portada rápida…"}</option>${opts}</select></div>`;
}

export function renderEditorialPreviewsAndEngineTelemetryHtml({
uiLocale = "es",
} = {}) {
const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
// web/preview/ was purged in favor of zero-legacy WASM/PDF portals (SLICE-EKO-B08): link to live portals instead of 404 images.
return (
`<section class="ek-card-muted ek-mt-xs" data-preview-plates="0">` +
`<a class="uls-chip ek-btn-link" href="pdf/">${svgIcon("book", { size: 14 })} ${isEn ? "Open verified PDF editions" : "Abrir ediciones PDF verificadas"}</a>` +
`</section>`
);
}

// --- [print_guide_and_progress.js] ---
// ============================================================================
// web/mostrador/print_guide_and_progress.js — Extracción LCOM4 desde drawer_print.js (`D5-R13`, `D6-R13`, `D7-R13`).
// Progreso numérico determinista por libro (`k/66`), cancelación segura, atajos de etapa natural y guía física cotidiana.
// ============================================================================

function escHtml(raw) {
  return String(raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function normUsfmBook(rawBook) {
  const u = String(rawBook || "").trim().toUpperCase();
  return ({ EZE: "EZK", JOE: "JOL", NAH: "NAM", PHI: "PHP", SOL: "SNG" })[u] || u;
}

/**
 * Renderiza progreso determinista libro a libro (`k/total`), estimado en MB y botón Cancelar (`D5-R13`).
 */
export function renderTandaProgressCardHtml({
  active = false,
  completedBooks = 0,
  totalBooks = 66,
  currentBookCode = "GEN",
  editionLabel = "",
  estimatedMb = 0,
  cancellable = true,
  cancelled = false,
  uiLocale = "es",
} = {}) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const total = Math.max(1, Number(totalBooks) || 1);
  const done = Math.max(0, Math.min(total, Number(completedBooks) || 0));
  const cleanBook = normUsfmBook(currentBookCode || "GEN");
  const mbText = Number(estimatedMb) > 0 ? ` · ~${Number(estimatedMb).toFixed(1)} MB` : "";
  const edText = editionLabel ? ` · ${escHtml(editionLabel)}` : "";
  const statusText = cancelled
    ? (isEn ? "PDF generation cancelled cleanly." : "Generación de PDF cancelada sin residuos.")
    : active
      ? (isEn
        ? `Building PDF: Book ${done}/${total} (${cleanBook})${mbText}${edText}`
        : `Armando PDF: Libro ${done}/${total} (${cleanBook})${mbText}${edText}`)
      : (isEn
        ? `Ready: ${done}/${total} books compiled${mbText}`
        : `Listo: ${done}/${total} libros compilados${mbText}`);
  const cancelBtn = cancellable && active && !cancelled
    ? `<button type="button" id="btnCancelTandaPdfJob" class="uls-chip print-cancel-btn" data-action="cancel-tanda-job">${isEn ? "Cancel" : "Cancelar"}</button>`
    : "";
  return `<div class="tanda-progress-card" data-progress-active="${active ? "true" : "false"}" data-progress-cancelled="${cancelled ? "true" : "false"}"><div class="tanda-progress-head"><span id="tandaWorkerProgressLabel">${statusText}</span>${cancelBtn}</div><progress id="tandaWorkerProgressBar" value="${done}" max="${total}"></progress></div>`;
}

/**
 * Atajos de etapas naturales (`4 Evangelios`, `NT 27`, `Salmos + Proverbios`, `Biblia Completa 66`).
 */
export function renderNaturalStagePresetsHtml({
  activePresetId = "",
  tier = 1,
  uiLocale = "es",
} = {}) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const allowed = Number(tier) <= 1
    ? NATURAL_PRINT_STAGE_PRESETS
    : Number(tier) === 2
      ? NATURAL_PRINT_STAGE_PRESETS.filter((p) => p.id === "nt27")
      : [];
  if (allowed.length === 0) return "";
  const chips = allowed
    .map((p) => {
      const label = isEn ? p.labelEn : p.labelEs;
      const pressed = activePresetId === p.id ? "true" : "false";
      return `<button type="button" class="uls-chip" data-natural-stage-preset="${escHtml(p.id)}" aria-pressed="${pressed}">${escHtml(label)} · ${escHtml(p.pagesHint)}</button>`;
    })
    .join("");
  const heading = isEn ? "Quick print bundles" : "Etapas listas para imprimir";
  return `<div class="natural-stage-presets" role="group" aria-label="${heading}"><span class="natural-stage-title">${heading}</span><div class="chip-wrap-row">${chips}</div></div>`;
}

/**
 * Guía física cotidiana "De PDF a Papel" en 3 pasos simples sin jerga técnica (`D6-R13`).
 */
export function renderPhysicalPrintGuideHtml(paperFormat = "a4", uiLocale = "es") {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const cleanPaper = String(paperFormat || "a4").trim().toLowerCase() === "letter"
    ? (isEn ? "US Letter" : "Carta (México / EE. UU.)")
    : "A4";
  const steps = isEn
    ? [
      `1. Pick paper: ${cleanPaper} (no scaling).`,
      "2. Print-shop fast mode: print 1-sided as-is (no printer setup).",
      '3. Optional folded booklet: double-sided "Flip on short edge" + staple fold.',
    ]
    : [
      `1. Elige papel: ${cleanPaper} (sin ajustar escala).`,
      "2. Modo papelería directo: imprime a 1 cara tal cual (sin mover ajustes).",
      "3. Cuadernillo opcional: doble cara «voltear por borde corto» y engrapa al centro.",
    ];
  const title = isEn ? "Print-Shop & Home Guide (3 steps)" : "Guía para Papelería o Casa (3 pasos)";
  return `<div id="physicalPrintGuideCard" class="print-guide-card" data-print-guide-mode="simplex-first" data-sequential-steps="3"><strong>${title}</strong><ol class="print-guide-steps">${steps.map((s) => `<li>${escHtml(s)}</li>`).join("")}</ol></div>`;
}

/**
 * Recopila los versículos de Dosis 2 (bloque canónico) y Tanda/Dosis 3 (tanda o 66 libros) desde `fetchBookEntries`.
 */
export async function collectBlockAndTandaVerses({
  activeBook = "GEN",
  activeBlockSpec = null,
  activeBlockNumber = 1,
  targetMacroPlans = [],
  presetBooks = null,
  fullBookVerses = [],
  fetchBookEntries,
  filterBookEntriesRange,
  resolveMacroTandaForBlock,
} = {}) {
  const blockVerses = [];
  if (activeBlockSpec) {
    const startB = normUsfmBook(activeBlockSpec.startBook);
    const endB = normUsfmBook(activeBlockSpec.endBook);
    const mtForBlock = resolveMacroTandaForBlock(activeBlockNumber);
    const candidateBooks = Array.isArray(mtForBlock?.booksIncluded)
      ? mtForBlock.booksIncluded.map(normUsfmBook)
      : [normUsfmBook(activeBook)];
    const sIdx = candidateBooks.indexOf(startB);
    const eIdx = candidateBooks.indexOf(endB);
    const blockBooks = sIdx >= 0 && eIdx >= sIdx ? candidateBooks.slice(sIdx, eIdx + 1) : [startB, endB].filter(Boolean);
    for (const bCode of [...new Set(blockBooks)]) {
      const entries = await fetchBookEntries(bCode);
      const minCh = bCode === startB ? activeBlockSpec.startChapter : 1;
      const maxCh = bCode === endB ? activeBlockSpec.endChapter : 999;
      for (const item of filterBookEntriesRange(entries, bCode, minCh, maxCh, 1, 999)) blockVerses.push(item);
    }
  }
  const tandaVerses = [];
  const seenBooks = new Set();
  if (Array.isArray(presetBooks) && presetBooks.length > 0) {
    for (const rawBook of presetBooks) {
      const targetBook = normUsfmBook(rawBook);
      if (!targetBook || seenBooks.has(targetBook)) continue;
      seenBooks.add(targetBook);
      for (const item of await fetchBookEntries(targetBook)) tandaVerses.push(item);
    }
  } else {
    for (const mtStep of targetMacroPlans) {
      const macroBooks = Array.isArray(mtStep?.booksIncluded) && mtStep.booksIncluded.length > 0 ? mtStep.booksIncluded : [activeBook];
      for (const rawBook of macroBooks) {
        const targetBook = normUsfmBook(rawBook);
        if (!targetBook || seenBooks.has(targetBook)) continue;
        seenBooks.add(targetBook);
        for (const item of await fetchBookEntries(targetBook)) tandaVerses.push(item);
      }
    }
  }
  if (tandaVerses.length === 0) {
    for (const item of fullBookVerses) tandaVerses.push(item);
  }
  return {
    dose2Payload: blockVerses.length > 0 ? blockVerses : (fullBookVerses.length > 0 ? fullBookVerses : tandaVerses),
    tandaVerses,
  };
}

/**
 * Ejecuta en paralelo controlado (o secuencial Full-66) el envío al worker para Dosis 2 y Dosis 3 (`D5-R13`).
 */
export async function executeDose2And3WorkerDispatch({
  state,
  effectiveLang,
  script = "",
  activeBook,
  activeBlockSpec,
  activeMacroTanda,
  targetMacroPlans,
  dose2Payload,
  tandaVerses,
  bridgeVerses = null,
  bridgeFontFile = "",
  tertiaryFontFile = "",
  activeEditionId,
  activeRenderSpec,
  activeCols,
  activeFontPt,
  dir,
  skipDose2Redundant,
  encodePaperFormatCode,
  dispatchTandaWorkerJob,
  workerWrap,
  workerBar,
  workerLabel,
  explicitWorkerReq,
  activePrintSubtab,
  mountOfflineFontNoticeWithLocalImporter,
  storeWorkerTandaPdfResult,
  syncDose2AndDose3LinksForActiveLang,
  renderPrintDrawerPanelsSyncInDrawer,
  hydratePrintDrawerPanels,
  ctx,
  targetDoc,
  getEl,
} = {}) {
  const isEn = !String(state.uiLocale || "es").trim().toLowerCase().startsWith("es");
  const prevAbort = state._activeTandaAbortController;
  if (prevAbort && typeof prevAbort.abort === "function") {
    try { prevAbort.abort(); } catch { /* non-fatal */ }
  }
  const abortController = typeof AbortController === "function" ? new AbortController() : null;
  state._activeTandaAbortController = abortController;
  const cancelBtn = typeof getEl === "function" ? getEl("btnCancelTandaPdfJob", targetDoc) : null;
  if (cancelBtn) {
    cancelBtn.hidden = !explicitWorkerReq;
    if (typeof cancelBtn.addEventListener === "function" && !cancelBtn._cancelBound) {
      cancelBtn._cancelBound = true;
      cancelBtn.addEventListener("click", () => {
        state._activeTandaAbortController?.abort?.();
        workerWrap?.setAttribute?.("data-progress-cancelled", "true");
        workerWrap?.setAttribute?.("data-worker-active", "false");
        const cancelledCard = renderTandaProgressCardHtml({ active: false, cancelled: true, uiLocale: state.uiLocale || "es" });
        const cardHost = typeof getEl === "function" ? getEl("tandaWorkerProgressCardHost", targetDoc) : null;
        if (cardHost) cardHost.innerHTML = cancelledCard;
        if (workerLabel) {
          workerLabel.textContent = isEn ? "PDF generation cancelled cleanly." : "Generación de PDF cancelada sin residuos.";
        }
        cancelBtn.hidden = true;
      });
    }
  }
  if ((state.activeSubtabBySheet?.print || activePrintSubtab) === "doses" && explicitWorkerReq) {
    workerWrap?.setAttribute?.("data-worker-active", "true");
    workerWrap?.removeAttribute?.("hidden");
    if (workerWrap) workerWrap.hidden = false;
    workerBar?.setAttribute?.("data-ergos-active-job", "true");
    if (workerBar) workerBar.value = 15;
    if (workerLabel) workerLabel.textContent = isEn ? "Preparing PDF sheets in background…" : "Preparando pliegos PDF sin bloqueo…";
    const cardHost = typeof getEl === "function" ? getEl("tandaWorkerProgressCardHost", targetDoc) : null;
    if (cardHost) {
      cardHost.innerHTML = renderTandaProgressCardHtml({
        active: true,
        completedBooks: 0,
        totalBooks: Math.max(1, targetMacroPlans?.length === 16 ? 66 : 1),
        currentBookCode: activeBook || "GEN",
        editionLabel: state.activePrintProfileId || "",
        estimatedMb: 0,
        cancellable: true,
        cancelled: false,
        uiLocale: state.uiLocale || "es",
      });
    }
  }
  const baseJob = {
    lang: effectiveLang,
    ...(script ? { script } : {}),
    editionId: activeEditionId,
    editionRenderSpec: activeRenderSpec,
    columns: activeCols,
    fontPt: activeFontPt,
    paper: state.paperFormat || "a4",
    orientation: state.orientation || "portrait",
    includeBoldFont: true,
    dir,
    stealthMode: Boolean(state.stealthMode),
    blockNumber: state.activeBlockNumber || 1,
    furigana: state.printFurigana !== false,
    kinsoku: state.printKinsoku !== false,
    zwsp: state.printZwsp !== false,
    uiLocale: state.uiLocale || "es",
    maxPagesPerTanda: 0,
    ...(state.activePrintTtfBytes instanceof Uint8Array ? { fontBytes: state.activePrintTtfBytes } : {}),
    ...(state.typesetWorkerWasmBytes instanceof Uint8Array ? { wasmBytes: state.typesetWorkerWasmBytes } : {}),
    ...(bridgeVerses ? { bridgeVerses } : {}),
    ...(bridgeFontFile ? { bridgeFontFile } : {}),
    ...(tertiaryFontFile ? { tertiaryFontFile } : {}),
  };
  const onProgress = (prog = {}) => {
    const done = Number(prog.progressBookIndex || prog.tandaIndex || 0);
    const total = Math.max(1, Number(prog.progressTotalBooks || prog.totalTandas || 1));
    const code = prog.currentBookCode || activeBook || "GEN";
    const pct = Math.max(5, Math.min(99, Math.round((done / total) * 100)));
    const progressCardHtml = renderTandaProgressCardHtml({
      active: true,
      completedBooks: done,
      totalBooks: total,
      currentBookCode: code,
      editionLabel: state.activePrintProfileId || "",
      estimatedMb: Number(prog.estimatedMb || 0),
      cancellable: true,
      cancelled: false,
      uiLocale: state.uiLocale || "es",
    });
    const cardHost = typeof getEl === "function" ? getEl("tandaWorkerProgressCardHost", targetDoc) : null;
    if (cardHost) cardHost.innerHTML = progressCardHtml;
    if (workerBar) workerBar.value = pct;
    if (workerLabel) {
      workerLabel.textContent = isEn
        ? `Building PDF: Book ${done}/${total} (${code})`
        : `Armando PDF: Libro ${done}/${total} (${code})`;
    }
  };
  const jobOpts = abortController ? { onProgress, signal: abortController.signal } : { onProgress };
  const [dose2Res, dose3Res] = await Promise.all([
    skipDose2Redundant
      ? Promise.resolve(null)
      : dispatchTandaWorkerJob({
        ...baseJob,
        book: activeBlockSpec?.startBook || activeBook,
        chapter: activeBlockSpec?.startChapter || 1,
        verses: dose2Payload,
        booklet4n: state.foliationMode === "saddle_stitch",
      }, jobOpts),
    dispatchTandaWorkerJob({
      ...baseJob,
      book: state.generateFull66BookBible ? "GEN" : activeMacroTanda.startBook || activeBook,
      chapter: state.generateFull66BookBible ? 1 : activeMacroTanda.startChapter || 1,
      verses: tandaVerses,
      booklet4n: true,
    }, jobOpts),
  ]);
  if (state._activeTandaAbortController === abortController) {
    state._activeTandaAbortController = null;
  }
  if (cancelBtn) cancelBtn.hidden = true;
  if (workerBar) workerBar.value = 100;
  if (dose2Res?.type === "tanda-offline-font-notice" || dose3Res?.type === "tanda-offline-font-notice") {
    const noticeEl = getEl("tanda-offline-font-notice", targetDoc);
    const activeNotice = dose2Res?.type === "tanda-offline-font-notice" ? dose2Res : dose3Res;
    mountOfflineFontNoticeWithLocalImporter(noticeEl, activeNotice, {
      targetDoc,
      onImported: () => hydratePrintDrawerPanels?.(targetDoc),
    });
  }
  storeWorkerTandaPdfResult(state, "dose2", dose2Res, 1);
  storeWorkerTandaPdfResult(state, "dose3", dose3Res, targetMacroPlans.length);
  syncDose2AndDose3LinksForActiveLang({ state, targetDoc, getEl });
  renderPrintDrawerPanelsSyncInDrawer(ctx);
}

/**
 * Renderiza y conecta los atajos de etapas naturales (`evangelios4`, `nt27`, `salmosProverbios`, `biblia66`).
 */
export function bindNaturalStagePresetsInDrawer({ state, targetDoc, getEl, hydratePrintDrawerPanels } = {}) {
  const host = typeof getEl === "function" ? getEl("printNaturalStagesHost", targetDoc) : null;
  if (!host) return false;
  host.setAttribute?.("data-unified-into", "doseScopeSelect");
  const isTechnicalPlane = state?.surfacePlane === "technical" || state?.workspaceMode === "studio";
  if (!isTechnicalPlane) {
    host.innerHTML = "";
    host.hidden = true;
    return true;
  }
  const desc = resolvePrintStageDescriptorsForTier({
    lang: state?.effectiveCorpusLang || state?.lang || "es",
    book: state?.book || "GEN",
    chapter: state?.chapter || 1,
    uiLocale: state?.uiLocale || "es",
  });
  const stageRibbon = renderPrintStageRibbonHtml(desc, state?.uiLocale || "es");
  const natPresets = renderNaturalStagePresetsHtml({
    activePresetId: state?.selectedNaturalStagePreset || "",
    tier: desc?.tier ?? 3,
    uiLocale: state?.uiLocale || "es",
  });
  host.hidden = false;
  host.innerHTML = `${stageRibbon}${natPresets}`;
  const rowEl = host.querySelector?.(".print-stage-ribbon-row");
  if (rowEl) {
    attachRovingTabindex(rowEl, '[role="tab"]', { activateOnArrow: true });
    if (typeof rowEl.addEventListener === "function" && !rowEl._stageRibbonBound) {
      rowEl._stageRibbonBound = true;
      rowEl.addEventListener("click", (ev) => {
        const pill = ev?.target?.closest?.("[data-stage-action]");
        const action = pill?.getAttribute?.("data-stage-action");
        if (!action) return;
        for (const t of Array.from(rowEl.querySelectorAll?.("[data-stage-action]") || [])) {
          const isSel = t === pill;
          t.classList?.toggle?.("is-active", isSel);
          t.setAttribute?.("aria-selected", isSel ? "true" : "false");
        }
        const scopeSel = typeof getEl === "function" ? getEl("doseScopeSelect", targetDoc) : null;
        if (scopeSel) {
          scopeSel.value = action === "dose1" ? "1" : action === "dose2" || action === "stage-nt" ? "2" : "3";
          scopeSel.dispatchEvent?.({ type: "change" });
        }
      });
    }
  }
  return true;
}

/**
 * Unifica `#doseScopeSelect` (Dosis 1/2/3 + Etapas) y garantiza 1 único CTA primario negro en `2. Imprimir`.
 */
export function bindUnifiedDoseScopeSelector({ state, targetDoc, getEl, hydratePrintDrawerPanels } = {}) {
  const scopeSel = getEl("doseScopeSelect", targetDoc);
  const doseCardsHost = getEl("mostradorDoseCards", targetDoc);
  if (scopeSel && state.selectedNaturalStagePreset && !scopeSel.value?.startsWith?.("preset:")) {
    scopeSel.value = `preset:${state.selectedNaturalStagePreset}`;
  }
  const syncDoseScope = ({ isUserChange = false } = {}) => {
    const fallbackScope = state.selectedNaturalStagePreset ? `preset:${state.selectedNaturalStagePreset}` : (state.activeDoseScope || "1");
    const rawScope = String(scopeSel?.value || fallbackScope);
    if (rawScope.startsWith("preset:")) {
      const nextPreset = rawScope.slice(7);
      const changed = state.selectedNaturalStagePreset !== nextPreset;
      state.selectedNaturalStagePreset = nextPreset;
      state.activeDoseScope = "3";
      state.activeDose = 3;
      state.generateFull66BookBible = nextPreset === "biblia66";
      if (isUserChange || changed) {
        state.lastHydratedWorkerTandaKey = "";
        state.dose3ObjectUrl = "";
        state._dose3Streamed16Of16 = false;
        state._dose3CompiledScope = "";
        state._dose3CompiledBooksCount = 0;
      }
    } else {
      state.activeDoseScope = rawScope;
      state.activeDose = Number(rawScope) || state.activeDose || 1;
      state.selectedNaturalStagePreset = "";
      if (isUserChange && rawScope === "3") {
        state.generateFull66BookBible = false;
        state.lastHydratedWorkerTandaKey = "";
      }
    }
    const active = String(state.activeDoseScope || "1");
    doseCardsHost?.querySelectorAll?.("[data-dose]")?.forEach?.((c) => {
      const m = String(c.getAttribute("data-dose")) === active;
      c.hidden = !m;
      const cta = c.querySelector?.(".dose-card-cta, a[id^='linkDose']");
      cta?.classList?.toggle?.("btn-modal-action", m);
      cta?.classList?.toggle?.("btn-modal-secondary", !m);
    });
  };
  if (scopeSel && typeof scopeSel.addEventListener === "function" && !scopeSel._scopeBound) {
    scopeSel._scopeBound = true;
    scopeSel.addEventListener("change", () => {
      syncDoseScope({ isUserChange: true });
      syncDose2AndDose3LinksForActiveLang({ state, targetDoc, getEl });
    });
  }
  syncDoseScope();
}

/**
 * Conecta clics bajo demanda de `#linkDose2BlockPdf` y `#linkDose3FullBiblePdf` para síntesis JIT (`< 950 LOC`).
 */
export function bindDose2And3LazySynthLinks({
  state,
  targetDoc,
  getEl,
  planSequential16MacroTandasGeneration,
  isRtlLocale,
  hydratePrintDrawerPanels,
} = {}) {
  for (const [linkId, flag] of [["linkDose2BlockPdf", "_dose2Bound"], ["linkDose3FullBiblePdf", "_dose3Bound"]]) {
    const linkEl = getEl(linkId, targetDoc);
    if (!linkEl || typeof linkEl.addEventListener !== "function" || linkEl[flag]) continue;
    linkEl[flag] = true;
    linkEl.addEventListener("click", async (ev) => {
      if (linkEl._directSynthesizedClick) return;
      const curHref = String(linkEl.getAttribute?.("href") || linkEl.href || "");
      const activePreset = String(state.selectedNaturalStagePreset || "").trim();
      const expectedScope = activePreset && activePreset !== "biblia66" ? `preset:${activePreset}` : "full66";
      const needsSynth = !curHref || curHref.startsWith("#") || curHref.startsWith("data:") ||
        (linkId === "linkDose2BlockPdf"
          ? !state.dose2ObjectUrl
          : !state.dose3ObjectUrl || state._dose3CompiledScope !== expectedScope || (expectedScope === "full66" && !state._dose3Streamed16Of16));
      if (!needsSynth) return;
      ev?.preventDefault?.();
      if (linkId === "linkDose3FullBiblePdf") {
        if (activePreset && activePreset !== "biblia66") {
          state.userRequestedPdfBuild = true;
          state.generateFull66BookBible = false;
        } else {
          state.fullBible16MacroTandasPlan = planSequential16MacroTandasGeneration({
            lang: state.effectiveCorpusLang || state.lang || "es",
            columns: state.columns || 2,
            fontPt: state.fontSizePt || 9.5,
            paper: state.paperFormat || "a4",
            dir: isRtlLocale(state.lang) ? "rtl" : "ltr",
          });
          state.userRequestedPdfBuild = true;
          state.generateFull66BookBible = true;
        }
      } else {
        state.userRequestedPdfBuild = true;
      }
      state.lastHydratedWorkerTandaKey = "";
      try {
        await hydratePrintDrawerPanels?.(targetDoc);
      } finally {
        if (linkId === "linkDose3FullBiblePdf") state.generateFull66BookBible = false;
        state.userRequestedPdfBuild = false;
      }
      const readyHref = linkId === "linkDose2BlockPdf"
        ? (state.dose2ObjectUrl || String(linkEl.getAttribute?.("href") || linkEl.href || ""))
        : (state.dose3ObjectUrl || String(linkEl.getAttribute?.("href") || linkEl.href || ""));
      if (readyHref && !readyHref.startsWith("#") && typeof linkEl.click === "function") {
        linkEl._directSynthesizedClick = true;
        try { linkEl.click(); } finally { linkEl._directSynthesizedClick = false; }
      }
    });
  }
}

// --- [print_imposition_and_duplex_svg.js] ---
// Ekovoz Mostrador — Pure Imposition, Duplex Flip & Folded Page-Order SVG Renderer (SLICE-EKO-HIG10-05)

export function resolveDuplexFlipEdge(
  orientation = "portrait",
  foliationMode = "saddle_stitch",
  uiLocale = "es",
) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const isLandscape = String(orientation || "portrait").trim().toLowerCase() === "landscape";
  const isSaddle = String(foliationMode || "saddle_stitch").trim().toLowerCase() === "saddle_stitch";
  const isShortEdge = isLandscape || isSaddle;
  const edge = isShortEdge ? "short" : "long";
  const labelEs = isShortEdge ? "borde corto" : "borde largo";
  const labelEn = isShortEdge ? "short edge" : "long edge";
  const toggleLabelEs = `Impresión a doble cara (voltear por el ${labelEs})`;
  const toggleLabelEn = `Double-sided printing (flip on ${labelEn})`;
  const step2Es = `Paso 1: Imprime caras impares (anverso). Paso 2: Voltea el pliego por el ${labelEs} e imprime caras pares (reverso)`;
  const step2En = `Step 1: Print odd pages (front). Step 2: Flip sheet along the ${labelEn} and print even pages (back)`;
  return {
    edge,
    flipEdge: edge,
    isShortEdge,
    flipAxis: isShortEdge ? "horizontal" : "vertical",
    cssClass: isShortEdge ? "duplex-short-edge" : "duplex-long-edge",
    labelEs,
    labelEn,
    toggleLabel: isEn ? toggleLabelEn : toggleLabelEs,
    step2Text: isEn ? step2En : step2Es,
  };
}

export function auditFoldedPageOrder({
  totalPages = 4,
  impositionMode = "booklet_4n",
  dir = "ltr",
  creepMm = 0.35,
  inglisMarginMm = 4,
} = {}) {
  const safeDir = String(dir || "ltr").trim().toLowerCase() === "rtl" ? "rtl" : "ltr";
  const count = Math.max(1, Number.isFinite(Number(totalPages)) ? Math.floor(Number(totalPages)) : 4);
  const paddedPages = Math.max(4, Math.ceil(count / 4) * 4);
  const sheetsCount = paddedPages / 4;
  const isSinglePage = impositionMode === "linear" || impositionMode === "single" || impositionMode === "single_sheet_20mm";

  const sheets = [];
  if (isSinglePage) {
    for (let p = 1; p <= count; p += 2) {
      const next = p + 1 <= count ? p + 1 : null;
      sheets.push({
        sheetIndex: Math.floor((p - 1) / 2) + 1,
        sideA: [p, null],
        sideB: [next, null],
        creepShiftMm: 0,
      });
    }
  } else {
    for (let s = 0; s < sheetsCount; s += 1) {
      const frontRight = s * 2 + 1;
      const frontLeft = paddedPages - s * 2;
      const backLeft = frontRight + 1;
      const backRight = frontLeft - 1;
      const normalizeSlot = (p) => (p <= count ? p : null);
      const rawSideA = [normalizeSlot(frontLeft), normalizeSlot(frontRight)];
      const rawSideB = [normalizeSlot(backLeft), normalizeSlot(backRight)];
      sheets.push({
        sheetIndex: s + 1,
        sideA: safeDir === "rtl" ? [rawSideA[1], rawSideA[0]] : rawSideA,
        sideB: safeDir === "rtl" ? [rawSideB[1], rawSideB[0]] : rawSideB,
        creepShiftMm: Number((s * creepMm).toFixed(2)),
      });
    }
  }

  return {
    dir: safeDir,
    impositionMode,
    totalPages: count,
    paddedPages,
    sheetsCount: sheets.length,
    creepMm,
    inglisMarginMm,
    sheets,
  };
}

function formatSlotLabel(pageNumber, blankLabel = "[en blanco]", nf = String) {
  if (pageNumber == null) {
    return blankLabel;
  }
  return `p. ${nf(pageNumber)}`;
}

export function renderImpositionDuplexSvgDiagram({
  uiLocale = "es",
  dir = "ltr",
  impositionMode = "booklet_4n",
  foliationMode = "saddle_stitch",
  orientation = "landscape",
  paperFormat = "a4",
  duplex = true,
  totalPages = 4,
  simpleCaption = false,
  labels = null,
  nf = String,
} = {}) {
  const lowLoc = String(uiLocale || "es").trim().toLowerCase(), isEn = lowLoc.startsWith("en"), isEs = lowLoc.startsWith("es");
  const lb = labels && typeof labels === "object" ? labels : {};
  const trLb = (k, enText, esText) => (typeof lb[k] === "string" && lb[k].trim() ? lb[k] : (isEn ? enText : esText));
  const safeDir = String(dir || "ltr").trim().toLowerCase() === "rtl" ? "rtl" : "ltr";
  const flipInfo = resolveDuplexFlipEdge(orientation, foliationMode, uiLocale);
  const audit = auditFoldedPageOrder({
    totalPages,
    impositionMode: foliationMode === "single_sheet_20mm" ? "single_sheet_20mm" : impositionMode,
    dir: safeDir,
  });
  const firstSheet = audit.sheets[0] || { sideA: [4, 1], sideB: [2, 3], creepShiftMm: 0 };

  const normPaper = String(paperFormat || "a4").toLowerCase();
  const formatPaper = normPaper.includes("letter")
    ? trLb("paperLetter", "Letter", "Carta")
    : (normPaper.includes("a3") ? "A3" : (normPaper.includes("folio") ? "Folio" : "A4"));
  const orientWord = String(orientation).toLowerCase() === "landscape"
    ? trLb("orientLandscape", "Landscape", "Horizontal")
    : trLb("orientPortrait", "Portrait", "Vertical");
  const duplexWord = duplex
    ? trLb("duplexDouble", "Double-sided", "Doble cara")
    : trLb("duplexSingle", "Single-sided", "Una cara");
  const scaleTag = trLb("scaleActual", "100% actual size", "100% tamaño real");
  const orientationLine = `${scaleTag} · ${orientWord} (${formatPaper}) · ${duplexWord}`;

  const sideALabel = trLb("sideA", "Side A (Front)", "Cara A (Frente)");
  const sideBLabel = trLb("sideB", "Side B (Back)", "Cara B (Reverso)");
  const flipCaption = !duplex
    ? trLb("singleSide", "Single side only", "Solo 1 cara")
    : (flipInfo.isShortEdge
      ? trLb("flipShort", "Flip short edge", "Volteo por borde corto")
      : trLb("flipLong", "Flip long edge", "Volteo por borde largo"));
  const foldCaption = simpleCaption
    ? trLb("foldHalf", "Fold in half", "Doblar por la mitad")
    : (isEn
      ? `Fold center · Inglis ${audit.inglisMarginMm} mm · Creep ${audit.creepMm} mm`
      : `Doblar al centro · Inglis ${audit.inglisMarginMm} mm · Creep ${audit.creepMm} mm`);
  const dirLabel = simpleCaption
    ? (safeDir === "rtl"
      ? trLb("dirRtl", "Right-to-left", "Lectura der. a izq.")
      : trLb("dirLtr", "Left-to-right", "Lectura izq. a der."))
    : (safeDir === "rtl"
      ? trLb("dirRtlBind", "RTL mirror binding", "Lectura RTL (der. a izq.)")
      : trLb("dirLtrBind", "LTR binding", "Lectura LTR (izq. a der.)"));

  const blankLabel = trLb("blank", "[blank]", "[en blanco]");
  const aLeft = formatSlotLabel(firstSheet.sideA[0], blankLabel, nf);
  const aRight = formatSlotLabel(firstSheet.sideA[1], blankLabel, nf);
  const bLeft = formatSlotLabel(firstSheet.sideB[0], blankLabel, nf);
  const bRight = formatSlotLabel(firstSheet.sideB[1], blankLabel, nf);
  const frontWord = trLb("coverFront", "Front", "Portada");
  const backWord = trLb("coverBack", "Back", "Contraportada");
  const insideWord = trLb("inside", "Inside", "Interior");

  const svgAria = lb.svgAria || (isEn
    ? `Two-panel duplex folding diagram: ${sideALabel} [${aLeft}, ${aRight}], ${flipCaption}, ${sideBLabel} [${bLeft}, ${bRight}].`
    : (isEs
      ? `Diagrama visual de doble cara y doblado: ${sideALabel} [${aLeft}, ${aRight}], ${flipCaption}, ${sideBLabel} [${bLeft}, ${bRight}].`
      : `${sideALabel} [${aLeft}, ${aRight}] · ${flipCaption} · ${sideBLabel} [${bLeft}, ${bRight}]`));

  return `
<div class="imposition-svg-wrap" data-dir="${safeDir}" data-flip="${flipInfo.edge}" data-imposition="${impositionMode}">
  <p class="imposition-spec-line"><strong>${orientationLine}</strong></p>
  <svg viewBox="0 0 640 205" width="100%" height="auto" role="img" aria-label="${svgAria.replace(/"/g, "&quot;")}" class="imposition-duplex-svg" color="var(--f,currentColor)">
    <rect x="12" y="24" width="248" height="146" rx="6" fill="var(--s,var(--card-bg))" stroke="currentColor" stroke-width="1.5"/>
    <line x1="136" y1="24" x2="136" y2="170" stroke="currentColor" stroke-opacity="0.55" stroke-width="1.2" stroke-dasharray="4 4"/>
    <path d="M18 36 L18 30 L24 30 M254 36 L254 30 L248 30 M18 158 L18 164 L24 164 M254 158 L254 164 L248 164" fill="none" stroke="var(--a,currentColor)" stroke-width="1.2"/>
    <text x="136" y="16" text-anchor="middle" font-size="11" font-weight="600" fill="currentColor">${sideALabel}</text>
    <text x="74" y="96" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">${aLeft}</text>
    <text x="198" y="96" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">${aRight}</text>
    <text x="74" y="118" text-anchor="middle" font-size="10" fill="var(--m,currentColor)">${safeDir === "rtl" ? frontWord : backWord}</text>
    <text x="198" y="118" text-anchor="middle" font-size="10" fill="var(--m,currentColor)">${safeDir === "rtl" ? backWord : frontWord}</text>

    <path d="M276 92 C298 66, 342 66, 364 92" fill="none" stroke="currentColor" stroke-width="1.8"/>
    <polygon points="366,95 356,92 362,84" fill="currentColor"/>
    <text x="320" y="114" text-anchor="middle" font-size="10.5" font-weight="600" fill="currentColor">${flipCaption}</text>

    <rect x="380" y="24" width="248" height="146" rx="6" fill="var(--s,var(--card-bg))" stroke="currentColor" stroke-width="1.5"/>
    <line x1="504" y1="24" x2="504" y2="170" stroke="currentColor" stroke-opacity="0.55" stroke-width="1.2" stroke-dasharray="4 4"/>
    <rect x="502" y="28" width="4" height="138" fill="var(--a,currentColor)" fill-opacity="0.22" stroke="var(--a,currentColor)" stroke-width="0.6"/>
    <text x="504" y="16" text-anchor="middle" font-size="11" font-weight="600" fill="currentColor">${sideBLabel}</text>
    <text x="442" y="96" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">${bLeft}</text>
    <text x="566" y="96" text-anchor="middle" font-size="14" font-weight="700" fill="currentColor">${bRight}</text>
    <text x="442" y="118" text-anchor="middle" font-size="10" fill="var(--m,currentColor)">${insideWord}</text>
    <text x="566" y="118" text-anchor="middle" font-size="10" fill="var(--m,currentColor)">${insideWord}</text>

    <text x="320" y="192" text-anchor="middle" font-size="10.5" fill="var(--m,currentColor)">${foldCaption} · ${dirLabel}</text>
  </svg>
</div>`.trim();
}

export function computeSaddleStitchImpositionPlan({
  totalPages = 16,
  paperThicknessMm = 0.09,
  rtl = false,
} = {}) {
  const rawPages = Math.max(4, Number(totalPages) || 16);
  const paddedPages = Math.ceil(rawPages / 4) * 4;
  const blankPagesAdded = paddedPages - rawPages;
  const sheetCount = paddedPages / 4;
  const isRtl = Boolean(rtl);
  const sheets = [];
  const seenPages = new Set();
  let sumInvariantPassed = true;

  for (let s = 0; s < sheetCount; s += 1) {
    const pLowFront = 2 * s + 1;
    const pHighFront = paddedPages - 2 * s;
    const pLowBack = 2 * s + 2;
    const pHighBack = paddedPages - (2 * s + 1);

    const frontPair = isRtl ? [pLowFront, pHighFront] : [pHighFront, pLowFront];
    const backPair = isRtl ? [pHighBack, pLowBack] : [pLowBack, pHighBack];
    const creepMm = Number((s * 2 * Number(paperThicknessMm || 0.09)).toFixed(3));

    if (
      frontPair[0] + frontPair[1] !== paddedPages + 1 ||
      backPair[0] + backPair[1] !== paddedPages + 1
    ) {
      sumInvariantPassed = false;
    }
    for (const p of [...frontPair, ...backPair]) {
      seenPages.add(p);
    }

    sheets.push({
      sheetIndex: s + 1,
      front: frontPair,
      back: backPair,
      creepMm,
    });
  }

  const bijectionPassed = seenPages.size === paddedPages;
  return {
    requestedPages: rawPages,
    paddedPages,
    blankPagesAdded,
    sheetCount,
    rtl: isRtl,
    paperThicknessMm: Number(paperThicknessMm) || 0.09,
    maxCreepMm: sheets.length > 0 ? sheets[sheets.length - 1].creepMm : 0,
    integrityVerified: sumInvariantPassed && bijectionPassed,
    folioSumConstant: paddedPages + 1,
    sheets,
  };
}

export function bindImpositionAndLayoutButtons({
  state,
  targetDoc,
  getEl,
  computeSaddleStitchImpositionPlan: overrideImpositionPlan = null,
  computeKindlePrintBudget,
  renderImpositionAndLayoutPreviewHtml,
} = {}) {
  const planFn = typeof overrideImpositionPlan === "function" ? overrideImpositionPlan : computeSaddleStitchImpositionPlan;
  const escapeSimple = (value) =>
    String(value ?? "")
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");

  const renderReactivePreview = (mode = "imposition") => {
    const resolvedMode = mode === "layout" ? "layout" : "imposition";
    if (state) state.activePrintPreviewMode = resolvedMode;
    const host = typeof getEl === "function"
      ? getEl("impositionBookletPreviewHost", targetDoc)
      : targetDoc?.getElementById?.("impositionBookletPreviewHost");
    if (!host) return;
    const curOrientation = String(state?.orientation || "portrait").toLowerCase() === "landscape" ? "landscape" : "portrait";
    const curPaper = state?.paperFormat || "a4";
    const curCols = state?.columns || 2;
    const curFontPt = state?.fontSizePt || 9.5;
    const curFoliation = state?.foliationMode || "saddle_stitch";
    const curDuplex = state?.duplex !== false;
    const curDir = ["ar", "fa", "he", "ur", "ug", "ps", "sd"].includes(String(state?.lang || "").toLowerCase())
      ? "rtl"
      : "ltr";
    const curIsEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");
    const scopeEl = typeof getEl === "function"
      ? getEl("doseScopeSelect", targetDoc)
      : targetDoc?.getElementById?.("doseScopeSelect");
    const rawScope = String(
      scopeEl?.value ||
      (state?.selectedNaturalStagePreset ? `preset:${state.selectedNaturalStagePreset}` : state?.activeDoseScope || "1")
    );
    const estPages = rawScope === "1"
      ? 4
      : rawScope === "2"
        ? 16
        : rawScope === "preset:evangelios4"
          ? 80
          : rawScope === "preset:nt27"
            ? 280
            : rawScope === "preset:salmosProverbios"
              ? 120
              : rawScope === "3"
                ? 1200
                : 16;
    const impParams = { totalPages: estPages, paperThicknessMm: 0.09, rtl: curDir === "rtl" };
    const imp = typeof overrideImpositionPlan === "function"
      ? overrideImpositionPlan(impParams)
      : computeSaddleStitchImpositionPlan(impParams);
    const budgetCalc = typeof computeKindlePrintBudget === "function"
      ? computeKindlePrintBudget({
        fontPt: curFontPt,
        columns: curCols,
        orientation: curOrientation,
        paper: curPaper,
        uiLocale: state?.uiLocale || "es",
      })
      : { summaryText: `${curFontPt}pt · ${curCols} col · ${curPaper}` };
    const svgDiagram = renderImpositionDuplexSvgDiagram({
      uiLocale: state?.uiLocale || "es",
      dir: curDir,
      impositionMode: curFoliation === "single_sheet_20mm" ? "single_sheet_20mm" : "booklet_4n",
      foliationMode: curFoliation,
      orientation: curOrientation,
      paperFormat: curPaper,
      duplex: curDuplex,
      totalPages: estPages,
      simpleCaption: false,
    });
    const summaryBanner = curIsEn
      ? `<div class="ek-meta ek-mt-xs" data-reactive-imposition="true" data-estimated-pages="${estPages}" data-scope="${escapeSimple(rawScope)}"><strong>${imp.sheetCount} folded sheets · ${estPages} pp. · Constant folio ${imp.folioSumConstant}</strong> · ${escapeSimple(budgetCalc.summaryText)}</div>`
      : `<div class="ek-meta ek-mt-xs" data-reactive-imposition="true" data-estimated-pages="${estPages}" data-scope="${escapeSimple(rawScope)}"><strong>${imp.sheetCount} pliegos doblados · ${estPages} págs. · Folio constante ${imp.folioSumConstant}</strong> · ${escapeSimple(budgetCalc.summaryText)}</div>`;
    const legacyPreview = typeof renderImpositionAndLayoutPreviewHtml === "function"
      ? renderImpositionAndLayoutPreviewHtml({
        mode: resolvedMode,
        paper: curPaper,
        pageCount: estPages,
        columns: curCols,
        fontPt: curFontPt,
        orientation: curOrientation,
        dir: curDir,
        uiLocale: state?.uiLocale || "es",
      })
      : "";
    host.setAttribute?.("data-reactive-layout", "true");
    host.innerHTML = `${svgDiagram}<div class="imposition-tech-prepress">${summaryBanner}${legacyPreview}</div>`;
  };

  if (typeof getEl === "function") {
    for (const ctrlId of [
      "doseScopeSelect",
      "kindleFontSizeSlider",
      "kindleColumnSelector",
      "kindlePaperFormatSelector",
      "kindleOrientationSelector",
      "bibleFoliationModeSelect",
      "kindleDuplexToggle",
    ]) {
      const ctrl = getEl(ctrlId, targetDoc);
      if (ctrl && typeof ctrl.addEventListener === "function" && !ctrl._reactiveLayoutBound) {
        ctrl._reactiveLayoutBound = true;
        ctrl.addEventListener("change", () => renderReactivePreview("layout"));
        if (ctrlId === "kindleFontSizeSlider") {
          ctrl.addEventListener("input", () => renderReactivePreview("layout"));
        }
      }
    }
  }
  renderReactivePreview(state?.activePrintPreviewMode || "imposition");
}

// --- [tanda_worker_wasm_exec.js] ---
// ============================================================================
// web/mostrador/tanda_worker_wasm_exec.js — Worker WASM Transferable RPC Helpers
// SLICE-HIG4-B05: Zero main-thread fallback; Transferable ArrayBuffer RPC for
// `EXTRACT_GLYPH_CONTOURS` with deterministic AbortError on worker.terminate().
// ============================================================================

const HOOKED_WORKERS = new WeakSet();
const PENDING_BY_WORKER = new WeakMap();
let nextContourRpcSeq = 0;

function makeContourAbortError(message = "Glyph contour RPC aborted") {
  const err = new Error(message);
  err.name = "AbortError";
  return err;
}

/**
 * Extracts binary f32 glyph contours directly into an owned Uint8Array (`ArrayBuffer`)
 * via WASM `wasm_extract_glyph_contours_f32`. Throws explicitly when WASM is missing.
 */
export function extractGlyphContoursFromWasmF32({
  fontBytes = null,
  codepoint = 65,
  wasmBytes = null,
  wasmExports = null,
} = {}) {
  if (!(fontBytes instanceof Uint8Array) || fontBytes.byteLength < 64) {
    throw new Error("WASM_CONTOUR_FONT_REQUIRED: valid SFNT fontBytes (>= 64 B) required.");
  }
  const cp = Number(codepoint) >>> 0 || 65;

  if (wasmExports) {
    if (
      !wasmExports.memory ||
      typeof wasmExports.wasm_alloc !== "function" ||
      typeof wasmExports.wasm_free !== "function" ||
      typeof wasmExports.wasm_extract_glyph_contours_f32 !== "function"
    ) {
      throw new Error("WASM_CONTOUR_EXPORTS_INVALID: wasm_extract_glyph_contours_f32 missing.");
    }
    const fLen = fontBytes.byteLength;
    const outCap = 32768;
    const fPtr = wasmExports.wasm_alloc(fLen) >>> 0;
    const outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
    if (!fPtr || !outPtr || outPtr < 4096) {
      if (fPtr) wasmExports.wasm_free(fPtr, fLen);
      if (outPtr) wasmExports.wasm_free(outPtr, outCap);
      throw new Error("WASM_CONTOUR_ALLOC_FAILED");
    }
    try {
      new Uint8Array(wasmExports.memory.buffer, fPtr, fLen).set(fontBytes);
      const written = wasmExports.wasm_extract_glyph_contours_f32(fPtr, fLen, cp, outPtr, outCap);
      if (written < 32) {
        throw new Error(`WASM_CONTOUR_EMPTY_OUTPUT (cp=${cp}, written=${written})`);
      }
      const raw = new Uint8Array(written);
      raw.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
      return raw;
    } finally {
      wasmExports.wasm_free(fPtr, fLen);
      wasmExports.wasm_free(outPtr, outCap);
    }
  }

  const extracted = extractGlyphContoursWithWorkerWasm(fontBytes, cp, wasmBytes);
  if (!(extracted instanceof Uint8Array) || extracted.byteLength < 32) {
    throw new Error(`WASM_CONTOUR_EXTRACTION_UNAVAILABLE (cp=${cp})`);
  }
  return extracted;
}

/**
 * Executes `EXTRACT_GLYPH_CONTOURS` inside the Worker thread and returns a
 * zero-copy Transferable `ArrayBuffer` payload.
 */
export async function handleExtractGlyphContoursRpc(payload = {}, ensureWasmExportsFn = null) {
  const {
    reqId = "",
    jobId = "",
    fontBytes = null,
    codepoint = 65,
    wasmBytes = null,
    wasmExports = null,
    wasmUrl = "",
  } = payload || {};

  let resolvedExports = wasmExports;
  if (!resolvedExports && !(wasmBytes instanceof Uint8Array) && typeof ensureWasmExportsFn === "function") {
    resolvedExports = await ensureWasmExportsFn(wasmUrl || undefined);
  }
  const normalizedFont =
    fontBytes instanceof Uint8Array
      ? fontBytes
      : fontBytes instanceof ArrayBuffer
        ? new Uint8Array(fontBytes)
        : null;
  const contourBytes = extractGlyphContoursFromWasmF32({
    fontBytes: normalizedFont,
    codepoint,
    wasmBytes: wasmBytes instanceof Uint8Array ? wasmBytes : null,
    wasmExports: resolvedExports,
  });

  return {
    type: "glyph-contours-ready",
    reqId: String(reqId || jobId || ""),
    f32Buffer: contourBytes.buffer,
    byteLength: contourBytes.byteLength,
    mode: "wasm-contours",
  };
}

function getPendingSetForWorker(worker) {
  let set = PENDING_BY_WORKER.get(worker);
  if (!set) {
    set = new Set();
    PENDING_BY_WORKER.set(worker, set);
  }
  if (!HOOKED_WORKERS.has(worker) && typeof worker.terminate === "function") {
    HOOKED_WORKERS.add(worker);
    const origTerminate = worker.terminate.bind(worker);
    worker.terminate = function wrappedTerminate(...args) {
      for (const rejectPending of [...set]) {
        rejectPending(makeContourAbortError("Worker terminated during glyph contour RPC"));
      }
      set.clear();
      return origTerminate(...args);
    };
  }
  return set;
}

/**
 * Dispatches `EXTRACT_GLYPH_CONTOURS` over a Web Worker and rejects deterministically
 * with `AbortError` if `worker.terminate()` is invoked or `signal` aborts.
 */
export function dispatchGlyphContoursWorkerRpc(
  worker,
  {
    fontBytes = null,
    codepoint = 65,
    wasmBytes = null,
    reqId = "",
    timeoutMs = 6000,
    signal = null,
  } = {},
) {
  if (signal?.aborted) {
    return Promise.reject(makeContourAbortError("Signal already aborted"));
  }
  if (!worker || typeof worker.postMessage !== "function" || typeof worker.addEventListener !== "function") {
    return Promise.reject(new Error("WASM_CONTOUR_WORKER_UNAVAILABLE"));
  }
  const rpcId = String(reqId || `contour-${++nextContourRpcSeq}-${Date.now()}`);
  const pendingSet = getPendingSetForWorker(worker);

  return new Promise((resolve, reject) => {
    let settled = false;
    let timer = null;

    const cleanup = () => {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
      pendingSet.delete(failWithError);
      worker.removeEventListener?.("message", onMessage);
      worker.removeEventListener?.("error", onError);
      signal?.removeEventListener?.("abort", onAbort);
    };

    const failWithError = (err) => {
      if (settled) return;
      settled = true;
      cleanup();
      reject(err instanceof Error ? err : new Error(String(err || "Worker RPC failed")));
    };

    const onAbort = () => failWithError(makeContourAbortError("Aborted by caller"));
    const onError = (ev) => failWithError(new Error(ev?.message || "Worker error during glyph contour extraction"));
    const onMessage = (ev) => {
      const msg = ev?.data || {};
      if (String(msg.reqId || "") !== rpcId) return;
      if (msg.type === "glyph-contours-ready" && msg.f32Buffer instanceof ArrayBuffer) {
        if (settled) return;
        settled = true;
        cleanup();
        resolve({
          mode: "wasm-contours",
          reqId: rpcId,
          f32Buffer: msg.f32Buffer,
          contourBytes: new Uint8Array(msg.f32Buffer),
          byteLength: Number(msg.byteLength) || msg.f32Buffer.byteLength,
        });
      } else if (msg.type === "tanda-error" || msg.type === "glyph-contours-error") {
        failWithError(new Error(msg.error || "Worker contour extraction failed"));
      }
    };

    pendingSet.add(failWithError);
    worker.addEventListener("message", onMessage);
    worker.addEventListener("error", onError);
    signal?.addEventListener?.("abort", onAbort, { once: true });
    if (Number.isFinite(timeoutMs) && timeoutMs > 0) {
      timer = setTimeout(() => failWithError(new Error(`WASM_CONTOUR_RPC_TIMEOUT (${timeoutMs}ms)`)), timeoutMs);
    }

    const cleanFont = fontBytes instanceof Uint8Array ? new Uint8Array(fontBytes) : null;
    const cleanWasm = wasmBytes instanceof Uint8Array ? new Uint8Array(wasmBytes) : null;
    const transfer = [];
    if (cleanFont?.buffer) transfer.push(cleanFont.buffer);
    if (cleanWasm?.buffer) transfer.push(cleanWasm.buffer);
    worker.postMessage(
      {
        type: "EXTRACT_GLYPH_CONTOURS",
        reqId: rpcId,
        codepoint: Number(codepoint) >>> 0 || 65,
        fontBytes: cleanFont,
        wasmBytes: cleanWasm,
      },
      transfer,
    );
  });
}

export { storeWorkerTandaPdfResult } from "./drawer_print.js";
