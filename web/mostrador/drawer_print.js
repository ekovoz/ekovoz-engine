import { resolveSurfacePlane } from "./boot.js";
import { escapeHtml, svgIcon } from "./bridge_and_chapter.js";
import { resolveSelectableBridgeLang } from "./chapter_viewport_and_bridge.js";
import { findDirectSimplexForLang, loadDistributionMirrors } from "./data_layer_catalog.js";
import {
  buildEditionRenderSpecBytes16,
  computeKindlePrintBudget,
  formatCanonical80BlocksChecklistEntries,
  resolveNumericEditionId,
  renderArchiveFullEditionsSummaryHtml,
  CANONICAL_16_MACRO_TANDAS,
  computeFoliationLayout,
  hydrateEditorialProfiles,
  planSequential16MacroTandasGeneration,
  resolveNaturalStagePresetBooks,
  renderCanonical16MacroTandasSelectorHtml,
  renderImpositionAndLayoutPreviewHtml,
  renderMultiSignatureAndPocketRefugeHtml,
  resolveMacroTandaForBlock,
} from "./dosis_editions_catalog.js";
import {
  GOSPEL_14_PERICOPES_SPEC,
  REFUGE_4_SHEETS_PASSAGES_SPEC,
  CANONICAL_14_PRINT_PROFILES,
  CANONICAL_9_TOML_PROFILES,
  CANONICAL_12_BRANCH_PROFILES,
  CANONICAL_14_PLUS_2_EDITIONS_CATALOG,
  CANONICAL_16_TYPOLOGY_PROFILES,
  CANONICAL_80_BLOCKS_CATALOG,
  resolveCanonicalBlockCode,
} from "./dosis_profiles_and_fonts.js";
import {
  resolveFontFileForLangOrScript,
  resolveTier0AssetFontFilename,
  dispatchTandaWorkerJob,
  normalizeEditionSlug,
  buildCssPagedMediaPrintHtml,
  chooseEdition,
  paperForRegion,
  planDose3,
  probeFederationShardReachabilityOnce,
  renderStaticPdfPortalsHtml,
  syncDose2AndDose3LinksForActiveLang,
  bindStealthAndPagedMediaControls,
  mountUnified13Plus2ControlsInDrawer,
  renderAndBindPhotocopyPanel,
  resolveRegionalPrintDefaults,
} from "./dosis.js";
import { mountOfflineFontNoticeWithLocalImporter } from "./font_vault_codec.js";
import { decodeRfc8878RawZstdFrameJs } from "./ekpack_binary_codec.js";
import { renderEvangeliosPrintSheetHtml } from "./evangelios.js";
import { isRtlLocale } from "./i18n.js";
import {
  bindDose2And3LazySynthLinks,
  bindNaturalStagePresetsInDrawer,
  bindUnifiedDoseScopeSelector,
  collectBlockAndTandaVerses,
  executeDose2And3WorkerDispatch,
  computeSaddleStitchImpositionPlan,
  bindImpositionAndLayoutButtons,
  mountOrUpdatePrintActiveWorkBanner,
  renderCompactPdfPortalsSelectHtml,
  renderDuplexAssistantCardHtml,
  renderEditorialPreviewsAndEngineTelemetryHtml,
  renderFieldRefugeAndChecklistHtml,
  resolveDuplexFlipEdge,
} from "./print_guide_and_imposition.js";
import { getWorkPlugin } from "./stage_dom_bindings.js";
import { updatePrintConfig, resolveWorkDrawerAdapter } from "./state_store.js";
import { mountSlotView } from "./surface_compositor.js";
import { encodePaperFormatCode } from "./tanda_print_worker.js";

// --- [print_catalog_actions.js] ---
// ============================================================================
// web/mostrador/print_catalog_actions.js — Costura LCOM4 C5 (`∂(C) = 0`)
// Extraída de print_work_and_photocopy.js (`SLICE-EKO-HIG12-01` · D5 + D12):
// - Descarga Blob / Data-URI y almacenamiento de resultados del worker de tandas.
// ============================================================================

/** Revoca de forma segura un ObjectURL `blob:` sin lanzar en entornos headless/mock. */
function revokeObjectUrlSafe(url) {
  if (typeof url === "string" && url.startsWith("blob:")) {
    try {
      globalThis.URL?.revokeObjectURL?.(url);
    } catch {
      // Non-fatal in mock/non-browser runtimes
    }
  }
}

function encodePdfBytesToDataUriSafe(bytes) {
  let bin = "";
  for (let i = 0; i < bytes.byteLength; i += 1) {
    bin += String.fromCharCode(bytes[i]);
  }
  const b64 = typeof globalThis.btoa === "function" ? globalThis.btoa(bin) : Buffer.from(bytes).toString("base64");
  return `data:application/pdf;base64,${b64}`;
}

function toDownloadablePdfHref(pdfInput) {
  const parts = Array.isArray(pdfInput)
    ? pdfInput.filter((p) => p instanceof Uint8Array && p.byteLength > 0)
    : pdfInput instanceof Uint8Array && pdfInput.byteLength > 0
      ? [pdfInput]
      : [];
  if (parts.length === 0) return "";
  if (
    typeof globalThis.window !== "undefined" &&
    typeof globalThis.Blob === "function" &&
    typeof globalThis.URL?.createObjectURL === "function"
  ) {
    return globalThis.URL.createObjectURL(new globalThis.Blob(parts, { type: "application/pdf" }));
  }
  const total = parts.reduce((acc, p) => acc + p.byteLength, 0);
  const combined = new Uint8Array(total);
  let off = 0;
  for (const p of parts) {
    combined.set(p, off);
    off += p.byteLength;
  }
  return encodePdfBytesToDataUriSafe(combined);
}

/** Almacena de forma determinista el PDF o partes Blob devueltas por el worker de tandas. */
export function storeWorkerTandaPdfResult(state, keyPrefix, res, targetMacroCount = 1) {
  const urlKey = `${keyPrefix}ObjectUrl`;
  const partsKey = `${keyPrefix}WorkerBlobParts`;
  const bytesKey = `${keyPrefix}WorkerPdfBytes`;
  const parts = Array.isArray(res?.blobParts) && res.blobParts.length > 0 ? res.blobParts : null;
  if (!parts && (!(res?.pdfBytes instanceof Uint8Array) || res.pdfBytes.byteLength <= 0)) return false;
  revokeObjectUrlSafe(state[urlKey]);
  state[partsKey] = parts || [res.pdfBytes];
  state[bytesKey] = parts ? (parts.length === 1 ? parts[0] : null) : res.pdfBytes;
  state[urlKey] = toDownloadablePdfHref(state[partsKey]);
  if (keyPrefix === "dose3") {
    const activePreset = String(state.selectedNaturalStagePreset || "").trim();
    const isFull66 = Boolean(state.generateFull66BookBible && targetMacroCount === 16);
    state._dose3Streamed16Of16 = isFull66;
    state._dose3CompiledScope = activePreset && activePreset !== "biblia66"
      ? `preset:${activePreset}`
      : isFull66
        ? "full66"
        : `mt:${targetMacroCount}`;
  }
  return true;
}

// --- [print_config_projector.js] ---
// ============================================================================
// web/mostrador/print_config_projector.js — Extracted Print Configurator & Substrate Resolver
// Decision D4-R2: Consolidated printConfig SSOT, direct 14+2 Editions selector (incl.
// Ed. 15 Bilingual Bridge 62/38 & Ed. 16 CC0 Notebook 45mm margin), and Grambank wiring.
// ============================================================================

/**
 * Sincroniza controles de imposición a partir de un perfil editorial canónico (extraído de dosis.js · C10).
 */
export function syncPrintDrawerControlsFromEditionProfile(
  profileId = "02_2col_pastoral",
  targetDoc = null,
  catalog = CANONICAL_14_PRINT_PROFILES,
) {
  const list = Array.isArray(catalog) && catalog.length > 0 ? catalog : CANONICAL_14_PRINT_PROFILES;
  const cleanId = String(profileId || "02_2col_pastoral").trim();
  const numPrefix = cleanId.match(/^(\d{2})_/)?.[1] || "";
  const found =
    list.find((p) => p && (p.id === cleanId || p.editionSlug === cleanId)) ||
    CANONICAL_9_TOML_PROFILES.find((p) => p && p.id === cleanId) ||
    CANONICAL_14_PLUS_2_EDITIONS_CATALOG.find((p) => p && p.id === cleanId) ||
    (numPrefix && list.find((p) => p && String(p.id || "").startsWith(`${numPrefix}_`))) ||
    CANONICAL_14_PRINT_PROFILES[1] ||
    CANONICAL_14_PRINT_PROFILES[0];

  const columns = Number(found.columns) || (cleanId.includes("3col") ? 3 : cleanId.includes("1col") ? 1 : 2);
  const fontPt = Number(found.fontPt) || (cleanId.includes("3col") ? 8.0 : 9.5);
  const rawPaper = String(found.paperSize || found.paper_size || "A4");
  const rawPaperLower = rawPaper.toLowerCase();
  const paper = rawPaperLower.includes("a3")
    ? "a3"
    : rawPaperLower.includes("folio") || rawPaperLower.includes("oficio")
      ? "folio"
      : rawPaperLower.includes("letter") || rawPaperLower.includes("carta")
        ? "letter"
        : "a4";
  const orientation = rawPaperLower.includes("landscape") ? "landscape" : "portrait";
  const rawImpMode = String(
    found.impositionMode ||
    found.imposition_mode ||
    found.parsed?.imposition?.mode ||
    (cleanId.includes("refugio") ||
      cleanId.includes("3col") ||
      cleanId.includes("bolsillo") ||
      cleanId.includes("evangelio")
      ? "saddle_stitch"
      : "single_sheet_20mm"),
  );
  const foliationMode =
    rawImpMode === "saddle_stitch" || rawImpMode === "multi_signature_4n"
      ? "saddle_stitch"
      : "single_sheet_20mm";

  const budgetPaperLabel =
    paper === "a3"
      ? "A3"
      : paper === "folio"
        ? "Folio"
        : paper === "letter"
          ? "Letter"
          : "A4";
  const budget = computeKindlePrintBudget({
    fontPt,
    columns,
    orientation,
    paper: budgetPaperLabel,
  });

  if (targetDoc && typeof targetDoc.getElementById === "function") {
    const fontEl = targetDoc.getElementById("kindleFontSizeSlider");
    if (fontEl) fontEl.value = String(fontPt);
    const colEl = targetDoc.getElementById("kindleColumnSelector");
    if (colEl) colEl.value = String(columns);
    const paperEl = targetDoc.getElementById("kindlePaperFormatSelector");
    if (paperEl) paperEl.value = paper;
    const orientEl = targetDoc.getElementById("kindleOrientationSelector");
    if (orientEl) orientEl.value = orientation;
    const folEl = targetDoc.getElementById("bibleFoliationModeSelect");
    if (folEl) folEl.value = foliationMode;
    const outEl = targetDoc.getElementById("kindleBudgetOutput");
    if (outEl) outEl.textContent = budget.summaryText;
  }

  return {
    profileId: found.id,
    columns,
    fontPt,
    paper,
    orientation,
    foliationMode,
    tomlPath: found.tomlPath || `obras/biblia/profiles/${found.id}.toml`,
    budget,
  };
}

function normalizeChapterMapToEntries(bookCode, chapterNum, versesMap) {
  if (Array.isArray(versesMap)) return versesMap;
  if (!versesMap || typeof versesMap !== "object") return [];
  return Object.keys(versesMap)
    .sort((a, b) => (Number(a) || 0) - (Number(b) || 0))
    .map((vNum) => ({ ref: `${bookCode} ${chapterNum}:${vNum}`, text: String(versesMap[vNum] ?? "") }));
}

export function filterBookEntriesRange(entries, bookCode, minCh = 1, maxCh = 999, minV = 1, maxV = 999) {
  const out = [];
  for (const item of entries) {
    const m = String(item?.ref || "").match(/^([A-Z0-9]+)\s+(\d+):(\d+)/i);
    if (!m) continue;
    if (String(m[1]).toUpperCase() !== String(bookCode).toUpperCase()) continue;
    const ch = Number(m[2]);
    const v = Number(m[3]);
    if (ch < minCh || ch > maxCh) continue;
    if (ch === minCh && v < minV) continue;
    if (ch === maxCh && v > maxV) continue;
    out.push(item);
  }
  return out;
}

function flattenLoadedBookChapters(bookCode, chaptersObj) {
  if (!chaptersObj || typeof chaptersObj !== "object") return [];
  const entries = [];
  const isChapArray = Array.isArray(chaptersObj);
  const chapNums = Object.keys(chaptersObj).sort((a, b) => (Number(a) || 0) - (Number(b) || 0));
  for (const chKey of chapNums) {
    const chDisplay = isChapArray ? Number(chKey) + 1 : chKey;
    const chVal = chaptersObj[chKey];
    if (Array.isArray(chVal)) {
      for (const v of chVal) {
        if (Array.isArray(v) && v.length >= 3 && v[2]) {
          entries.push({ ref: `${bookCode} ${chDisplay}:${v[0] ?? 1}`, text: String(v[2]) });
        } else if (v && v.text) {
          entries.push({ ref: `${bookCode} ${chDisplay}:${v.start ?? v.verse ?? 1}`, text: String(v.text) });
        }
      }
    } else if (chVal && typeof chVal === "object") {
      const versesMap = chVal.verses && typeof chVal.verses === "object" ? chVal.verses : chVal;
      const vNums = Object.keys(versesMap).sort((a, b) => (Number(a) || 0) - (Number(b) || 0));
      for (const vKey of vNums) {
        if (typeof versesMap[vKey] === "string") {
          entries.push({ ref: `${bookCode} ${chDisplay}:${vKey}`, text: versesMap[vKey] });
        }
      }
    }
  }
  return entries;
}

export async function resolveEditionSubstrateForProfile(
  profId,
  {
    state = {},
    dataLayer = null,
    curLang = "es",
    activeBook = "GEN",
    activeChapter = 1,
    columns = 2,
    fontPt = 9.5,
    paper = "a4",
    orientation = "portrait",
    booklet4n = false,
  } = {},
) {
  const id = String(profId || "02_2col_pastoral").trim();
  const baseVerses =
    Array.isArray(state.fullBookVerses) && state.fullBookVerses.length > 0
      ? state.fullBookVerses
      : normalizeChapterMapToEntries(activeBook, activeChapter, state.lastNavResult?.chapter?.verses || {});

  if (id.includes("checklist_80_bloques")) {
    return {
      book: "GEN",
      chapter: 1,
      verses: formatCanonical80BlocksChecklistEntries(curLang),
      bridgeVerses: null,
      editionMode: 0,
      columns: 2,
      fontPt: 9.0,
      paper: "a4",
      orientation: "portrait",
      booklet4n: false,
    };
  }

  const loadBookEntries = async (langCode, bookCode) => {
    if (typeof dataLayer?.loadBookFromEkpackRange !== "function") return [];
    const res = await dataLayer.loadBookFromEkpackRange(langCode, bookCode);
    return String(res?.status || "").toLowerCase() === "ready"
      ? flattenLoadedBookChapters(bookCode, res.data?.chapters)
      : [];
  };

  if (id.includes("refugio_4_hojas")) {
    const bridgeLang = resolveSelectableBridgeLang({ state, curLang });
    const vernOut = [];
    const bridgeOut = [];
    const vernByBook = new Map();
    const bridgeByBook = new Map();
    for (const p of REFUGE_4_SHEETS_PASSAGES_SPEC) {
      if (!vernByBook.has(p.book)) {
        vernByBook.set(p.book, await loadBookEntries(curLang, p.book));
        bridgeByBook.set(p.book, await loadBookEntries(bridgeLang, p.book));
      }
      for (const item of filterBookEntriesRange(vernByBook.get(p.book), p.book, p.chapter, p.chapter, p.startVerse, p.endVerse)) {
        vernOut.push(item);
      }
      for (const item of filterBookEntriesRange(bridgeByBook.get(p.book), p.book, p.chapter, p.chapter, p.startVerse, p.endVerse)) {
        bridgeOut.push(item);
      }
    }
    return {
      book: "GEN",
      chapter: 1,
      verses: vernOut.length > 0 ? vernOut : baseVerses,
      bridgeVerses: bridgeOut.length > 0 ? bridgeOut : null,
      editionMode: 15,
      columns: 2,
      fontPt: 8.5,
      paper: "a4",
      orientation: "portrait",
      booklet4n: true,
    };
  }

  if (id === "10_evangelio_14_pericopas") {
    const gospelOut = [];
    const gospelByBook = new Map();
    for (const p of GOSPEL_14_PERICOPES_SPEC) {
      if (!gospelByBook.has(p.book)) {
        gospelByBook.set(p.book, await loadBookEntries(curLang, p.book));
      }
      const slice = filterBookEntriesRange(gospelByBook.get(p.book), p.book, p.chapter, p.chapter, p.startVerse, p.endVerse);
      if (slice.length > 0) {
        gospelOut.push({ ref: `${p.book} ${p.chapter}:${p.startVerse}`, text: `[${p.title}] ${slice[0].text}` });
        for (let k = 1; k < slice.length; k += 1) gospelOut.push(slice[k]);
      }
    }
    return {
      book: "JHN",
      chapter: 1,
      verses: gospelOut.length > 0 ? gospelOut : baseVerses,
      bridgeVerses: null,
      editionMode: 0,
      columns: 2,
      fontPt: 10.0,
      paper: "a4",
      orientation: "portrait",
      booklet4n: true,
    };
  }

  if (id === "06_bilingue_paralela") {
    const bridgeLang = resolveSelectableBridgeLang({ state, curLang });
    let bridgeEntries = await loadBookEntries(bridgeLang, activeBook);
    const cachedBridgeVerses = state.lastBridgeChapter?.verses || state.lastNavResult?.bridgeChapter?.verses;
    if (bridgeEntries.length === 0 && cachedBridgeVerses) {
      bridgeEntries = normalizeChapterMapToEntries(activeBook, activeChapter, cachedBridgeVerses);
    }
    return {
      book: activeBook,
      chapter: activeChapter,
      verses: baseVerses,
      bridgeVerses: bridgeEntries.length > 0 ? bridgeEntries : null,
      editionMode: 15,
      maternalWidthPct: 62,
      bridgeWidthPct: 38,
      bilingualRatio: "62/38",
      columns: 2,
      fontPt: 9.5,
      paper,
      orientation,
      booklet4n,
    };
  }

  if (id === "05_interlineal_estudio") {
    const chapEntries = normalizeChapterMapToEntries(
      activeBook,
      activeChapter,
      state.lastNavResult?.chapter?.verses || {},
    );
    const activeSet = chapEntries.length > 0 ? chapEntries : baseVerses;
    let matrixRes = state.lastNavResult?.matrix || state.lastNavResult?.chapterMatrix || null;
    if ((!matrixRes || !Array.isArray(matrixRes.rows) || matrixRes.rows.length === 0) && typeof dataLayer?.loadChapterMatrix === "function") {
      matrixRes = await dataLayer.loadChapterMatrix(activeBook, activeChapter);
      if (!matrixRes || !Array.isArray(matrixRes.rows) || matrixRes.rows.length === 0) {
        matrixRes = await dataLayer.loadChapterMatrix(activeBook, activeChapter, { force: true });
      }
      if (!matrixRes || !Array.isArray(matrixRes.rows) || matrixRes.rows.length === 0) {
        throw new Error(`TIER0_MATRIX_UNAVAILABLE:${activeBook}.${activeChapter}`);
      }
    }
    const matrixRows = Array.isArray(matrixRes?.rows) ? matrixRes.rows : [];
    const interlinearVerses = activeSet.map((entry) => {
      const vMatch = String(entry.ref || "").match(/:(\d+)$/);
      const vNum = Number(vMatch ? vMatch[1] : 1) || 1;
      const tokens = matrixRows.filter((r) =>
        Array.isArray(r) ? Number(r[0]) === vNum : Number(r?.verse ?? r?.v ?? 0) === vNum,
      );
      if (tokens.length === 0) {
        return { ref: entry.ref, text: entry.text };
      }
      const colsSummary = tokens
        .map((tk, tkIdx) => {
          const c02Pos = `w${tkIdx + 1}`;
          const surf = Array.isArray(tk) ? tk[1] || "" : tk.surface || tk.c03 || "";
          const lem = Array.isArray(tk) ? tk[2] || "" : tk.lemma || tk.c04 || "";
          const strong = Array.isArray(tk) ? tk[3] || "" : tk.strong || tk.c05 || "";
          const morph = Array.isArray(tk) ? tk[4] || "" : tk.morph || tk.c06 || "";
          const domain = Array.isArray(tk) ? tk[5] || "" : tk.domain || tk.c07 || "";
          const glossEn = Array.isArray(tk) ? tk[6] || "" : tk.gloss_en || tk.c08 || "";
          const glossEs = Array.isArray(tk) ? tk[7] || "" : tk.gloss_es || tk.gloss || tk.c09 || "";
          const gloss = glossEn && glossEs && glossEn !== glossEs
            ? (curLang.startsWith("en") ? `${glossEn}/${glossEs}` : `${glossEs}/${glossEn}`)
            : (glossEs || glossEn);
          const clause = Array.isArray(tk) ? tk[8] || "" : tk.clause || tk.c10 || "";
          const c11 = Array.isArray(tk) ? tk[9] || "" : tk.c11 || "";
          const c12 = Array.isArray(tk) ? tk[10] || "" : tk.c12 || "";
          const c13 = Array.isArray(tk) ? tk[11] || "" : tk.c13 || "";
          const c14 = Array.isArray(tk) ? tk[12] || "" : tk.c14 || "";
          const translitAscii = Array.isArray(tk) && tk[14] && tk[13] && tk[14] !== tk[13] ? tk[13] : "";
          const translit = Array.isArray(tk) ? tk[14] || tk[13] || "" : tk.translit || tk.c15 || "";
          const extras = [domain, clause, c11, c12, c13, c14, translitAscii, translit].filter(Boolean);
          return extras.length > 0
            ? `[${surf}|${lem}|${strong}|${morph}|${c02Pos}|${gloss}|${extras.join("|")}]`
            : `[${surf}|${lem}|${strong}|${morph}|${c02Pos}|${gloss}]`;
        })
        .join(" ");
      return { ref: entry.ref, text: `${entry.text} ‖ ${colsSummary}` };
    });
    const isNtInterlinear = /^(MAT|MRK|MAR|LUK|JHN|ACT|ROM|1CO|2CO|GAL|EPH|PHP|COL|1TH|2TH|1TI|2TI|TIT|PHM|HEB|JAS|1PE|2PE|1JN|2JN|3JN|JUD|REV)$/i.test(
      String(activeBook || "").trim(),
    );
    return {
      book: activeBook,
      chapter: activeChapter,
      verses: interlinearVerses,
      bridgeVerses: null,
      bridgeFontFile: isNtInterlinear ? "EBGaramond-Greek-Biblical.ttf" : "Cardo-Hebrew-Biblical.ttf",
      tertiaryFontFile: isNtInterlinear ? "Cardo-Hebrew-Biblical.ttf" : "EBGaramond-Greek-Biblical.ttf",
      editionMode: 0,
      columns: 1,
      fontPt: 9.0,
      paper: "a4",
      orientation: "portrait",
      booklet4n: false,
    };
  }

  return {
    book: activeBook,
    chapter: activeChapter,
    verses: baseVerses,
    bridgeVerses: null,
    editionMode: id === "07_cuaderno_5lineas_apaisado" ? 16 : 0,
    columns,
    fontPt,
    paper,
    orientation: id === "07_cuaderno_5lineas_apaisado" ? "landscape" : orientation,
    booklet4n,
  };
}

/**
 * Computes optimal typological print preset from Grambank 12 branches + 16 typologies.
 */
function resolveDefaultTypologyForLang(langCode = "es") {
  const base = String(langCode || "es").trim().toLowerCase().split("-")[0];
  const typoMap = {
    es: ["G_01_latin_extended", "es_typology"],
    en: ["G_01_latin_extended", "en_typology"],
    fr: ["G_01_latin_extended", "fr_typology"],
    pt: ["G_01_latin_extended", "pt_typology"],
    it: ["G_01_latin_extended", "it_typology"],
    id: ["G_06_austronesian", "id_typology"],
    tr: ["G_03_turkic_altaic", "tr_typology"],
    ru: ["G_02_cyrillic_slavic", "ru_typology"],
    he: ["G_04_semitic_hebrew", "he_typology"],
    grc: ["G_01_latin_extended", "grc_typology"],
    ar: ["G_05_arabic_persian", "ar_typology"],
    fa: ["G_05_arabic_persian", "fa_typology"],
    ur: ["G_05_arabic_persian", "ur_typology"],
    hi: ["G_07_indo_aryan", "hi_typology"],
    bn: ["G_07_indo_aryan", "bn_typology"],
    ja: ["G_08_cjk", "ja_typology"],
    ko: ["G_08_cjk", "ko_typology"],
    zh: ["G_08_cjk", "zh_typology"],
    stp: ["G_10_americas_uto_aztecan", "stp_typology"],
    quc: ["G_10_americas_uto_aztecan", "quc_typology"],
    gn: ["G_10_americas_uto_aztecan", "gn_typology"],
  };
  const [branchId, typologyId] = typoMap[base] || ["G_01_latin_extended", "es_typology"];
  const hasBranch = CANONICAL_12_BRANCH_PROFILES.some((b) => b.id === branchId);
  const hasTypo = CANONICAL_16_TYPOLOGY_PROFILES.some((t) => t.id === typologyId);
  return {
    branchId: hasBranch ? branchId : (CANONICAL_12_BRANCH_PROFILES.find((b) => b.parsed?.word_order === "SVO")?.id || CANONICAL_12_BRANCH_PROFILES[0]?.id || "G_01_latin_extended"),
    typologyId: hasTypo ? typologyId : (CANONICAL_16_TYPOLOGY_PROFILES.find((t) => t.lang_code === base || t.id === "es_typology")?.id || CANONICAL_16_TYPOLOGY_PROFILES[0]?.id || "es_typology"),
  };
}

function resolveGrambankTypologyPrintPreset(branchId = "", typologyId = "") {
  const branch =
    CANONICAL_12_BRANCH_PROFILES.find((b) => b.id === branchId) ||
    CANONICAL_12_BRANCH_PROFILES.find((b) => b.parsed?.word_order === "SVO") ||
    CANONICAL_12_BRANCH_PROFILES[0] ||
    { id: "G_01_latin_extended", parsed: { word_order: "SVO" } };
  const typology =
    CANONICAL_16_TYPOLOGY_PROFILES.find((t) => t.id === typologyId) ||
    CANONICAL_16_TYPOLOGY_PROFILES.find((t) => t.id === "es_typology") ||
    CANONICAL_16_TYPOLOGY_PROFILES[0] ||
    { id: "es_typology", lang_code: "es", word_order: "SVO" };
  const bid = String(branch.id || "");
  const isVsoOrPolysynth =
    /VSO/i.test(String(typology.word_order || "")) ||
    /polysynthetic|americas|uto_aztecan|mayan|quechuan|niger|austronesian/i.test(bid);
  const isLargeScript = /arabic|cjk|cyrillic|indic|brahmic|ethiopic/i.test(bid);
  return {
    branchId: bid,
    typologyId: String(typology.id || ""),
    edition: isVsoOrPolysynth ? "06_bilingue_paralela" : isLargeScript ? "04_letra_grande_13_5pt" : "02_2col_pastoral",
    columns: isVsoOrPolysynth || isLargeScript ? 1 : 2,
    fontSizePt: isLargeScript ? 12.0 : isVsoOrPolysynth ? 10.5 : 9.5,
    orientation: isVsoOrPolysynth ? "landscape" : "portrait",
  };
}

/**
 * Applies selected Grambank branch + typology directly into EkovozStore `printConfig`
 * and optionally triggers a live worker job.
 */
async function applyGrambankTypologyToPrint(ctx = {}, branchId, typologyId, { triggerJob = false } = {}) {
  const { state = {}, store = null, targetDoc = null } = ctx;
  const preset = resolveGrambankTypologyPrintPreset(branchId, typologyId);
  state.activeBranchId = preset.branchId;
  state.activeTypologyId = preset.typologyId;
  state.activePrintProfileId = preset.edition;
  state.edition = normalizeEditionSlug(preset.edition, { paperFormat: state.paperFormat || "a4", columns: preset.columns });
  state.columns = preset.columns;
  state.fontSizePt = preset.fontSizePt;
  state.orientation = preset.orientation;
  if (store) {
    updatePrintConfig(store, {
      edition: state.edition,
      columns: preset.columns,
      fontSizePt: preset.fontSizePt,
      orientation: preset.orientation,
      activeBranchId: preset.branchId,
      activeTypologyId: preset.typologyId,
    });
  }
  if (targetDoc) {
    syncPrintDrawerControlsFromEditionProfile(preset.edition, targetDoc);
  }
  let jobResult = null;
  if (triggerJob) {
    const langCode = String(state.effectiveCorpusLang || state.lang || "es").trim() || "es";
    const entries = normalizeChapterMapToEntries(
      state.book || "GEN",
      state.chapter || 1,
      state.lastNavResult?.chapter?.verses || {},
    );
    const editionId = resolveNumericEditionId(preset.edition);
    const renderSpec =
      editionId > 0
        ? buildEditionRenderSpecBytes16(editionId, {
          columns: preset.columns,
          fontTenthsPt: Math.round(preset.fontSizePt * 10),
          paperCode: encodePaperFormatCode(state.paperFormat || "a4", preset.orientation),
          extFlags: packEditionRenderSpecExtFlags({
            outlineBookmarks: Boolean(preset?.outlineBookmarks ?? true),
            knuthPlassStrict: Boolean(preset?.knuthPlassStrict ?? false),
          }),
        })
        : null;
    jobResult = await dispatchTandaWorkerJob({
      lang: langCode,
      book: state.book || "GEN",
      chapter: state.chapter || 1,
      verses: entries,
      editionId,
      editionRenderSpec: renderSpec,
      editionMode: preset.edition === "06_bilingue_paralela" ? 15 : 0,
      columns: preset.columns,
      fontPt: preset.fontSizePt,
      paper: state.paperFormat || "a4",
      orientation: preset.orientation,
      includeBoldFont: true,
      dir: isRtlLocale(langCode) ? "rtl" : "ltr",
      booklet4n: true,
      maxPagesPerTanda: 0,
    });
  }
  return { preset, jobResult };
}

/**
 * Mounts direct 14+2 editions quick selector (explicitly surfacing Ed. 15 62/38 & Ed. 16 CC0 45mm)
 * and Grambank typology bridge inside #bibleKindleConfigurator.
 */
function ensureDirectEditionsAndGrambankControls(ctx = {}) {
  const { state = {}, store = null, targetDoc = null, getEl, onConfigChanged } = ctx;
  const cfgHost = typeof getEl === "function" ? getEl("bibleKindleConfigurator", targetDoc) : null;
  if (!cfgHost || !targetDoc || typeof targetDoc.createElement !== "function") return null;

  const wrap =
    (typeof getEl === "function" ? getEl("direct14Plus2EditionBar", targetDoc) : null) ||
    targetDoc.createElement("div");
  const isNewWrap = wrap.id !== "direct14Plus2EditionBar";
  wrap.id = "direct14Plus2EditionBar";
  wrap.className = "direct-14-plus-2-bar";
  const isEn = String(state.uiLocale || "es").toLowerCase().startsWith("en");
  const activeEd = String(state.activePrintProfileId || state.edition || "02_2col_pastoral");
  const activeMeta =
    CANONICAL_14_PLUS_2_EDITIONS_CATALOG.find((ed) => ed.id === activeEd) ||
    CANONICAL_14_PLUS_2_EDITIONS_CATALOG[0];
  const liveCols = Number(state.columns) || 2;
  const livePt = Number(state.fontSizePt) || 9.5;
  const livePaper = String(state.paperFormat || "a4").toUpperCase();
  const baseLabel = String(activeMeta?.label || activeEd).replace(/\s*\([^)]*pt[^)]*\)\s*$/i, "").trim();
  const activeBadge =
    activeMeta?.id === "06_bilingue_paralela"
      ? isEn ? `Ed. 15 · Bilingual Bridge 62/38 (${liveCols} col · ${livePt}pt · ${livePaper})` : `Ed. 15 · Puente Bilingüe 62/38 (${liveCols} col · ${livePt}pt · ${livePaper})`
      : activeMeta?.id === "07_cuaderno_5lineas_apaisado"
        ? isEn ? `Ed. 16 · Field Notebook CC0 (45 mm · ${livePaper})` : `Ed. 16 · Cuaderno de Campo CC0 (margen 45 mm · ${livePaper})`
        : `${baseLabel} (${liveCols} col · ${livePt}pt · ${livePaper})`;
  const defaultTypo = resolveDefaultTypologyForLang(state.effectiveCorpusLang || state.lang || "es");
  const branchId = state.activeBranchId || defaultTypo.branchId;
  const typoId = state.activeTypologyId || defaultTypo.typologyId;
  state.activeBranchId = branchId;
  state.activeTypologyId = typoId;
  wrap.setAttribute?.("data-auto-typology", "true");
  wrap.innerHTML =
    `<div id="activeEditionImpositionSummary" class="ek-row-wrap" data-active-edition-id="${escapeHtml(activeEd)}">` +
    `<span><strong>${isEn ? "Active edition:" : "Edición activa:"}</strong> ${escapeHtml(activeBadge)}</span>` +
    `</div>`;
  if (isNewWrap && typeof cfgHost.appendChild === "function") {
    cfgHost.appendChild(wrap);
  }
  return wrap;
}

export function packEditionRenderSpecExtFlags({ outlineBookmarks = false, knuthPlassStrict = false } = {}) {
  let mask = 0;
  if (outlineBookmarks) mask |= 1;
  if (knuthPlassStrict) mask |= 2;
  return mask & 0xff;
}

// --- [drawer_print.js] ---
// ============================================================================
// web/mostrador/drawer_print.js — Gaveta 2 (Imprimir, 14+2 Ediciones PDF, Imposición 4n & Fotocopia Sauvola)
// Slimmed LCOM4 module (D1-R2, D4-R2, D5-R2, D6-R2): delegates social/photocopy
// cards to social_and_photocopy_cards.js, unified printConfig & direct 14+2 +
// Grambank wiring to print_config_projector.js, and stealth naming to stealth_filename.js.
// ============================================================================

const HAREL_PRINT_SUBTABS = ["doses", "imposition"];
const HAREL_PRINT_SUBTABS_CONST = HAREL_PRINT_SUBTABS;

export function renderPrintDrawerPanelsSyncInDrawer(ctx = {}) {
  const { state, targetDoc, getEl, hydratePrintDrawerPanels } = ctx;
  mountOrUpdatePrintActiveWorkBanner(getEl("biblePrintEditionsSheet", targetDoc), targetDoc, state);
  getWorkPlugin(state?.activeWork).mountPrint({ state, targetDoc, getEl, dataLayer: ctx.dataLayer, dispatchWorker: state?.dispatchEvangeliosWorker, archiveIndex: state?.evangeliosArchiveIndex, renderPrintSheet: renderEvangeliosPrintSheetHtml });
  const liveBlock = resolveCanonicalBlockCode(state.book, state.chapter, state.verse);
  const passageKey = `${state.book}.${state.chapter}`;
  if (state.activeBlockPassageKey !== passageKey) {
    state.activeBlockPassageKey = passageKey;
    state.activeBlockNumber = liveBlock.blockNumber || 1;
  }
  syncDose2AndDose3LinksForActiveLang({ state, targetDoc, getEl });
  bindDose2And3LazySynthLinks({
    state,
    targetDoc,
    getEl,
    planSequential16MacroTandasGeneration,
  resolveNaturalStagePresetBooks,
    isRtlLocale,
    hydratePrintDrawerPanels,
  });
  bindNaturalStagePresetsInDrawer({ state, targetDoc, getEl, hydratePrintDrawerPanels });

  const stealthBlkNum = Number(state.activeBlockNumber) || liveBlock.blockNumber || 1;
  bindStealthAndPagedMediaControls({
    ctx,
    state,
    targetDoc,
    getEl,
    stealthBlkNum,
    buildCssPagedMediaPrintHtml,
    renderPrintDrawerPanelsSyncInDrawer,
  });

  const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const regionalDefaults = resolveRegionalPrintDefaults(state.countryIso2 || "MX", {
    lang: state.lang,
    uiLocale: state.uiLocale || "es",
  });
  const effectivePaper = state.paperFormat || regionalDefaults.paperFormat || regionalDefaults.paper || paperForRegion(state.countryIso2 || "MX");
  const effectiveEdition = state.edition || regionalDefaults.edition || chooseEdition(["2col-a4", "2col-letter"], effectivePaper);
  const activeOrientation = String(state.orientation || "portrait").toLowerCase() === "landscape" ? "landscape" : "portrait";
  state.orientation = activeOrientation;
  const activeFontPt = Number(state.fontSizePt) || 9.5;
  state.fontSizePt = activeFontPt;
  const fontSliderEl = getEl("kindleFontSizeSlider", targetDoc);
  if (fontSliderEl) fontSliderEl.value = String(activeFontPt);
  const fontValEl = getEl("kindleFontSizeValue", targetDoc);
  if (fontValEl) fontValEl.textContent = `${activeFontPt.toFixed(1)} pt`;
  const paperSelEl = getEl("kindlePaperFormatSelector", targetDoc);
  if (paperSelEl) paperSelEl.value = effectivePaper;
  const orientSel = getEl("kindleOrientationSelector", targetDoc);
  if (orientSel) orientSel.value = activeOrientation;

  const budget = computeKindlePrintBudget({
    fontPt: activeFontPt,
    columns: state.columns || 2,
    orientation: activeOrientation,
    paper: effectivePaper || "a4",
    uiLocale: state.uiLocale || "es",
  });
  const budgetOutput = getEl("kindleBudgetOutput", targetDoc);
  if (budgetOutput) {
    budgetOutput.textContent = budget.summaryText;
    if (typeof budgetOutput.setAttribute === "function") {
      budgetOutput.setAttribute("data-cpl", String(budget.cpl));
      budgetOutput.setAttribute("data-estimated-pages", String(budget.estimatedPages));
      budgetOutput.setAttribute("data-effective-columns", String(budget.effectiveColumns));
    }
  }

  const workAdapter = resolveWorkDrawerAdapter(state);
  const printSheetEl = getEl("biblePrintEditionsSheet", targetDoc);
  if (printSheetEl && typeof printSheetEl.setAttribute === "function") {
    printSheetEl.setAttribute("data-work-print-mode", workAdapter.printMode || "bible_editions");
    printSheetEl.setAttribute("data-print-progressive", "2-step");
    printSheetEl.setAttribute("data-print-active-step", state.activeSubtabBySheet?.print === "imposition" ? "2" : "1");
  }

  ensureDirectEditionsAndGrambankControls({
    ...ctx,
    onConfigChanged: () => renderPrintDrawerPanelsSyncInDrawer(ctx),
  });
  mountUnified13Plus2ControlsInDrawer({ ...ctx, onConfigChanged: () => renderPrintDrawerPanelsSyncInDrawer(ctx) });

  const flipEdgeInfo = resolveDuplexFlipEdge(
    activeOrientation,
    state.foliationMode || "saddle_stitch",
    state.uiLocale || "es",
  );
  const duplexToggleEl = getEl("kindleDuplexToggle", targetDoc);
  if (duplexToggleEl && typeof duplexToggleEl.setAttribute === "function") {
    duplexToggleEl.setAttribute("data-flip-edge", flipEdgeInfo.edge);
  }
  const duplexLabelTextEl = getEl("kindleDuplexLabelText", targetDoc);
  if (duplexLabelTextEl) {
    duplexLabelTextEl.textContent = flipEdgeInfo.toggleLabel;
  }

  const advBtn = getEl("btnToggleImpositionAdvanced", targetDoc);
  if (advBtn && typeof advBtn.addEventListener === "function" && !advBtn._impAdvBound) {
    advBtn._impAdvBound = true;
    advBtn.addEventListener("click", () => {
      const wrap = getEl("impositionAdvancedControlsWrap", targetDoc);
      const panelsHost = getEl("impositionAdvancedPanelsHost", targetDoc);
      const nextOpen = wrap ? wrap.hidden : (panelsHost ? panelsHost.hidden : false);
      if (wrap) wrap.hidden = !nextOpen;
      if (panelsHost) panelsHost.hidden = !nextOpen;
      advBtn.setAttribute("aria-expanded", String(nextOpen));
    });
  }

  bindUnifiedDoseScopeSelector({ state, targetDoc, getEl, hydratePrintDrawerPanels });
  const fieldPdfsHost = getEl("printFieldPdfsHost", targetDoc);
  if (fieldPdfsHost) {
    const activeCorpusCode = state.effectiveCorpusLang || state.lang || "es";
    if (!state.distributionMirrors && typeof loadDistributionMirrors === "function") {
      void loadDistributionMirrors()
        .then((m) => {
          if (m) {
            state.distributionMirrors = m;
            renderPrintDrawerPanelsSyncInDrawer(ctx);
          }
        })
        .catch(() => { });
    }
    const directSimplex = findDirectSimplexForLang(state.distributionMirrors || null, activeCorpusCode);
    const portalsCleanHtml = renderCompactPdfPortalsSelectHtml(renderStaticPdfPortalsHtml(activeCorpusCode, state.uiLocale || "es"), state.uiLocale || "es", { directSimplex });
    const totalArchiveEditions = Number(state.archiveFullEditions?.total_editions) || (state.archiveFullEditions?.editions && typeof state.archiveFullEditions.editions === "object" ? Object.keys(state.archiveFullEditions.editions).length : 0) || 262;
    const kitsAndSamplesSummary = `${svgIcon("book", { size: 14 })} ` + (isEn
      ? `Complete editions (${totalArchiveEditions}) & 80-booklet print tracker`
      : `Ediciones completas (${totalArchiveEditions}) y avance por 80 cuadernillos`);
    const archiveInnerHtml = renderArchiveFullEditionsSummaryHtml(state.archiveFullEditions || null, activeCorpusCode, state.uiLocale || "es", { unwrapDetails: true });
    const fieldKitsInnerHtml = `${archiveInnerHtml}${portalsCleanHtml}${renderFieldRefugeAndChecklistHtml(state.editorialProfiles || null, state.uiLocale || "es", { surfacePlane: resolveSurfacePlane(state) })}${renderEditorialPreviewsAndEngineTelemetryHtml({ uiLocale: state.uiLocale || "es" })}`;
    const kitsDisclosureHtml = `<details id="printFieldKitsAndSamplesDetails" class="r9-stratum-accordion ek-mt-xs"><summary class="ek-title-sm">${kitsAndSamplesSummary}</summary>${fieldKitsInnerHtml}</details>`;
    const delgadoStepNote = `<p id="printDelgadoPassageAnchor" class="ek-meta ek-m-0" data-print-step="1">${isEn
      ? "Current passage ready to print (1–3 sheets) or full Bible by booklets."
      : "Pasaje actual listo para imprimir (1–3 hojas) o Biblia completa por cuadernillos."}</p>`;
    mountSlotView(fieldPdfsHost, { html: `${delgadoStepNote}${kitsDisclosureHtml}`, ownerId: "drawer_print:doses:field_pdfs", orderIndex: 2 });
    const portalSel = getEl("printPdfPortalSelect", targetDoc);
    if (portalSel && typeof portalSel.addEventListener === "function" && !portalSel._portalSelBound) {
      portalSel._portalSelBound = true;
      portalSel.addEventListener("change", () => { if (portalSel.value && targetDoc?.defaultView?.location) targetDoc.defaultView.location.href = portalSel.value; });
    }
  }

  const duplexPanel = getEl("duplexAssistantPanel", targetDoc);
  if (duplexPanel) {
    const slug = normalizeEditionSlug(effectiveEdition, {
      paperFormat: effectivePaper,
      columns: state.columns,
    });
    const foliation = computeFoliationLayout({
      mode: state.foliationMode || "saddle_stitch",
      paper: effectivePaper || "a4",
      pageCount: 16,
      dir: isRtlLocale(state.lang) ? "rtl" : "ltr",
    });
    const activeBlockNum = Number(state.activeBlockNumber) || liveBlock.blockNumber || 1;
    const activeMacroTanda =
      CANONICAL_16_MACRO_TANDAS[
      Math.max(1, Math.min(16, Number(state.activeMacroTandaNumber) || resolveMacroTandaForBlock(activeBlockNum).macroTandaNumber)) - 1
      ] || resolveMacroTandaForBlock(activeBlockNum);
    const multiSigHtml = renderMultiSignatureAndPocketRefugeHtml({
      totalPages: 160,
      activeBlockNumber: activeBlockNum,
      dir: isRtlLocale(state.lang) ? "rtl" : "ltr",
      uiLocale: state.uiLocale || "es",
    });
    const macroTandas16Html = renderCanonical16MacroTandasSelectorHtml({
      activeMacroTandaNumber: activeMacroTanda.macroTandaNumber,
      lang: state.effectiveCorpusLang || state.lang || "es",
      columns: state.columns || 2,
      fontPt: state.fontSizePt || 9.5,
      uiLocale: state.uiLocale || "es",
    });
    duplexPanel.innerHTML = renderDuplexAssistantCardHtml({
      slug,
      duplex: Boolean(state.duplex !== false),
      foliation,
      flipEdgeInfo,
      budgetSummary: budget.summaryText,
      multiSigHtml,
      macroTandas16Html,
      isEn,
    });

    const macroSel = getEl("macroTanda16Select", targetDoc);
    if (macroSel && typeof macroSel.addEventListener === "function" && !macroSel._macroSelBound) {
      macroSel._macroSelBound = true;
      macroSel.addEventListener("change", (e) => {
        const chosenMt = Math.max(1, Math.min(16, Number(e?.target?.value || macroSel.value) || 1));
        state.activeMacroTandaNumber = chosenMt;
        state.activeBlockNumber = (chosenMt - 1) * 5 + 1;
        state.generateFull66BookBible = false;
        hydratePrintDrawerPanels?.(targetDoc);
      });
    }
    const btnGenAll16 = getEl("btnGenerateAll16MacroTandas", targetDoc);
    if (btnGenAll16 && typeof btnGenAll16.addEventListener === "function" && !btnGenAll16._gen16Bound) {
      btnGenAll16._gen16Bound = true;
      btnGenAll16.addEventListener("click", async () => {
        state.fullBible16MacroTandasPlan = planSequential16MacroTandasGeneration({
          lang: state.effectiveCorpusLang || state.lang || "es",
          columns: state.columns || 2,
          fontPt: state.fontSizePt || 9.5,
          paper: effectivePaper || "a4",
          dir: isRtlLocale(state.lang) ? "rtl" : "ltr",
        });
        state.generateFull66BookBible = true;
        state.lastHydratedWorkerTandaKey = "";
        try {
          await hydratePrintDrawerPanels?.(targetDoc);
          const dose3Link = getEl("linkDose3FullBiblePdf", targetDoc);
          const dose3Href = state.dose3ObjectUrl || String(dose3Link?.getAttribute?.("href") || dose3Link?.href || "");
          if (dose3Link && dose3Href && !dose3Href.startsWith("#") && typeof dose3Link.click === "function") {
            dose3Link._directSynthesizedClick = true;
            try {
              dose3Link.click();
            } finally {
              dose3Link._directSynthesizedClick = false;
            }
          }
        } finally {
          state.generateFull66BookBible = false;
        }
      });
    }
    const blockSel = getEl("canonicalBlockSelect", targetDoc);
    if (blockSel && String(blockSel.value) !== String(activeBlockNum)) {
      blockSel.value = String(activeBlockNum);
    }
    if (blockSel && typeof blockSel.addEventListener === "function" && !blockSel._blockSelBound) {
      blockSel._blockSelBound = true;
      blockSel.addEventListener("change", (e) => {
        state.activeBlockNumber = Math.max(1, Math.min(80, Number(e?.target?.value || blockSel.value) || 1));
        state.generateFull66BookBible = false;
        hydratePrintDrawerPanels?.(targetDoc);
      });
    }
  }

  renderAndBindPhotocopyPanel({
    state,
    targetDoc,
    getEl,
  });

  const impHost = getEl("impositionBookletPreviewHost", targetDoc);
  if (impHost) {
    const scopeVal = String(getEl("doseScopeSelect", targetDoc)?.value || (state.selectedNaturalStagePreset ? `preset:${state.selectedNaturalStagePreset}` : state.activeDoseScope || "1"));
    const estPages = scopeVal === "1" ? 4 : scopeVal === "2" ? 16 : scopeVal === "preset:evangelios4" ? 80 : scopeVal === "preset:nt27" ? 280 : scopeVal === "preset:salmosProverbios" ? 120 : scopeVal === "3" ? 1200 : 16;
    impHost.innerHTML = renderImpositionAndLayoutPreviewHtml({
      mode: state.activePrintPreviewMode || "imposition", paper: effectivePaper || "a4", pageCount: estPages,
      columns: state.columns || 2, fontPt: state.fontSizePt || 9.5, orientation: state.orientation || "portrait",
      dir: isRtlLocale(state.lang) ? "rtl" : "ltr", uiLocale: state.uiLocale || "es",
    });
  }
  bindImpositionAndLayoutButtons({ state, targetDoc, getEl, computeSaddleStitchImpositionPlan, computeKindlePrintBudget, renderImpositionAndLayoutPreviewHtml });

  const effectiveLang = String(state.effectiveCorpusLang || state.lang || "es").trim() || "es";
  const activeBlockCode = `B${String(Math.max(1, Math.min(80, Number(state.activeBlockNumber) || liveBlock.blockNumber || 1))).padStart(2, "0")}`;
  if (!state.editionObjectUrls || typeof state.editionObjectUrls !== "object") {
    state.editionObjectUrls = {};
  }
  const editionScopeSig = `${effectiveLang}::${state.book || "GEN"}::${state.chapter || 1}::${activeBlockCode}`;
  if (state._editionObjectUrlsScope && state._editionObjectUrlsScope !== editionScopeSig) {
    for (const prevUrl of Object.values(state.editionObjectUrls)) {
      revokeObjectUrlSafe(prevUrl);
    }
    state.editionObjectUrls = {};
  }
  state._editionObjectUrlsScope = editionScopeSig;
}

export async function hydratePrintDrawerPanelsInDrawer(ctx = {}) {
  const { state, dataLayer, targetDoc, getEl } = ctx;
  renderPrintDrawerPanelsSyncInDrawer(ctx);
  if (!state.editorialProfilesLoaded && typeof dataLayer?.loadEditorialProfiles === "function") {
    state.editorialProfilesLoaded = true;
    try { const ep = await dataLayer.loadEditorialProfiles(); if (ep) { hydrateEditorialProfiles(ep); renderPrintDrawerPanelsSyncInDrawer(ctx); } } catch { /* Non-fatal */ }
  }
  if (!state.archiveFullEditions && typeof dataLayer?.loadArchiveFullEditions === "function") {
    try { const af = await dataLayer.loadArchiveFullEditions(); if (af) { state.archiveFullEditions = af; renderPrintDrawerPanelsSyncInDrawer(ctx); } } catch { /* Non-fatal */ }
  }
  if (state.activeWork === "evangelios") {
    if (!state.renderEvangeliosPrintSheetHtml) {
      try { state.renderEvangeliosPrintSheetHtml = (await import("./evangelios.js")).renderEvangeliosPrintSheetHtml; renderPrintDrawerPanelsSyncInDrawer(ctx); } catch { /* Non-fatal */ }
    }
    if (!state.evangeliosArchiveIndex && typeof dataLayer?.loadEvangeliosV2ArchiveIndex === "function") {
      try { const evAx = await dataLayer.loadEvangeliosV2ArchiveIndex(); if (evAx) { state.evangeliosArchiveIndex = evAx; renderPrintDrawerPanelsSyncInDrawer(ctx); } } catch { /* Non-fatal */ }
    }
  }

  const printFontLang = String(state.effectiveCorpusLang || state.lang || "es").trim() || "es";
  const printFontLangLc = printFontLang.toLowerCase();
  const offlineCatalogPacks = Array.isArray(state.hydratedPacks24) && state.hydratedPacks24.length > 0
    ? state.hydratedPacks24
    : (Array.isArray(state.offlinePacksCatalog?.packs) ? state.offlinePacksCatalog.packs : []);
  const activePackMeta = offlineCatalogPacks.find((p) => String(p?.lang || "").trim().toLowerCase() === printFontLangLc) || null;
  const packScript = String(state.script || state.activeCatalogEntry?.script || activePackMeta?.script || "").trim();
  const printFontFile = resolveFontFileForLangOrScript(printFontLang, packScript);
  if (
    state._activePrintTtfFontFile !== printFontFile ||
    !(state.activePrintTtfBytes instanceof Uint8Array)
  ) {
    if (state._activePrintTtfFontFile && state._activePrintTtfFontFile !== printFontFile) {
      state.activePrintTtfBytes = null;
      state._activePrintTtfFontFile = "";
    }
    if (typeof dataLayer?.loadBytes === "function") {
      try {
        const tier0AssetFile = resolveTier0AssetFontFilename(printFontFile);
        let ttf = tier0AssetFile ? await dataLayer.loadBytes(`assets/fonts/${tier0AssetFile}`) : null;
        if (!(ttf instanceof Uint8Array) || ttf.byteLength <= 64) {
          const zst = await dataLayer.loadBytes(`packs/fonts/${printFontFile}.zst`);
          if (zst instanceof Uint8Array && zst.byteLength > 16) {
            const playerWasm =
              dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") ||
              (typeof dataLayer?.loadWasmModule === "function"
                ? await dataLayer.loadWasmModule("ekovoz_player_wasm")
                : null);
            ttf = decodeRfc8878RawZstdFrameJs(zst, playerWasm);
          }
        }
        if (ttf instanceof Uint8Array && ttf.byteLength > 64) {
          state.activePrintTtfBytes = ttf;
          state._activePrintTtfFontFile = printFontFile;
        }
      } catch {
        // Non-fatal
      }
    }
  }
  if (!(state.typesetWorkerWasmBytes instanceof Uint8Array) && typeof dataLayer?.loadBytes === "function") {
    try {
      const wasmBuf = await dataLayer.loadBytes("mostrador/ekovoz_typeset_worker.wasm");
      if (wasmBuf instanceof Uint8Array && wasmBuf.byteLength > 8) {
        state.typesetWorkerWasmBytes = wasmBuf;
      }
    } catch {
      // Non-fatal
    }
  }

  const regimeNow = String(state.empiricalRegime || "R1").toUpperCase();
  if (
    !["R3", "R4", "R5"].includes(regimeNow) &&
    state.federationReachable === undefined &&
    typeof globalThis.fetch === "function" &&
    typeof globalThis.window !== "undefined"
  ) {
    const probed = await probeFederationShardReachabilityOnce({ doc: targetDoc });
    state.federationReachable = probed;
    if (probed === false) {
      syncDose2AndDose3LinksForActiveLang({ state, targetDoc, getEl });
      renderPrintDrawerPanelsSyncInDrawer(ctx);
    }
  }

  const effectiveLang = String(state.effectiveCorpusLang || state.lang || "es").trim() || "es";
  const dose3Plan = planDose3([], effectiveLang, state.edition || "01_lectura_general");
  const dose3LinkEl = getEl("linkDose3FullBiblePdf", targetDoc);
  if (dose3Plan && dose3LinkEl && typeof dose3LinkEl.setAttribute === "function") {
    dose3LinkEl.setAttribute("data-dose3-edition", String(dose3Plan.edition || state.edition || "01_lectura_general"));
  }
  const activeCols = Number(state.columns) || 2;
  const activeFontPt = Number(state.fontSizePt) || 9.5;
  const resolvedBlock = resolveCanonicalBlockCode(state.book, state.chapter, state.verse);
  const activeBlockNum = Number(state.activeBlockNumber) || resolvedBlock.blockNumber || 1;
  const activeBlockSpec = CANONICAL_80_BLOCKS_CATALOG[Math.max(0, Math.min(79, activeBlockNum - 1))];
  const activeMacroTanda =
    CANONICAL_16_MACRO_TANDAS[
    Math.max(1, Math.min(16, Number(state.activeMacroTandaNumber) || resolveMacroTandaForBlock(activeBlockNum).macroTandaNumber)) - 1
    ] || resolveMacroTandaForBlock(activeBlockNum);
  const full66Flag = state.generateFull66BookBible ? "FULL66" : `MT${activeMacroTanda.macroTandaNumber}`;
  const workerWrap = getEl("tandaWorkerProgressWrap", targetDoc);
  const workerBar = getEl("tandaWorkerProgress", targetDoc);
  const workerLabel = getEl("tandaWorkerProgressLabel", targetDoc);
  const activePrintSubtab = state.activeSubtabBySheet?.print || state.activeSubtabs?.print || "doses";
  if (activePrintSubtab !== "doses" || ctx.skipSpeculativeWorker === true) {
    workerWrap?.setAttribute?.("data-worker-active", "false");
    workerWrap?.setAttribute?.("hidden", "");
    workerBar?.removeAttribute?.("data-ergos-active-job");
    if (workerLabel) workerLabel.textContent = "";
  }
  const activePreset = String(state.selectedNaturalStagePreset || "").trim();
  const presetTag = activePreset && activePreset !== "biblia66" ? `PRESET_${activePreset}` : full66Flag;
  const explicitWorkerReq = Boolean(ctx.userRequestedPdfBuild || state.userRequestedPdfBuild || state.generateFull66BookBible);
  const allowWorkerHydrate = activePrintSubtab === "doses" && (explicitWorkerReq || (typeof globalThis.window === "undefined" && ctx.skipSpeculativeWorker !== true));
  const workerCacheKey = `${effectiveLang}:${state.book || "GEN"}:B${activeBlockNum}:${presetTag}:${state.activePrintProfileId || ""}:${activeCols}:${activeFontPt}:${state.paperFormat || "a4"}`;
  if (
    allowWorkerHydrate &&
    state.lastHydratedWorkerTandaKey !== workerCacheKey &&
    typeof dataLayer?.loadBookFromEkpackRange === "function"
  ) {
    state.lastHydratedWorkerTandaKey = workerCacheKey;
    try {
      const activeBook = String(state.book || "GEN").toUpperCase();
      const bookCache = new Map();
      const fetchBookEntries = async (bCode) => {
        const cleanB = String(bCode || "").toUpperCase();
        if (!cleanB) return [];
        if (bookCache.has(cleanB)) return bookCache.get(cleanB);
        const bRes = await dataLayer.loadBookFromEkpackRange(effectiveLang, cleanB);
        const flat = String(bRes?.status || "").toLowerCase() === "ready"
          ? flattenLoadedBookChapters(cleanB, bRes.data?.chapters)
          : [];
        bookCache.set(cleanB, flat);
        return flat;
      };

      const presetBooks = activePreset && activePreset !== "biblia66"
        ? resolveNaturalStagePresetBooks(activePreset)
        : null;
      const fullBookVerses = await fetchBookEntries(activeBook);
      const targetMacroPlans =
        state.generateFull66BookBible && Array.isArray(state.fullBible16MacroTandasPlan) && state.fullBible16MacroTandasPlan.length === 16
          ? state.fullBible16MacroTandasPlan
          : [activeMacroTanda];
      if (fullBookVerses.length > 0 || state.generateFull66BookBible || (presetBooks && presetBooks.length > 0)) {
        if (fullBookVerses.length > 0) state.fullBookVerses = fullBookVerses;

        const { dose2Payload, tandaVerses } = await collectBlockAndTandaVerses({
          activeBook,
          activeBlockSpec,
          activeBlockNumber: activeBlockNum,
          targetMacroPlans,
          presetBooks,
          fullBookVerses,
          fetchBookEntries,
          filterBookEntriesRange,
          resolveMacroTandaForBlock,
        });
        const compiledBookSet = new Set();
        for (const item of tandaVerses) {
          const bk = String(item?.ref || "").trim().split(/\s+/)[0].toUpperCase();
          if (bk) compiledBookSet.add(bk);
        }
        state._dose3CompiledBooksCount = compiledBookSet.size;
        state.bibleTandaVerses = tandaVerses;

        if (tandaVerses.length > 0 || dose2Payload.length > 0) {
          const skipDose2Redundant = Boolean(state.generateFull66BookBible || (presetBooks && presetBooks.length > 0));
          const dir = isRtlLocale(effectiveLang) ? "rtl" : "ltr";
          const activeEditionId = resolveNumericEditionId(state.activePrintProfileId);
          const activeRenderSpec = activeEditionId > 0
            ? buildEditionRenderSpecBytes16(activeEditionId, {
              columns: activeCols,
              fontTenthsPt: Math.round((Number(activeFontPt) || 9.5) * 10),
              paperCode: encodePaperFormatCode(state.paperFormat || "a4", state.orientation || "portrait"),
              outlineBookmarks: true,
              knuthPlassStrict: false,
            })
            : null;
          state.doseBuildStates = {
            ...(state.doseBuildStates || {}),
            dose2: skipDose2Redundant ? (state.doseBuildStates?.dose2 || "idle") : "building",
            dose3: "building",
          };
          syncDose2AndDose3LinksForActiveLang({ state, targetDoc, getEl });
          const specialSubstrate =
            /^(05_interlineal_estudio|06_bilingue_paralela|10_evangelio_14_pericopas)$|refugio_4_hojas|checklist_80_bloques/.test(
              String(state.activePrintProfileId || ""),
            )
              ? await resolveEditionSubstrateForProfile(state.activePrintProfileId, {
                state,
                dataLayer,
                curLang: effectiveLang,
                activeBook,
                activeChapter: Number(state.chapter) || 1,
                columns: activeCols,
                fontPt: activeFontPt,
                paper: state.paperFormat || "a4",
                orientation: state.orientation || "portrait",
                booklet4n: state.foliationMode === "saddle_stitch",
              })
              : null;
          await executeDose2And3WorkerDispatch({
            state,
            effectiveLang,
            script: packScript,
            activeBook,
            activeBlockSpec,
            activeMacroTanda,
            targetMacroPlans,
            dose2Payload: specialSubstrate?.verses?.length ? specialSubstrate.verses : dose2Payload,
            tandaVerses,
            bridgeVerses: specialSubstrate?.bridgeVerses || null,
            bridgeFontFile: specialSubstrate?.bridgeFontFile || "",
            tertiaryFontFile: specialSubstrate?.tertiaryFontFile || "",
            activeEditionId,
            activeRenderSpec,
            activeCols,
            activeFontPt,
            dir,
            skipDose2Redundant,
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
            hydratePrintDrawerPanels: ctx.hydratePrintDrawerPanels,
            ctx,
            targetDoc,
            getEl,
          });
          state.doseBuildStates = {
            ...(state.doseBuildStates || {}),
            dose2: state.dose2ObjectUrl ? "ready" : (state.doseBuildStates?.dose2 || "idle"),
            dose3: state.dose3ObjectUrl ? "ready" : (state.doseBuildStates?.dose3 || "idle"),
          };
        }
      }
    } catch {
      state.doseBuildStates = { ...(state.doseBuildStates || {}), dose2: "error", dose3: "error" };
      syncDose2AndDose3LinksForActiveLang({ state, targetDoc, getEl });
    } finally {
      if (workerLabel) workerLabel.textContent = "";
      workerBar?.removeAttribute?.("data-ergos-active-job");
      workerWrap?.setAttribute?.("data-worker-active", "false");
      workerWrap?.setAttribute?.("hidden", "");
      state.generateFull66BookBible = false;
      state.userRequestedPdfBuild = false;
    }
  } else {
    state.generateFull66BookBible = false;
  }
}

export function revokePrintObjectUrls(targetState) {
  if (!targetState || typeof targetState !== "object") return;
  const revokeIfBlob = (u) => {
    if (typeof u === "string" && u.startsWith("blob:")) {
      try { globalThis.URL?.revokeObjectURL?.(u); } catch { }
    }
  };
  for (const key of ["dose2ObjectUrl", "dose3ObjectUrl"]) {
    revokeIfBlob(targetState[key]);
    targetState[key] = "";
  }
  targetState._dose3Streamed16Of16 = false;
  for (const mapKey of ["editionObjectUrls"]) {
    const urlMap = targetState[mapKey];
    if (urlMap && typeof urlMap === "object") {
      Object.values(urlMap).forEach(revokeIfBlob);
      targetState[mapKey] = {};
    }
  }
  targetState.dose2WorkerPdfBytes = null;
  targetState.dose3WorkerPdfBytes = null;
  targetState.fullBookVerses = null;
  targetState.bibleTandaVerses = null;
  targetState.generateFull66BookBible = false;
  targetState.lastHydratedWorkerTandaKey = "";
}

// --- [drawer_hydrators.js] ---
// ============================================================================
// web/mostrador/drawer_hydrators.js — Fachada de Costura Limpia ∂(C)=0 para las 4 Gavetas Harel
// Decisiones D1-R41, D3-R41, D4-R41, D8-R41 · Delega a drawer_study.js, drawer_print.js, drawer_workshop.js, drawer_share.js
// ============================================================================

 export function normalizeRootNotesEntries(rootNotesRaw) { if (Array.isArray(rootNotesRaw)) return rootNotesRaw; if (rootNotesRaw && typeof rootNotesRaw === "object") { const inner = rootNotesRaw.notes || rootNotesRaw.roots || rootNotesRaw; return Object.entries(inner) .filter(([k, v]) => /^[HG]\d+/i.test(k) && v && typeof v === "object") .map(([k, v]) => ({ strong_id: k.toUpperCase(), ref: (Array.isArray(v.verse_refs) && v.verse_refs[0]) || v.ref || "GEN.1.1", surface_stp: v.surface_stp || v.lemma_stp || v.gloss_es || k, note: v.note || v.rationale_es || v.semantic_note || "", })); } return []; }    export { resolveRegionalPrintDefaults } from "./dosis.js";

export { buildOpenGraphSocialCardSvg1200x630, mountOfflineFontNoticeWithLocalImporter, HAREL_DOSIS_SUBTABS, hydrateShareAndAuditDrawerPanel } from "./drawer_share.js";
export {
  HAREL_STUDY_SUBTABS,
  bindLifeTrailsNavigation,
  hydrateBookNamesSourceBadge,
  hydrateLifeTrailsFromPericopesArtifact,
  hydrateWasmManifestStatus,
  mountCardHtmlIntoHost,
  resolvePrimaryStrongForVerse,
  hydrateStudyDrawerPanel,
  syncActiveStrongInStudyDrawer,
} from "./drawer_study.js";
export { applyStaticChromeTranslations } from "./i18n.js";
export {
  HAREL_WORKSHOP_SUBTABS,
  bindImproveFormControlsInDrawer,
  resolveOverlayEntryForOsis,
  resolveVerseWithOverlay,
  hydrateImproveDrawerPanel,
} from "./mejorar.js";
export {
  exportBundleAsFile,
  listPacksFromIndexedDb,
  loadPackFromIndexedDb,
} from "./offline_mesh.js";
export { runWorkerTandaJob } from "./tanda_print_worker.js";
