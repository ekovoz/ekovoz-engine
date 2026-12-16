import { escapeHtml, svgIcon } from "./bridge_and_chapter.js";
import { resolvePdfLandingHref } from "./data_layer_catalog.js";
import { BIBLE_CONSTANTS } from "./data_layer.js";
import {
  buildClassCStealthSpec,
  isStealthFilenameActive,
  resolveSafeDownloadFilename,
  hydrateEditorialProfiles,
  renderBranchAndTypologyInspectorHtml,
  renderMultiSignatureAndPocketRefugeHtml,
  resolveEditionGeometrySpec,
  resolvePrintEditionPdfAssetUrl,
  computeKindlePrintBudget,
  computeFoliationLayout,
  renderImpositionAndLayoutPreviewHtml,
  CANONICAL_16_MACRO_TANDAS,
  resolveMacroTandaForBlock,
  formatUnifiedDoseLinksCopy,
} from "./dosis_editions_catalog.js";
import {
  PRECOMPILED_PDF_LANGS,
  VERIFIED_TEXT_BIBLE_LANGS,
  FIELD_PDFS_REGISTRY,
  buildRelativePdfAssetUrl,
  CANONICAL_14_PLUS_2_EDITIONS_CATALOG,
  CANONICAL_9_TOML_PROFILES,
  CANONICAL_14_PRINT_PROFILES,
  CANONICAL_12_BRANCH_PROFILES,
  computeMultiSignatureImposition,
  CANONICAL_80_BLOCKS_CATALOG,
  POCKET_REFUGE_4_SHEETS_SPEC,
  CANONICAL_16_TYPOLOGY_PROFILES,
  resolveCanonicalBlockForPassage,
  resolveCanonicalBlockCode,
} from "./dosis_profiles_and_fonts.js";
import { renderPrintDrawerPanelsSyncInDrawer } from "./drawer_print.js";
import { summarizeOfflineFontsVaultCatalog, sha256HexBytes } from "./font_vault_codec.js";
import { decodeRfc8878RawZstdFrameJs } from "./ekpack_binary_codec.js";
import { detectScriptUax24Js } from "./evangelios_v2_core.js";
import { storeFontBytesInVault, loadFontBytesFromVault } from "./offline_mesh.js";
import { bindPagedMediaPrintButton, resolveUnifiedSauvolaState } from "./print_guide_and_imposition.js";
import { bindSurfaceActions, patchStoreState } from "./surface_contracts.js";
import { runWorkerTandaJob, typesetTandaWithCachedWasmSync } from "./tanda_print_worker.js";

// --- [dosis.js] ---
// web/mostrador/dosis.js — Dosificador de impresión y difusión en 3 escalas (SLICE-V2R-05, D1-A+, D4-A+).
//
//   Dosis 1 · «Hojas arriba y abajo del verso»: 1, 2 o 3 hojas físicas del PDF de bloque real.
//   Dosis 2 · Un bloque canónico (1 de 80) completo.
//   Dosis 3 · La Biblia completa (PDF con /Outlines).

 const CANONICAL_66_USFM = [ "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG", "ISA", "JER", "LAM", "EZK", "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL", "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV", ]; const USFM_BOOK_ALIAS_MAP = { EZE: "EZK", JOE: "JOL", NAH: "NAM", PHI: "PHP", SOL: "SNG", }; export { buildRelativePdfAssetUrl, CANONICAL_12_BRANCH_PROFILES, CANONICAL_14_PLUS_2_EDITIONS_CATALOG, CANONICAL_14_PRINT_PROFILES, CANONICAL_16_TYPOLOGY_PROFILES, CANONICAL_80_BLOCKS_CATALOG, CANONICAL_9_TOML_PROFILES, computeFoliationLayout, computeKindlePrintBudget, computeMultiSignatureImposition, FIELD_PDFS_REGISTRY, hydrateEditorialProfiles, POCKET_REFUGE_4_SHEETS_SPEC, PRECOMPILED_PDF_LANGS, renderBranchAndTypologyInspectorHtml, renderImpositionAndLayoutPreviewHtml, renderMultiSignatureAndPocketRefugeHtml, resolveCanonicalBlockCode, resolveCanonicalBlockForPassage, resolveEditionGeometrySpec, resolvePrecompiledDiskLang, resolvePrintEditionPdfAssetUrl, VERIFIED_TEXT_BIBLE_LANGS }; // @req[BIB-V2-19]
 const prefixCache = new WeakMap(); function prefixTable(catalogOrVerseCounts) { if (!catalogOrVerseCounts || typeof catalogOrVerseCounts !== "object") { return { table: new Map(), total: 0, bookOrder: [] }; } if (prefixCache.has(catalogOrVerseCounts)) return prefixCache.get(catalogOrVerseCounts); const verseCounts = catalogOrVerseCounts.verse_counts || catalogOrVerseCounts; let bookOrder; if (Array.isArray(catalogOrVerseCounts.book_order) && catalogOrVerseCounts.book_order.length > 0) { bookOrder = catalogOrVerseCounts.book_order; } else { const canonical66 = CANONICAL_66_USFM; const presentCanonical = canonical66.filter((b) => Object.prototype.hasOwnProperty.call(verseCounts, b), ); const extraKeys = Object.keys(verseCounts).filter((k) => !presentCanonical.includes(k)); bookOrder = [...presentCanonical, ...extraKeys]; } const table = new Map(); let running = 0; for (const book of bookOrder) { const starts = []; for (const count of verseCounts[book] || []) { starts.push(running); running += count; } starts.push(running); table.set(book, starts); } const value = { table, total: running, bookOrder }; prefixCache.set(catalogOrVerseCounts, value); return value; }
/** Ordinal canónico 1-based de (libro, capítulo, versículo), o `null` si no existe. */
export function ordinalOf(book, chapter, verse, catalog) { const starts = prefixTable(catalog).table.get(book); if (!starts) return null; const c = Number(chapter); const v = Number(verse); if (!Number.isInteger(c) || !Number.isInteger(v) || c < 1 || v < 1 || c >= starts.length) return null; const ordinal = starts[c - 1] + v; return ordinal > starts[c] ? null : ordinal; }
/** Referencia (libro, capítulo, versículo) de un ordinal canónico. */
export function refOfOrdinal(ordinal, catalog) { const { table, total, bookOrder } = prefixTable(catalog); if (!Number.isInteger(ordinal) || ordinal < 1 || ordinal > total) return null; for (const book of bookOrder) { const starts = table.get(book); if (ordinal > starts[starts.length - 1]) continue; for (let c = 1; c < starts.length; c++) { if (ordinal <= starts[c]) return { book, chapter: c, verse: ordinal - starts[c - 1] }; } } return null; } function lastIndexAtMost(sorted, value) { let lo = 0; let hi = sorted.length - 1; let found = -1; while (lo <= hi) { const mid = (lo + hi) >> 1; if (sorted[mid] <= value) { found = mid; lo = mid + 1; } else { hi = mid - 1; } } return found; }
/** * Página que muestra el ordinal: bloque cuyo primer ordinal es `<=` al pedido (el último que lo * cumple) y, dentro del bloque, la última página cuyo primer ordinal visible es `<=`. */
export function locateVersePage(pagesIndex, ordinal) { if (!pagesIndex || !Array.isArray(pagesIndex.blocks)) return null; const blocks = pagesIndex.blocks; const blockFirsts = blocks.map((b) => b.first_ordinal_per_page[0]); const bi = lastIndexAtMost(blockFirsts, ordinal); if (bi < 0) return null; const block = blocks[bi]; const pi = lastIndexAtMost(block.first_ordinal_per_page, ordinal); if (pi < 0) return null; const pageStartOrd = block.first_ordinal_per_page[pi] ?? ordinal; const pageStartRef = pagesIndex.catalog ? refOfOrdinal(pageStartOrd, pagesIndex.catalog) : null; return { blockIndex: bi, block, blockId: block.id, pageInBlock: pi + 1, pageCountInBlock: block.page_count, globalPage: block.page_start + pi, pageStartRef, }; }
/** * Páginas (1-based dentro del bloque) para `sheets` hojas físicas alrededor de `pageInBlock`. */
export function planDose1(arg1, arg2, arg3, arg4) { const opts = arg1 && typeof arg1 === "object" ? arg1 : { pageInBlock: arg1, sheets: arg2 ?? 1, duplex: arg3 ?? true, pageCount: arg4 ?? 12 }; const { pageInBlock, pageCount, sheets = 1, duplex = true } = opts; const k = Math.max(1, Math.min(3, Number(sheets) || 1)); const perSheet = duplex ? 2 : 1; const totalSheets = Math.ceil(pageCount / perSheet); const verseSheet = Math.floor((pageInBlock - 1) / perSheet); const wanted = Math.min(k, totalSheets); let start = verseSheet - Math.floor((wanted - 1) / 2); start = Math.max(0, Math.min(start, totalSheets - wanted)); const pages = []; for (let p = start * perSheet + 1; p <= Math.min((start + wanted) * perSheet, pageCount); p++) pages.push(p); return { pages, sheets: wanted, sheetCount: wanted, duplex }; }
/** Normaliza slugs de edición legados (ej. `"02_2col_pastoral"`) hacia `"2col-a4"` o `"2col-letter"`. */
export function normalizeEditionSlug(edition, fallbackPaper = "a4") { const raw = String(edition || "").trim().toLowerCase(); if (raw === "2col-letter" || raw === "1col-letter" || raw === "3col-letter") return raw; if (raw === "2col-a4" || raw === "1col-a4" || raw === "3col-a4") return raw; if (raw.includes("letter")) return "2col-letter"; if (raw.includes("a4")) return "2col-a4"; return fallbackPaper === "letter" ? "2col-letter" : "2col-a4"; }
/** Dosis 2: el bloque completo que contiene el versículo (síntesis soberana en `tanda_print_worker.js`). */
export function planDose2(locatedOrBlockId, lang = "es", edition = "2col-a4") { if (typeof locatedOrBlockId === "string") { const cleanLang = String(lang || "es").trim().toLowerCase() || "es"; const precompiledLang = resolvePrecompiledDiskLang(cleanLang); const defaultPaper = precompiledLang === "es" ? "letter" : "a4"; const editionSlug = normalizeEditionSlug(edition, defaultPaper); const digits = String(locatedOrBlockId).replace(/\D+/g, ""); const blockNum = Math.max(1, Math.min(80, Number(digits) || 1)); const padded = String(blockNum).padStart(2, "0"); const file = `mostrador/tanda_print_worker.js?lang=${encodeURIComponent(cleanLang)}&edition=${encodeURIComponent(editionSlug)}&block=B${padded}`; return { blockId: `BLK-0${padded}`, blockNumber: blockNum, lang: cleanLang, hasPrecompiledPdf: false, availabilityMode: "bimodal_client_print", edition: editionSlug, editionSlug, file, url: file, }; } const block = locatedOrBlockId.block || locatedOrBlockId; const relFile = buildRelativePdfAssetUrl(block.file); return { file: relFile, url: relFile, blockNumber: block.number, blockId: block.id, pageCount: block.page_count, bytes: block.bytes, }; } function encodePdfBytesToDataUri(bytes) { let binary = ""; const chunk = 8192; for (let i = 0; i < bytes.byteLength; i += chunk) { binary += String.fromCharCode(...bytes.subarray(i, Math.min(bytes.byteLength, i + chunk))); } const b64 = typeof globalThis.btoa === "function" ? globalThis.btoa(binary) : Buffer.from(bytes).toString("base64"); return `data:application/pdf;base64,${b64}`; }
/** * Determina si el perfil geométrico seleccionado (`1col`, `3col` o letra grande `>= 12pt`) requiere * síntesis viva real en `tanda_print_worker.js` en lugar de servir el PDF estático precompilado `2col` (`DEB-V2C-11`). */
export function requiresLiveGeometrySynthesis({ columns = 2, fontPt = 9.5, } = {}) { const cols = Number(columns) || 2; const pt = Number(fontPt) || 9.5; return cols !== 2 || pt >= 12.0; }
/** * Construye determinísticamente el índice de páginas de los `80` bloques canónicos sobre los `31,102` versículos * sin depender del directorio legado retirado `web/data/pages/` (`SLICE-V2C-07` / `DEB-V2C-12`). */
export function buildCanonical80BlocksPagesIndex(catalog, lang = "es", edition = "2col-letter") { const cleanLang = String(lang || "es").trim().toLowerCase() || "es"; const precompiledLang = resolvePrecompiledDiskLang(cleanLang) || "es"; const editionSlug = normalizeEditionSlug(edition, precompiledLang === "es" ? "letter" : "a4"); const { total, bookOrder } = prefixTable(catalog); const totalVerses = total || 31102; const verseCounts = catalog?.verse_counts || catalog || {}; let pageStart = 1; const blocks = CANONICAL_80_BLOCKS_CATALOG.map((blk, idx) => { const blockNum = idx + 1; const padded = String(blockNum).padStart(2, "0"); const startOrd = ordinalOf(blk.startBook, blk.startChapter, 1, catalog) || Math.floor((idx * totalVerses) / 80) + 1; const endBookChapters = verseCounts[blk.endBook] || []; const endChapIdx = Math.max(0, Math.min(endBookChapters.length - 1, (Number(blk.endChapter) || 1) - 1)); const endVerseCount = endBookChapters[endChapIdx] || 1; const endOrd = ordinalOf(blk.endBook || bookOrder?.[bookOrder.length - 1] || "REV", blk.endChapter || 1, endVerseCount, catalog) || Math.min(totalVerses, Math.floor(((idx + 1) * totalVerses) / 80)); const pageCount = Math.max(4, Number(blk.pagesCount) || 16); const span = Math.max(1, endOrd - startOrd + 1); const firstOrdinalPerPage = []; for (let p = 0; p < pageCount; p += 1) { const ord = Math.min(endOrd, startOrd + Math.floor((p * span) / pageCount)); firstOrdinalPerPage.push(ord); } const entry = { id: blk.blockId || `BLK-0${padded}`, number: blockNum, file: `mostrador/tanda_print_worker.js?lang=${encodeURIComponent(cleanLang)}&edition=${encodeURIComponent(editionSlug)}&block=B${padded}`, page_start: pageStart, page_count: pageCount, first_ordinal_per_page: firstOrdinalPerPage, }; pageStart += pageCount; return entry; }); if (blocks.length > 0) { blocks[0].first_ordinal_per_page[0] = 1; } for (let i = 1; i < blocks.length; i += 1) { if (blocks[i].first_ordinal_per_page[0] <= blocks[i - 1].first_ordinal_per_page[0]) { blocks[i].first_ordinal_per_page[0] = blocks[i - 1].first_ordinal_per_page[0] + 1; } } return { lang: precompiledLang, edition: editionSlug, total_pages: pageStart - 1, catalog, blocks, }; }
// Canon 16 Macro-Tandas movido a ./print_funnel_view.js (D4-HIG2 / SLICE-EKO-HIG2-05).
export function syncDose2AndDose3LinksForActiveLang({ state = {}, targetDoc = null, getEl = null, } = {}) { const resolveEl = typeof getEl === "function" ? (id) => getEl(id, targetDoc) : (id) => targetDoc?.getElementById?.(id) || null; const rawLang = String(state.effectiveCorpusLang || state.lang || "es").trim() || "es"; const lang = rawLang; const precompiledLang = lang === "es-1909" ? null : resolvePrecompiledDiskLang(lang); const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en"); const book = String(state.book || "GEN").toUpperCase(); const chapter = Number(state.chapter) || 1; const verse = Number(state.verse) || 1; const activeCols = Number(state.columns) || 2; const activeFontPt = Number(state.fontSizePt) || 9.5; const needsLiveGeom = (state.columns !== undefined || state.fontSizePt !== undefined) && requiresLiveGeometrySynthesis({ columns: activeCols, fontPt: activeFontPt }); const edition = normalizeEditionSlug( state.edition || "2col-a4", precompiledLang === "es" ? "letter" : "a4", ); const resolvedBlock = resolveCanonicalBlockCode(book, chapter, verse); const blockNum = Number(state.activeBlockNumber) || resolvedBlock.blockNumber || 1; const padded = String(Math.max(1, Math.min(BIBLE_CONSTANTS.CANONICAL_BLOCKS_COUNT, blockNum))).padStart(2, "0"); const blockCode = `B${padded}`; const activeMacroTanda = CANONICAL_16_MACRO_TANDAS[ Math.max(1, Math.min(16, Number(state.activeMacroTandaNumber) || resolveMacroTandaForBlock(blockNum).macroTandaNumber)) - 1 ] || resolveMacroTandaForBlock(blockNum); const linkDose2 = resolveEl("linkDose2BlockPdf"); const linkDose3 = resolveEl("linkDose3FullBiblePdf"); const effectiveFedReachable = state.federationReachable !== undefined ? state.federationReachable : getCachedFederationReachability(); if ( effectiveFedReachable === null && typeof globalThis.window !== "undefined" && typeof globalThis.fetch === "function" && !state._federationAutoProbeScheduled ) { state._federationAutoProbeScheduled = true; probeFederationShardReachabilityOnce({ doc: targetDoc }) .then((reachable) => { state.federationReachable = reachable; if (reachable === false) { syncDose2AndDose3LinksForActiveLang({ state, targetDoc, getEl }); } }) .catch(() => { }); } const chapterVersesMap = state.lastNavResult?.chapter?.verses || null; const dose2Verses = Array.isArray(state.fullBookVerses) && state.fullBookVerses.length > 0 ? state.fullBookVerses : chapterVersesMap; const dose3Verses = Array.isArray(state.bibleTandaVerses) && state.bibleTandaVerses.length > 0 ? state.bibleTandaVerses : dose2Verses; const bimodalDose2 = planBimodalClientPrint({ dose: 2, lang, book, chapter, verse, verses: Array.isArray(dose2Verses) ? dose2Verses : null, versesMap: !Array.isArray(dose2Verses) ? dose2Verses : null, columns: activeCols, fontPt: activeFontPt, paper: state.paperFormat || "a4", }); const bimodalDose3 = planBimodalClientPrint({ dose: 3, lang, book, chapter, verse, verses: Array.isArray(dose3Verses) ? dose3Verses : null, versesMap: !Array.isArray(dose3Verses) ? dose3Verses : null, columns: activeCols, fontPt: activeFontPt, paper: state.paperFormat || "a4", }); const dose2Bytes = state.dose2WorkerPdfBytes instanceof Uint8Array && state.dose2WorkerPdfBytes.byteLength > 0 ? state.dose2WorkerPdfBytes : bimodalDose2.pdfBytes; const dose3Bytes = state.dose3WorkerPdfBytes instanceof Uint8Array && state.dose3WorkerPdfBytes.byteLength > 0 ? state.dose3WorkerPdfBytes : bimodalDose3.pdfBytes; const dose2Href = state.dose2ObjectUrl || (dose2Bytes instanceof Uint8Array && dose2Bytes.byteLength > 0 ? encodePdfBytesToDataUri(dose2Bytes) : "#"); const dose3Href = state.dose3ObjectUrl || (dose3Bytes instanceof Uint8Array && dose3Bytes.byteLength > 0 ? encodePdfBytesToDataUri(dose3Bytes) : "#"); const dose2Planned = planDose2(blockCode, lang, edition); if (linkDose2) { const engine2 = state.dose2WorkerPdfBytes?.byteLength > 0 ? "wasm-local" : bimodalDose2?.pdfBytes?.byteLength > 0 ? "wasm-local" : dose2Href === "#" ? "wasm-local" : "precompiled"; const fsm2 = resolveDoseEngineActionLabel( engine2, state.doseBuildStates?.dose2 || (dose2Href !== "#" ? "ready" : "idle"), state.uiLocale || "es", ); linkDose2.href = dose2Href; linkDose2.setAttribute?.("href", dose2Href); linkDose2.setAttribute?.("download", `ekovoz-${lang}-${book.toLowerCase()}-${activeCols}col-${activeFontPt}pt.pdf`); linkDose2.setAttribute?.("data-dose-mode", fsm2.mode); linkDose2.setAttribute?.("data-dose-state", fsm2.state); linkDose2.setAttribute?.("data-pdf-engine", engine2); linkDose2.setAttribute?.("title", fsm2.label); linkDose2.setAttribute?.("data-tanda-scope", Array.isArray(state.fullBookVerses) ? "full-book" : "chapter-seed"); linkDose2.setAttribute?.("data-worker-url", bimodalDose2.workerUrl || dose2Planned.url); linkDose2.setAttribute?.("data-block-code", blockCode); linkDose2.setAttribute?.("data-columns", String(activeCols)); linkDose2.setAttribute?.("data-font-pt", String(activeFontPt)); linkDose2.setAttribute?.("data-lang", lang); const unifiedLabels = formatUnifiedDoseLinksCopy({ lang, book, activeMacroTanda, isFullBible16: false, uiLocale: state.uiLocale || "es", }); linkDose2.textContent = `${unifiedLabels.dose2Text} · ${fsm2.label}`; } if (linkDose3) { const isFullBible16 = Boolean(state._dose3Streamed16Of16); const engine3 = state.dose3WorkerPdfBytes?.byteLength > 0 ? "wasm-local" : bimodalDose3?.pdfBytes?.byteLength > 0 ? "wasm-local" : dose3Href === "#" ? "wasm-local" : "precompiled"; const fsm3 = resolveDoseEngineActionLabel( engine3, state.doseBuildStates?.dose3 || (dose3Href !== "#" ? "ready" : "idle"), state.uiLocale || "es", ); const dose3Scope = isFullBible16 ? "full-bible-16-tandas" : Array.isArray(state.bibleTandaVerses) ? "bible-tanda-50p" : "book-seed"; const dose3Download = isFullBible16 ? `ekovoz-${lang}-biblia-completa-${activeCols}col.pdf` : `ekovoz-${lang}-${activeMacroTanda.macroTandaId.toLowerCase()}-${activeCols}col.pdf`; linkDose3.href = dose3Href; linkDose3.setAttribute?.("href", dose3Href); linkDose3.setAttribute?.("download", dose3Download); linkDose3.setAttribute?.("data-dose-mode", fsm3.mode); linkDose3.setAttribute?.("data-dose-state", fsm3.state); linkDose3.setAttribute?.("data-pdf-engine", engine3); linkDose3.setAttribute?.("title", fsm3.label); linkDose3.setAttribute?.("data-tanda-scope", dose3Scope); linkDose3.setAttribute?.("data-macro-tanda", isFullBible16 ? "ALL-16" : activeMacroTanda.macroTandaId); linkDose3.setAttribute?.("data-worker-url", bimodalDose3.workerUrl); linkDose3.setAttribute?.("data-columns", String(activeCols)); linkDose3.setAttribute?.("data-font-pt", String(activeFontPt)); linkDose3.setAttribute?.("data-lang", lang); const unifiedLabels = formatUnifiedDoseLinksCopy({ lang, book, activeMacroTanda, isFullBible16, uiLocale: state.uiLocale || "es", }); linkDose3.textContent = `${unifiedLabels.dose3Text} · ${fsm3.label}`; } return { mode: "bimodal-tanda", lang, blockCode, macroTandaId: activeMacroTanda.macroTandaId, workerUrl: bimodalDose2.workerUrl, dose2Href, dose3Href, }; }
/** Devuelve las ediciones tipográficas canónicas + 2 PDFs de campo enriquecidas con `downloads_manifest.json` y perfiles TOML. */
export function listCatalogEditionsForLang(manifestOrLang, maybeLang = "es", options = {}) { const isFirstArgLang = typeof manifestOrLang === "string"; const resolvedLang = String(isFirstArgLang ? manifestOrLang : maybeLang || "es").trim().toLowerCase() || "es"; const resolvedOptions = isFirstArgLang && typeof maybeLang === "object" && maybeLang !== null ? maybeLang : isFirstArgLang && typeof maybeLang === "string" && arguments.length >= 2 ? { ...options, uiLocale: options?.uiLocale || maybeLang } : options || {}; const uiLocale = String(resolvedOptions?.uiLocale || resolvedOptions?.locale || "es").trim().toLowerCase(); const isEn = uiLocale.startsWith("en"); const list = isFirstArgLang ? [] : Array.isArray(manifestOrLang) ? manifestOrLang : (manifestOrLang && manifestOrLang.entries) || []; const precompiledLang = resolvePrecompiledDiskLang(resolvedLang); const defaultPaper = precompiledLang === "es" ? "letter" : "a4"; const fullMatch = precompiledLang ? list.find((e) => e && e.lang === precompiledLang && (e.kind === "full" || e.kind === "full_bible") && e.path) || list.find((e) => e && e.lang === precompiledLang && e.path) || null : null; const catalogSource = Array.isArray(resolvedOptions?.editorialProfiles?.canonical_9_plus_2_editions) && resolvedOptions.editorialProfiles.canonical_9_plus_2_editions.length >= 16 ? resolvedOptions.editorialProfiles.canonical_9_plus_2_editions : Array.isArray(manifestOrLang?.canonical_9_plus_2_editions) && manifestOrLang.canonical_9_plus_2_editions.length >= 16 ? manifestOrLang.canonical_9_plus_2_editions : CANONICAL_14_PLUS_2_EDITIONS_CATALOG; const baseCatalog = Array.isArray(catalogSource) ? catalogSource.filter(Boolean) : []; const tomlLookup = new Map( (CANONICAL_14_PRINT_PROFILES || []).map((p, idx) => [p.id, { ...p, index: idx }]) ); return baseCatalog.map((item, idx) => { const tomlMeta = tomlLookup.get(item.id) || (CANONICAL_14_PRINT_PROFILES && CANONICAL_14_PRINT_PROFILES[idx]) || {}; const localizedLabel = isEn && item.label_en ? item.label_en : item.label; if (item.kind === "field_pdf") { const regEntry = FIELD_PDFS_REGISTRY[item.editionSlug] || {}; const editionMode = item.editionSlug === "refugio_4_hojas" ? 1 : item.editionSlug === "checklist_80_bloques" ? 0 : 2; const isStaticEs = resolvedLang === "es"; const cleanFieldUrl = isStaticEs ? buildRelativePdfAssetUrl( regEntry.path || item.url || "obras/biblia/campo/refugio_4_hojas.pdf", ) : `mostrador/tanda_print_worker.js?lang=${encodeURIComponent(resolvedLang)}&edition=${encodeURIComponent(item.id)}&editionMode=${editionMode}`; const fieldBytes = Number(regEntry.bytes ?? item.bytes ?? 0); return { ...item, label: localizedLabel, profileId: item.id, profileUrl: cleanFieldUrl, lang: resolvedLang, editionMode, hasPrecompiledPdf: isStaticEs, requiresLiveWorkerSynthesis: true, availabilityMode: "bimodal_client_print", path: cleanFieldUrl, url: cleanFieldUrl, bytes: fieldBytes, }; } const resolvedCols = tomlMeta.columns || item.columns || 2; const resolvedFontPt = tomlMeta.fontPt || item.fontPt || 9.5; const requestedPaper = String(resolvedOptions?.paperFormat || resolvedOptions?.paper || "").trim().toLowerCase(); const baseTomlPaper = String(tomlMeta.paperSize || (defaultPaper === "letter" ? "Letter" : "A4")); const isAdaptableBase = /^(?:a4|letter)$/i.test(baseTomlPaper); const resolvedPaper = isAdaptableBase && (requestedPaper === "letter" || requestedPaper === "a4") ? requestedPaper === "letter" ? "Letter" : "A4" : baseTomlPaper; const impositionMode = tomlMeta.impositionMode || "single_sheet_20mm"; const fallbackUrl = resolvePrintEditionPdfAssetUrl( item.id, resolvedLang, resolvedPaper, "B01", null, ); const budgetPaper = resolvedPaper.includes("Letter") ? "Letter" : resolvedPaper.includes("A3") ? "A3" : resolvedPaper.includes("Folio") ? "Folio" : "A4"; const budget = computeKindlePrintBudget({ fontPt: resolvedFontPt, columns: resolvedCols, paper: budgetPaper, }); const requiresLiveWorkerSynthesis = true; const hasPrecompiledPdf = false; const availabilityMode = "bimodal_client_print"; const resolvedProfileUrl = `mostrador/tanda_print_worker.js?lang=${encodeURIComponent(resolvedLang)}&edition=${encodeURIComponent(item.id)}&cols=${resolvedCols}&font=${resolvedFontPt}pt&paper=${encodeURIComponent(resolvedPaper)}&mode=${encodeURIComponent(impositionMode)}`; return { ...item, label: localizedLabel, profileId: item.id, profileUrl: resolvedProfileUrl, tomlPath: tomlMeta.tomlPath || `obras/biblia/profiles/${item.id}.toml`, columns: resolvedCols, fontPt: resolvedFontPt, leadingRatio: tomlMeta.leadingRatio || 1.35, gutterMm: tomlMeta.gutterMm || 20.0, paperSize: resolvedPaper, impositionMode, cpl: budget.cpl, estimatedPages: budget.estimatedPages, summarySpec: `${resolvedCols} col · ${resolvedFontPt}pt · ${resolvedPaper} (~${budget.estimatedPages} ${isEn ? "pages" : "págs"})`, lang: resolvedLang, diskLang: precompiledLang || resolvedLang, hasPrecompiledPdf, requiresLiveWorkerSynthesis, supportsLivePdfSynthesis: true, availabilityMode, path: fallbackUrl, url: fallbackUrl, bytes: fullMatch?.bytes || 0, sha256: fullMatch?.sha256 || "", contrastRatio: item.id === "13_contraste_extremo_baja_vision" ? "AAA >= 7:1" : undefined, }; }); }
/** Devuelve las 16 ediciones completas (los 14 perfiles TOML `01..14` + 2 PDFs de campo). */
export function listAll14PrintEditionsForLang(manifestOrLang, maybeLang = "es", options = {}) { return listCatalogEditionsForLang(manifestOrLang, maybeLang, { ...options, includeAll14Profiles: true }); }
/** Dosis 3: entrada `full` del manifiesto para el idioma y la edición, si existe. */
export function planDose3(manifest, lang, edition) { const list = Array.isArray(manifest) ? manifest : (manifest && manifest.entries) || []; return ( list.find( (e) => (e.kind === "full" || e.kind === "full_bible") && e.lang === lang && (!edition || !e.edition || e.edition === edition) ) || null ); } const LETTER_TERRITORIES = new Set(["BZ", "CA", "CL", "CO", "CR", "GT", "MX", "NI", "PA", "PH", "PR", "SV", "US", "VE"]);
export function paperForRegion(regionIso2) { const clean = String(regionIso2 || "").trim().split(/[-_]/).pop().toUpperCase(); return LETTER_TERRITORIES.has(clean) ? "letter" : "a4"; }
export function chooseEdition(editions, paper) { const list = Array.isArray(editions) ? editions : []; return list.find((e) => e.endsWith(`-${paper}`)) || list[0] || null; }
export function resolveRegionalPrintDefaults( regionIso2 = "MX", langOrOptions = "es", editions = ["2col-a4", "2col-letter", "1col-a4", "1col-letter"], ) { const isObj = typeof langOrOptions === "object" && langOrOptions !== null && !Array.isArray(langOrOptions); const resolvedLang = String(isObj ? langOrOptions.lang || "es" : langOrOptions || "es").toLowerCase(); const resolvedEditions = isObj && Array.isArray(langOrOptions.editions) ? langOrOptions.editions : editions; const paper = paperForRegion(regionIso2); const edition = chooseEdition(resolvedEditions, paper) || `2col-${paper}`; return { regionIso2: String(regionIso2 || "MX").trim().split(/[-_]/).pop().toUpperCase() || "MX", lang: resolvedLang, paper, paperFormat: paper, edition, recommendedEdition: { slug: edition, paperFormat: paper }, }; }
export function effectiveThreatClassWeb(countryIso2 = "MX", langCode = "stp") { const c = String(countryIso2 || "").trim().toUpperCase().slice(0, 2); const l = String(langCode || "").trim().toLowerCase(); const classCCountries = new Set([ "AF", "KP", "SO", "YE", "ER", "LY", "PK", "IR", "SD", "IN", "NG", "SA", "MV", "ML", "SY", "DZ", "IQ", "MM", "CN", "VN", "LA", "TM", "UZ", "TJ", "QA", "OM", "MR", "BR", "BD", "BT", "MA", "EG", "TR", ]); const classCLangs = new Set([ "prs", "pus", "pbu", "pbt", "haz", "uzb", "tuk", "bal", "ko", "som", "ar", "arb", "tir", "tig", "urd", "ur", "pnb", "snd", "fas", "fa", "pes", "ckb", "kmr", "azb", "glk", "mzn", "hi", "hin", "ben", "bn", "mar", "tel", "tam", "guj", "kan", "ori", "pan", "hau", "ful", "fuv", "knc", "div", "bam", "taq", "tmh", "kab", "shi", "tzm", "ary", "arz", "mya", "shn", "kac", "kar", "zh", "cmn", "ug", "uig", "bo", "bod", "ii", "za", "vi", "vie", "lo", "lao", "tgk", "tur", "tr", "nep", "sin", "dzo", ]); if (classCCountries.has(c) || classCLangs.has(l)) return "CLASS_C_STEALTH"; const classBCountries = new Set(["KZ", "KG", "AZ", "JO", "TN", "AE", "BH", "KW", "ID", "MY", "LK", "NP"]); const classBLangs = new Set(["kaz", "kir", "aze", "ind", "id", "msa", "zsm", "jav", "sun", "min", "ace", "bug"]); if (classBCountries.has(c) || classBLangs.has(l)) return "CLASS_B_CAUTIOUS"; return "CLASS_A_OPEN"; }
export function stealthNeutralFilenameWeb(blockIdx = 1, ext = "pdf") { const idx = Math.max(1, Math.min(80, Number(blockIdx) || 1)); const cleanExt = String(ext || "pdf").replace(/^\./, "").toLowerCase(); const prefix = cleanExt === "html" ? "notas_estudio" : "apuntes_lectura"; return `${prefix}_${String(idx).padStart(2, "0")}.${cleanExt}`; }
export function doseFilename({ dose, lang, book, chapter, verse, blockNumber, edition, threatClass }) { if (threatClass === "CLASS_C_STEALTH") return stealthNeutralFilenameWeb(blockNumber || 1, "pdf"); if (dose === 1) return `ekovoz-${lang}-${book}-${chapter}-${verse}-${edition}.pdf`; if (dose === 2) return `ekovoz-${lang}-bloque-${String(blockNumber).padStart(2, "0")}-${edition}.pdf`; return `ekovoz-${lang}-biblia-${edition}.pdf`; }

/**
 * Resuelve etiqueta honesta según la FSM (`idle | building | ready | error`) sin acrónimos técnicos (`D2-HIG6`).
 */
function resolveDoseEngineActionLabel(engine = "wasm-local", doseState = "idle", uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  if (engine === "precompiled") {
    return {
      state: "ready",
      label: isEn ? "Precompiled PDF" : "PDF precompilado",
      mode: "bimodal-tanda",
    };
  }
  const cleanState = String(doseState || "idle").trim().toLowerCase();
  if (cleanState === "ready") {
    return {
      state: "ready",
      label: isEn ? "PDF ready (offline)" : "PDF listo (sin red)",
      mode: "bimodal-tanda",
    };
  }
  if (cleanState === "building") {
    return {
      state: "building",
      label: isEn ? "Building PDF…" : "Generando PDF…",
      mode: "wasm-building",
    };
  }
  if (cleanState === "error") {
    return {
      state: "error",
      label: isEn ? "Retry PDF" : "Reintentar PDF",
      mode: "wasm-on-demand",
    };
  }
  return {
    state: "idle",
    label: isEn ? "Instant offline PDF" : "Generar PDF al instante, sin red",
    mode: "wasm-on-demand",
  };
}

export function renderStaticPdfPortalsHtml(activeLang = "es", uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cur = String(activeLang || "es").trim().toLowerCase().replace(/[^a-z-]/g, "") || "es";
  const portals = ["ar", "arp", "bn", "bre", "cha", "de", "en", "es", "fa", "fr", "grc", "he", "hi", "id", "it", "ja", "ko", "pt", "ru", "stp", "sw", "tr", "ur", "zh-Hans"];
  const hit = portals.find((p) => p.toLowerCase() === cur) || "es";
  const links = portals.map((p) => `<a class="uls-chip" href="${resolvePdfLandingHref(p)}index.html">${p.toUpperCase()}</a>`).join(" ");
  return `<div class="ek-subcard"><a class="btn-modal-action" href="${resolvePdfLandingHref(hit)}index.html">${isEn ? `PDF Library (${hit.toUpperCase()})` : `Portada PDF (${hit.toUpperCase()})`}</a> <span class="ek-meta">${links}</span></div>`;
}

// --- [bimodal_tanda_print.js] ---
// @req[BIB-V2-19] Motor cliente de Impresora Bimodal (Carril A CSS Paged Media + Carril B Worker WASM <=50p)
// Purgado el emisor JS `/Identity-H` sin `/FontFile2` y conectado `new Worker("./tanda_print_worker.js")` (`SLICE-V2R-16`).

function resolvePrecompiledDiskLang(rawLang = "es") {
  const clean = String(rawLang || "").trim().toLowerCase();
  if (clean === "es") return "es";
  if (clean === "en" || clean === "stp" || clean === "he" || clean === "grc") return clean;
  return null;
}

function normalizeVerseEntriesForTanda({ book = "GEN", chapter = 1, verse = 1, text = "", verses = null, versesMap = null } = {}) {
  const source = verses || versesMap;
  if (Array.isArray(source) && source.length > 0) {
    return source.map((item, idx) =>
      typeof item === "string"
        ? { ref: `${book} ${chapter}:${idx + 1}`, text: item }
        : { ref: String(item?.ref || `${book} ${chapter}:${item?.verse || idx + 1}`), text: String(item?.text ?? "") }
    );
  }
  if (source && typeof source === "object") {
    const keys = Object.keys(source).sort((a, b) => (Number(a) || 0) - (Number(b) || 0));
    if (keys.length > 0) {
      return keys.map((k) => ({ ref: `${book} ${chapter}:${k}`, text: String(source[k] ?? "") }));
    }
  }
  const cleanText = String(text || "").trim();
  if (cleanText) {
    return [{ ref: `${book} ${chapter}:${verse}`, text: cleanText }];
  }
  return [{ ref: `${book} ${chapter}:${verse}`, text: `${book} ${chapter}:${verse}` }];
}

function escapePrintHtml(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

let cachedFederationReachable = null;
let inFlightFederationProbe = null;

function extractMetaFederationBase(doc = null) {
  const rootDoc = doc || (typeof globalThis.document !== "undefined" ? globalThis.document : null);
  if (!rootDoc) return "";
  if (typeof rootDoc.querySelector === "function") {
    const meta = rootDoc.querySelector('meta[name="ekovoz-federation-base"]');
    const content = meta?.getAttribute?.("content") ?? meta?.content ?? "";
    if (String(content).trim()) return String(content).trim();
  }
  return "";
}

/**
 * Resuelve determinísticamente la URL de un activo en un shard federado opcional (`packs-mirror`, etc.)
 * leyendo `globalThis.EKOVOZ_FEDERATION_BASE_URL` o `<meta name="ekovoz-federation-base">` (`D3-V2D`, `GAP-01`).
 */
export function resolveFederatedAssetUrl(shardName, subPath = "", doc = null, options = {}) {
  const cleanShard = String(shardName || "")
    .trim()
    .replace(/^(\.\/|\/)+/, "")
    .replace(/\/+$/, "");
  const cleanSub = String(subPath || "")
    .trim()
    .replace(/^(\.\/|\/)+/, "");
  const joinedRel = cleanShard && cleanSub ? `${cleanShard}/${cleanSub}` : cleanShard || cleanSub;

  const globalBase =
    typeof globalThis.EKOVOZ_FEDERATION_BASE_URL === "string"
      ? globalThis.EKOVOZ_FEDERATION_BASE_URL.trim()
      : "";
  const effectiveBase = (globalBase || extractMetaFederationBase(doc)).replace(/\/+$/, "");
  if (effectiveBase) {
    return `${effectiveBase}/${joinedRel}`;
  }
  return options.dotSlashPrefix ? `./${joinedRel}` : joinedRel;
}

/** Devuelve el veredicto memoizado de alcanzabilidad del shard opcional de federación (`true`, `false` o `null`). */
export function getCachedFederationReachability() {
  return cachedFederationReachable;
}

/**
 * Ejecuta como máximo `1` sonda `HEAD` por sesión con timeout estricto de `800 ms` (`RFC 8305` Happy Eyeballs)
 * cuando existe base de federación externa configurada, memoizando el resultado para no romper jamás el
 * *User Activation Gesture* en clics posteriores (`D3-V2D`, `ARB-EKOVOZ-88`).
 */
export async function probeFederationShardReachabilityOnce({
  doc = null,
  fetchImpl = null,
  timeoutMs = 800,
  forceRefresh = false,
} = {}) {
  if (!forceRefresh && cachedFederationReachable !== null) {
    return cachedFederationReachable;
  }
  if (!forceRefresh && inFlightFederationProbe) {
    return inFlightFederationProbe;
  }
  const effectiveFetch =
    typeof fetchImpl === "function"
      ? fetchImpl
      : typeof globalThis.fetch === "function"
        ? globalThis.fetch.bind(globalThis)
        : null;
  if (!effectiveFetch) {
    cachedFederationReachable = false;
    return false;
  }

  const hasExternalBase = Boolean(
    (typeof globalThis.EKOVOZ_FEDERATION_BASE_URL === "string" && globalThis.EKOVOZ_FEDERATION_BASE_URL.trim()) ||
    extractMetaFederationBase(doc),
  );
  const probeUrl = hasExternalBase
    ? resolveFederatedAssetUrl(
      "packs/fonts",
      "fonts_zst_manifest.json",
      doc,
      { dotSlashPrefix: true },
    )
    : resolveFederatedAssetUrl(
      "data",
      "fonts_zst_manifest.json",
      doc,
      { dotSlashPrefix: true },
    );
  const effectiveTimeout = Math.max(50, Math.min(5000, Number(timeoutMs) || 800));

  inFlightFederationProbe = (async () => {
    const controller = typeof AbortController === "function" ? new AbortController() : null;
    const timer = setTimeout(() => {
      try {
        controller?.abort();
      } catch {
        // Non-fatal
      }
    }, effectiveTimeout);
    try {
      const res = await effectiveFetch(probeUrl, {
        method: "HEAD",
        cache: "no-store",
        ...(controller ? { signal: controller.signal } : {}),
      });
      const ok = Boolean(res && (res.ok || res.status === 200 || res.status === 204 || res.status === 206));
      cachedFederationReachable = ok;
      return ok;
    } catch {
      cachedFederationReachable = false;
      return false;
    } finally {
      clearTimeout(timer);
      inFlightFederationProbe = null;
    }
  })();

  return inFlightFederationProbe;
}

/**
 * Resuelve en cascada Same-Origin la ruta de fuentes y síntesis tipográfica (`D1B+` + `D3-V2D`):
 * 1. Núcleo tipográfico Tier-0 offline empacado en `./assets/fonts/` (`CharisSIL-Regular.ttf`, `Cardo-Hebrew-Biblical.ttf`, `EBGaramond-Greek-Biblical.ttf`).
 * 2. Cierres locales en `./packs/fonts/<Font>.ttf.zst` almacenados en `ekovoz_vault_v2` IndexedDB.
 * 3. Síntesis viva en `tanda_print_worker.js` o `@media print` cuando offline o `web/` aislado.
 */
export function resolveSameOriginFontAndPdfCascade({
  lang = "es",
  script = "",
  edition = "2col-a4",
  blockId = "B01",
  doc = null,
} = {}) {
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  const fontFile = resolveFontFileForLangOrScript(cleanLang, script);
  const tier0OfflineUrl =
    fontFile === "CharisSIL-Regular.ttf"
      ? "./assets/fonts/CharisSIL-Regular.ttf"
      : fontFile === "Cardo-Regular.ttf" || fontFile === "NotoSansHebrew-Regular.ttf"
        ? "./assets/fonts/Cardo-Hebrew-Biblical.ttf"
        : fontFile === "EBGaramond-Regular.ttf"
          ? "./assets/fonts/EBGaramond-Greek-Biblical.ttf"
          : null;
  const sameOriginZstFontUrl = `./packs/fonts/${fontFile}.zst`;
  const precompiledLang = resolvePrecompiledDiskLang(cleanLang);
  const fedReachable = getCachedFederationReachability();
  return {
    lang: cleanLang,
    fontFile,
    fontZstUrl: sameOriginZstFontUrl,
    federationReachable: fedReachable,
    fontUrlsCascade: [tier0OfflineUrl || "./assets/fonts/CharisSIL-Regular.ttf"].filter(Boolean),
    boldFontUrlsCascade: ["./assets/fonts/CharisSIL-Bold-Subset.ttf"],
    bridgeFontUrl: "./assets/fonts/CharisSIL-Regular.ttf",
    precompiledBlockUrl: null,
    precompiledFullUrl: null,
    workerSynthesisFallback: "./mostrador/tanda_print_worker.js",
  };
}

/**
 * Construye una hoja completa `@media print` CSS Paged Media (Carril A de la Impresora Bimodal)
 * con `@font-face` Same-Origin (`./assets/fonts/` + `./packs/fonts/*.ttf.zst`) y el 100% de los versículos sin truncamiento.
 */
function bytesToBase64Print(u8) {
  if (!(u8 instanceof Uint8Array) || u8.byteLength === 0) return "";
  if (typeof Buffer !== "undefined") {
    return Buffer.from(u8.buffer, u8.byteOffset, u8.byteLength).toString("base64");
  }
  let bin = "";
  for (let i = 0; i < u8.byteLength; i += 0x8000) {
    bin += String.fromCharCode(...u8.subarray(i, i + 0x8000));
  }
  return typeof btoa === "function" ? btoa(bin) : "";
}

export function buildCssPagedMediaPrintHtml({
  lang = "es",
  book = "GEN",
  chapter = 1,
  verse = 1,
  text = "",
  verses = null,
  columns = 2,
  fontPt = 10.0,
  paper = "a4",
  duplex = true,
  dir = "ltr",
  vaultedFontBytes = null,
  vaultedFontBase64 = "",
} = {}) {
  const entries = normalizeVerseEntriesForTanda({ book, chapter, verse, text, verses });
  const cleanCols = Math.max(1, Math.min(3, Number(columns) || 2));
  const cleanPt = Math.max(7.5, Math.min(18.0, Number(fontPt) || 10.0));
  const cssPageSize = String(paper || "a4").toLowerCase().includes("letter") ? "letter" : "A4";
  const spineMm = duplex ? "16mm" : "20mm";
  const cascade = resolveSameOriginFontAndPdfCascade({ lang });
  const inlineB64 = String(vaultedFontBase64 || "").trim() || bytesToBase64Print(vaultedFontBytes);
  const cascadeUrls = inlineB64
    ? [`data:font/ttf;base64,${inlineB64}`, ...cascade.fontUrlsCascade]
    : cascade.fontUrlsCascade;
  const primaryFontSrc = cascadeUrls
    .map((u) => `url("${u.startsWith("data:") ? u : escapePrintHtml(u)}") format("truetype")`)
    .join(", ");
  const boldFontSrc = cascade.boldFontUrlsCascade
    .map((u) => `url("${escapePrintHtml(u)}") format("truetype")`)
    .join(", ");
  const primaryBoldFaceRule =
    cascade.fontFile === "CharisSIL-Regular.ttf"
      ? `\n@font-face { font-family: "EkovozPrimaryPrint"; font-weight: 700; font-style: normal; src: ${boldFontSrc}; font-display: swap; }`
      : "";
  const versesHtml = entries
    .map((e) => `<p class="v"><sup class="vn">${escapePrintHtml(e.ref.split(":").pop() || "")}</sup> ${escapePrintHtml(e.text)}</p>`)
    .join("\n");
  return `<!doctype html>
<html lang="${escapePrintHtml(lang)}" dir="${dir === "rtl" ? "rtl" : "ltr"}" data-sovereign-font="${escapePrintHtml(cascade.fontFile)}" data-vaulted-font-bridge="${inlineB64 ? "true" : "false"}">
<head>
<meta charset="utf-8">
<title>${escapePrintHtml(`${book} ${chapter} (${lang})`)}</title>
<style>
@font-face { font-family: "EkovozPrimaryPrint"; font-weight: 400; font-style: normal; src: ${primaryFontSrc}; font-display: swap; }${primaryBoldFaceRule}
@font-face { font-family: "Charis SIL"; font-weight: 400; font-style: normal; src: url("./assets/fonts/CharisSIL-Regular.ttf") format("truetype"); font-display: swap; }
@font-face { font-family: "Charis SIL"; font-weight: 700; font-style: normal; src: ${boldFontSrc}; font-display: swap; }
@font-face { font-family: "EkovozHebrewTier0"; src: url("./assets/fonts/Cardo-Hebrew-Biblical.ttf") format("truetype"); font-display: swap; }
@font-face { font-family: "EkovozGreekTier0"; src: url("./assets/fonts/EBGaramond-Greek-Biblical.ttf") format("truetype"); font-display: swap; }
@page { size: ${cssPageSize}; margin: 14mm 14mm 16mm ${spineMm}; }
@media print {
  body { margin: 0; font-family: "EkovozPrimaryPrint", "Charis SIL", "EkovozHebrewTier0", "EkovozGreekTier0", serif; font-size: ${cleanPt}pt; line-height: 1.34; color: #000; }
  h1 { margin: 0 0 0.45em 0; font-size: 1.18em; font-weight: 700; font-synthesis: none; }
  .chapter-cols { column-count: ${cleanCols}; column-gap: 6mm; orphans: 2; widows: 2; }
  .v { margin: 0 0 0.28em 0; text-align: justify; }
  .vn { font-size: 0.72em; font-weight: 700; font-synthesis: none; }
}
</style>
</head>
<body>
<header><h1>${escapePrintHtml(`${book} ${chapter} · ${lang.toUpperCase()}`)}</h1></header>
<main class="chapter-cols">
${versesHtml}
</main>
</body>
</html>`;
}

export function typesetTandaPdfBytes({
  tandaId = "TANDA-01",
  lang = "es",
  script = "",
  book = "GEN",
  chapter = 1,
  verse = 1,
  text = "",
  verses = null,
  versesMap = null,
  columns = 2,
  fontPt = 9.5,
  paper = "a4",
  paperFormat = "",
  orientation = "",
  dir = "ltr",
  booklet4n = false,
  maxPages = 0,
  editionMode = 0,
  wasmBytes = null,
  fontBytes = null,
  bridgeFontBytes = null,
  boldFontBytes = null,
} = {}) {
  const effectivePaper = paperFormat || paper || "a4";
  const entries = normalizeVerseEntriesForTanda({ book, chapter, verse, text, verses, versesMap });
  const headerLine = `=== ${tandaId} · ${String(lang).toUpperCase()} · ${book} ${chapter} ===`;
  const rawParagraphs = [headerLine, ...entries.map((e) => `${e.ref} ${e.text}`)];

  const wasmPdf = typesetTandaWithCachedWasmSync({
    lang,
    script,
    joinedText: rawParagraphs.join("\n"),
    editionMode,
    columns,
    paper: effectivePaper,
    orientation,
    dir,
    booklet4n,
    fontPt,
    maxPages: maxPages || 200,
    wasmBytes,
    fontBytes,
    bridgeFontBytes,
    boldFontBytes,
  });
  if (wasmPdf && wasmPdf.byteLength > 0) {
    return wasmPdf;
  }

  const err = new Error(
    `ERR_WASM_TYPESET_REQUIRED: OpenType/WASM StreamingPdfSession (wasmBytes + fontBytes) es obligatorio para PDF '${lang}' (${effectivePaper}); el fallback Type3 Hershey fue purgado (DEB-V2LB-04).`,
  );
  err.code = "ERR_WASM_TYPESET_REQUIRED";
  err.fallbackRecommendation = "css-paged-media";
  err.printHtml = buildCssPagedMediaPrintHtml({
    lang,
    book,
    chapter,
    verse,
    text,
    verses: entries,
    columns,
    fontPt,
    paper: effectivePaper,
    dir,
  });
  throw err;
}

/**
 * Despacha la composición de una Tanda Canónica (`Dosis 2` Libro o `Dosis 3` Biblia `<= 50p`) hacia un
 * `Web Worker` real (`new Worker(new URL("./tanda_print_worker.js", import.meta.url), { type: "module" })`)
 * en navegador, o ejecuta `runWorkerTandaJob` directamente en entornos sin API DOM `Worker`.
 */
export async function dispatchTandaWorkerJob(payload = {}, onProgressOrOpts = () => { }) {
  const isFn = typeof onProgressOrOpts === "function";
  const onProgress = isFn
    ? onProgressOrOpts
    : typeof onProgressOrOpts?.onProgress === "function"
      ? onProgressOrOpts.onProgress
      : () => { };
  const signal = (!isFn && onProgressOrOpts?.signal) || payload?.signal || null;
  const jobId =
    String(payload?.jobId || `tanda-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`);
  if (signal?.aborted) {
    const abortErr = new Error("Tanda PDF job cancelled");
    abortErr.name = "AbortError";
    throw abortErr;
  }
  const cleanPayload = { ...(payload || {}), jobId };
  delete cleanPayload.signal;

  if (typeof globalThis.Worker === "function" && typeof globalThis.window !== "undefined") {
    return new Promise((resolve, reject) => {
      const worker = new globalThis.Worker(new URL("./tanda_print_worker.js", import.meta.url), {
        type: "module",
      });
      let settled = false;
      const cleanup = () => {
        if (signal && typeof signal.removeEventListener === "function") {
          try {
            signal.removeEventListener("abort", onAbort);
          } catch {
            // Non-fatal
          }
        }
        try {
          worker.terminate();
        } catch {
          // Non-fatal
        }
      };
      const onAbort = () => {
        if (settled) return;
        settled = true;
        try {
          worker.postMessage({ type: "CANCEL_JOB", jobId });
        } catch {
          // Non-fatal
        }
        cleanup();
        const abortErr = new Error("Tanda PDF job cancelled");
        abortErr.name = "AbortError";
        reject(abortErr);
      };
      if (signal && typeof signal.addEventListener === "function") {
        signal.addEventListener("abort", onAbort, { once: true });
      }
      worker.addEventListener("message", (ev) => {
        if (settled) return;
        const msg = ev?.data || {};
        if (msg.type === "tanda-progress") {
          onProgress(msg);
        } else if (msg.type === "tanda-complete" || msg.type === "tanda-offline-font-notice") {
          settled = true;
          cleanup();
          resolve(msg);
        } else if (msg.type === "tanda-error") {
          settled = true;
          cleanup();
          const err = new Error(msg.error || "Worker tanda job failed");
          if (msg.aborted || msg.name === "AbortError") err.name = "AbortError";
          reject(err);
        }
      });
      worker.addEventListener("error", (err) => {
        if (settled) return;
        settled = true;
        cleanup();
        reject(err instanceof Error ? err : new Error(String(err?.message || "Worker error")));
      });
      const fedBase =
        typeof globalThis.EKOVOZ_FEDERATION_BASE_URL === "string" &&
          globalThis.EKOVOZ_FEDERATION_BASE_URL.trim()
          ? globalThis.EKOVOZ_FEDERATION_BASE_URL.trim()
          : extractMetaFederationBase();
      worker.postMessage({
        ...(fedBase ? { federationBaseUrl: fedBase } : {}),
        ...cleanPayload,
      });
    });
  }
  return runWorkerTandaJob({ ...cleanPayload, signal }, onProgress);
}

/**
 * Planificador Soberano de Impresora Bimodal en Cliente (`D8-A+`, `SLICE-V2R-16`):
 * - Carril A (`dose === 1`, `<= 12` págs): `@media print` CSS Paged Media + Tanda PDF `/FontFile2` WASM.
 * - Carril B (`dose === 2` Libro o `dose === 3` Tanda Biblia `<= 50` págs): composición vía `Web Worker` + `ekovoz_typeset_worker.wasm`.
 */
export function planBimodalClientPrint(opts = {}) {
  const {
    dose = 1,
    lang = "es",
    script = "",
    book = "GEN",
    chapter = 1,
    verse = 1,
    text = "",
    verses = null,
    versesMap = null,
    sheets = 1,
    duplex = true,
    columns = 2,
    fontPt = 9.5,
    paper = "a4",
    orientation = "",
    dir = "ltr",
    booklet4n = false,
    editionMode = 0,
    wasmBytes = null,
    fontBytes = null,
    bridgeFontBytes = null,
    boldFontBytes = null,
  } = opts;
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  const precompiledLang = resolvePrecompiledDiskLang(cleanLang);
  const entries = normalizeVerseEntriesForTanda({ book, chapter, verse, text, verses, versesMap });
  const emittedChars = entries.reduce((acc, e) => acc + e.text.length, 0);

  const tryWasmTypeset = (tandaId, maxPages) => {
    try {
      const bytes = typesetTandaPdfBytes({
        tandaId,
        lang: cleanLang,
        script,
        book,
        chapter,
        verse,
        verses: entries,
        columns,
        fontPt,
        paper,
        orientation,
        dir,
        booklet4n,
        maxPages,
        editionMode,
        wasmBytes,
        fontBytes,
        bridgeFontBytes,
        boldFontBytes,
      });
      return { pdfBytes: bytes, wasmRequired: false };
    } catch (err) {
      if (err && err.code === "ERR_WASM_TYPESET_REQUIRED") {
        return { pdfBytes: new Uint8Array(), wasmRequired: true };
      }
      throw err;
    }
  };

  if (Number(dose) === 1) {
    const maxPagesLaneA = Math.max(1, Math.min(6, (Number(sheets) || 1) * (duplex ? 2 : 1)));
    const printHtml = buildCssPagedMediaPrintHtml({
      lang: cleanLang,
      book,
      chapter,
      verse,
      text,
      verses: entries,
      columns,
      fontPt,
      paper,
      duplex,
      dir,
    });
    const { pdfBytes, wasmRequired } = tryWasmTypeset("DOSIS1-TANDA", maxPagesLaneA);
    return {
      lane: "A",
      mode: precompiledLang ? "lane_a_precompiled_or_css" : "lane_a_css_and_tanda",
      engineMode: precompiledLang ? "precompiled" : wasmRequired ? "browser-print" : "wasm-local",
      lang: cleanLang,
      hasPrecompiledPdf: Boolean(precompiledLang),
      truncated: false,
      verseCount: entries.length,
      emittedChars,
      maxPages: 12,
      printHtml,
      pdfBytes,
      wasmRequired,
      fallbackRecommendation: wasmRequired ? "css-paged-media" : null,
    };
  }

  const maxPagesPerTanda = 50;
  const { pdfBytes, wasmRequired } = tryWasmTypeset(`DOSIS${dose}-TANDA-01`, maxPagesPerTanda);
  return {
    lane: "B",
    mode: "lane_b_worker_tanda",
    engineMode: wasmRequired ? "wasm-local" : pdfBytes?.byteLength > 0 ? "wasm-local" : precompiledLang ? "precompiled" : "browser-print",
    workerUrl: "mostrador/tanda_print_worker.js",
    lang: cleanLang,
    hasPrecompiledPdf: Boolean(precompiledLang),
    truncated: false,
    verseCount: entries.length,
    emittedChars,
    maxPagesPerTanda,
    peakRamCeilingBytes: 14 * 1024 * 1024,
    pdfBytes,
    wasmRequired,
    fallbackRecommendation: wasmRequired ? "worker-wasm-async" : null,
  };
}

// --- [print_unified_options.js] ---
// ============================================================================
// web/mostrador/print_unified_options.js — Bloque unificado de Accesibilidad,
// Fotocopia legible (3ª generación) y Entrega Segura (Sigilo) (`SLICE-V3HIG-05`).
// ============================================================================

/**
 * Conecta modo privado (sigilo Clase-C) y botón de impresión directa desde navegador (`SLICE-V3HIG-05` + `SLICE-EKO-HIG10-07`).
 */
export function bindStealthAndPagedMediaControls({
  ctx,
  state,
  targetDoc,
  getEl,
  stealthBlkNum,
  buildCssPagedMediaPrintHtml,
  renderPrintDrawerPanelsSyncInDrawer,
} = {}) {
  const stealthActive = isStealthFilenameActive(state);
  const uiLocale = state?.uiLocale || "es";
  const isClassCRegion = Boolean(stealthActive && !state.stealthMode);
  const chkStealth = getEl("chkStealthPackMode", targetDoc);
  if (chkStealth) {
    chkStealth.checked = Boolean(stealthActive);
    chkStealth.setAttribute?.("data-action", "toggle-stealth-mode");
    chkStealth.setAttribute?.("data-stealth-first-class", "true");
    chkStealth.setAttribute?.("data-class-c-locked", isClassCRegion ? "true" : "false");
    chkStealth.closest?.("label.hig-toggle-row")?.setAttribute?.("data-ergos-fitts-min", "48");
    bindSurfaceActions(chkStealth, {
      "toggle-stealth-mode": (ev) => {
        const nextStealth = Boolean(ev?.target?.checked ?? chkStealth.checked);
        const classCActive = isStealthFilenameActive({ ...state, stealthMode: false, stealthClassCUnlocked: false });
        if (classCActive && !nextStealth) {
          const confirmFn = targetDoc?.defaultView?.confirm || globalThis?.confirm;
          const promptText = String(uiLocale).toLowerCase().startsWith("en")
            ? "Protective stealth naming is enabled automatically for this language/region. Disable discreet filenames?"
            : "El modo discreto se activa automáticamente por seguridad en esta lengua/región. ¿Deseas desactivar los nombres neutrales?";
          if (typeof confirmFn === "function" && !confirmFn(promptText)) {
            chkStealth.checked = true;
            return;
          }
          patchStoreState(ctx, { stealthMode: false, stealthClassCUnlocked: true }, "stealth");
        } else {
          patchStoreState(ctx, { stealthMode: nextStealth, stealthClassCUnlocked: false }, "stealth");
        }
        const effectiveNow = isStealthFilenameActive(ctx?.store?.getState?.() || state);
        targetDoc?.documentElement?.setAttribute?.("data-stealth-mode", effectiveNow ? "true" : "false");
        renderPrintDrawerPanelsSyncInDrawer?.(ctx);
      },
    }, { scope: "print-stealth", events: ["change"] });
  }
  const receiptHost = getEl("stealthClassCReceiptHost", targetDoc);
  if (receiptHost) {
    if (stealthActive) {
      const spec = buildClassCStealthSpec({ blockNumber: stealthBlkNum, uiLocale, kind: "dosis1" });
      const receipt = spec.verifyCleanReceipt(spec.sanitizePdfMeta());
      state.lastStealthClassCReceipt = receipt;
      receiptHost.hidden = false;
      receiptHost.removeAttribute?.("hidden");
      receiptHost.setAttribute?.("data-class-c-verified", String(receipt.verified));
      receiptHost.textContent = state.lastStealthClassCReceipt?.label || receipt.label;
    } else {
      state.lastStealthClassCReceipt = null;
      receiptHost.hidden = true;
      receiptHost.setAttribute?.("hidden", "");
      receiptHost.removeAttribute?.("data-class-c-verified");
      receiptHost.textContent = "";
    }
  }
  if (stealthActive) {
    for (const [lid, kind] of [
      ["linkDose2BlockPdf", "dosis2"],
      ["linkDose3FullBiblePdf", "dosis3"],
    ]) {
      const lEl = getEl(lid, targetDoc);
      if (lEl) {
        lEl.setAttribute?.("download", resolveSafeDownloadFilename(state, { kind, blockNumber: stealthBlkNum }));
        lEl.setAttribute?.("data-stealth-mode", "true");
      }
    }
  }
  bindPagedMediaPrintButton({
    state,
    targetDoc,
    getEl,
    buildCssPagedMediaPrintHtml,
    stealthBlkNum,
  });
  renderAndBindContextualTypographyAndFontsVault({
    state,
    targetDoc,
    getEl,
    summarizeOfflineFontsVaultCatalog,
    renderPrintDrawerPanelsSyncInDrawer: () => renderPrintDrawerPanelsSyncInDrawer?.(ctx),
  });
}

/**
 * Proyecta opciones tipográficas contextuales (`Furigana`/`Kinsoku` en japonés, `ZWSP` en tai/jemer/lao/birmano)
 * y el resumen in-situ de la bóveda offline de 34 fuentes `.ttf.zst` dentro de `2. Imprimir`.
 */
export function renderAndBindContextualTypographyAndFontsVault({
  state,
  targetDoc,
  getEl,
  summarizeOfflineFontsVaultCatalog,
  renderPrintDrawerPanelsSyncInDrawer,
} = {}) {
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanLang = String(state?.effectiveCorpusLang || state?.lang || "es").trim().toLowerCase();
  const isJpan = cleanLang === "ja" || cleanLang.startsWith("ja-");
  const isZwspScript = /^(th|lo|km|my)(?:-|$)/.test(cleanLang);

  const scriptHost = typeof getEl === "function" ? getEl("printScriptTypographyHost", targetDoc) : null;
  if (scriptHost) {
    if (isJpan || isZwspScript) {
      scriptHost.hidden = false;
      scriptHost.removeAttribute?.("hidden");
      const chips = [];
      if (isJpan) {
        chips.push(
          `<label class="hig-toggle-row"><input type="checkbox" id="chkScriptFurigana" class="hig-switch"${state?.printFurigana !== false ? " checked" : ""}><span>${isEn ? "Ruby Furigana annotations" : "Guía fonética Furigana (Ruby)"}</span></label>`,
          `<label class="hig-toggle-row"><input type="checkbox" id="chkScriptKinsoku" class="hig-switch"${state?.printKinsoku !== false ? " checked" : ""}><span>${isEn ? "Kinsoku line-break rules" : "Reglas de corte Kinsoku"}</span></label>`,
        );
      }
      if (isZwspScript) {
        chips.push(
          `<label class="hig-toggle-row"><input type="checkbox" id="chkScriptZwsp" class="hig-switch"${state?.printZwsp !== false ? " checked" : ""}><span>${isEn ? "Syllable ZWSP word breaks" : "Cortes de sílaba ZWSP sin espacios"}</span></label>`,
        );
      }
      scriptHost.innerHTML = `<div class="ek-row-wrap" data-script-typography="true">${chips.join("")}</div>`;
      const bindToggle = (id, key) => {
        const el = typeof getEl === "function" ? getEl(id, targetDoc) : null;
        if (el && typeof el.addEventListener === "function" && !el._boundScriptOpt) {
          el._boundScriptOpt = true;
          el.addEventListener("change", (ev) => {
            const val = Boolean(ev?.target?.checked);
            if (state) {
              if (key === "printFurigana") state.printFurigana = val;
              else if (key === "printKinsoku") state.printKinsoku = val;
              else if (key === "printZwsp") state.printZwsp = val;
            }
            renderPrintDrawerPanelsSyncInDrawer?.();
          });
        }
      };
      bindToggle("chkScriptFurigana", "printFurigana");
      bindToggle("chkScriptKinsoku", "printKinsoku");
      bindToggle("chkScriptZwsp", "printZwsp");
    } else {
      scriptHost.hidden = true;
      scriptHost.setAttribute?.("hidden", "");
      scriptHost.innerHTML = "";
    }
  }

  const vaultHost = typeof getEl === "function" ? getEl("printFontsVaultHost", targetDoc) : null;
  if (vaultHost && typeof summarizeOfflineFontsVaultCatalog === "function") {
    const summary = summarizeOfflineFontsVaultCatalog(state?.fontsZstManifest || { fonts: [] });
    const countFonts = summary.totalFonts > 0 ? summary.totalFonts : 34;
    vaultHost.setAttribute?.("data-fonts-vault-count", String(countFonts));
    vaultHost.innerHTML =
      `<div class="ek-row-between ek-card-muted ek-mt-xs">` +
      `<span class="ek-meta">${isEn ? `${countFonts} scripts ready for offline PDF` : `${countFonts} escrituras listas para impresión PDF`}</span>` +
      `<button type="button" id="btnPrintFontsOpenVault" class="uls-chip" data-open-vault-tab="offline">${svgIcon("offline", { size: 14 })} ${isEn ? "Offline Library" : "Biblioteca sin conexión"}</button>` +
      `</div>`;
    const vaultBtn = typeof getEl === "function" ? getEl("btnPrintFontsOpenVault", targetDoc) : null;
    if (vaultBtn && typeof vaultBtn.addEventListener === "function" && !vaultBtn._vaultLinkBound) {
      vaultBtn._vaultLinkBound = true;
      vaultBtn.addEventListener("click", () => {
        if (typeof ctx?.transitionSheet === "function") {
          ctx.transitionSheet("offline", targetDoc, { fromUser: true, mode: "open" });
        } else {
          getEl("btnOpenOfflineLibrarySheet", targetDoc)?.click?.();
        }
      });
    }
  }
}

export function renderUnified13Plus2SelectorHtml({
  state = {},
  activeProfileId = "02_2col_pastoral",
  archiveFullEditions = null,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const curId = String(activeProfileId || state?.activePrintProfileId || "02_2col_pastoral");
  const items = Array.isArray(CANONICAL_14_PLUS_2_EDITIONS_CATALOG)
    ? CANONICAL_14_PLUS_2_EDITIONS_CATALOG
    : [];
  const opts = items.map((ed) => {
    const sel = ed.id === curId ? " selected" : "";
    const title = isEn ? (ed.labelEn || ed.label || ed.id) : (ed.label || ed.id);
    return `<option value="${escapeHtml(ed.id)}"${sel}>${escapeHtml(title)}</option>`;
  }).join("");
  const isHighVisibility = curId.startsWith("13_") || curId.includes("baja_vision");
  return (
    `<div id="printUnified13Plus2Card" class="ek-stack-xs ek-mt-xs" data-print-catalog-unified="13+2">` +
    `<label class="ek-label-sm" for="printEdition13Plus2Select">${svgIcon("sliders", { size: 14 })} ${isEn ? "Edition style (Pastoral · Reading · Large print · Interlinear)" : "Estilo de edición (Pastoral · Lectura · Letra grande · Interlineal)"}</label>` +
    `<select id="printEdition13Plus2Select" class="ek-select-compact">${opts}</select>` +
    `<p id="printBrailleWebFallbackNote" class="ek-meta ek-m-0" data-braille-redirect="13_contraste_extremo_baja_vision" data-profile-id="13_baja_vision_18pt"${isHighVisibility ? "" : " hidden"}>` +
    `${isEn
      ? "High visibility: 18 pt large print and high contrast"
      : "Alta visibilidad: letra grande (18 pt) y alto contraste para imprimir"}</p>` +
    `</div>`
  );
}

export function mountUnified13Plus2ControlsInDrawer({
  state,
  targetDoc,
  getEl,
  hydratePrintDrawerPanels,
  onConfigChanged,
} = {}) {
  const host = typeof getEl === "function" ? getEl("printUnified13Plus2Host", targetDoc) : null;
  if (host) {
    host.innerHTML = renderUnified13Plus2SelectorHtml({
      state,
      activeProfileId: state?.activePrintProfileId || "02_2col_pastoral",
      archiveFullEditions: state?.archiveFullEditions || null,
      uiLocale: state?.uiLocale || "es",
    });
    const sel = getEl("printEdition13Plus2Select", targetDoc);
    if (sel && typeof sel.addEventListener === "function" && !sel._unified13Bound) {
      sel._unified13Bound = true;
      sel.addEventListener("change", async (e) => {
        const nextId = String(e?.target?.value || sel.value || "02_2col_pastoral");
        if (state) state.activePrintProfileId = nextId;
        await hydratePrintDrawerPanels?.(targetDoc);
        onConfigChanged?.();
      });
    }
  }
  const bannerEl = typeof getEl === "function" ? getEl("printActiveWorkBanner", targetDoc) : null;
  if (bannerEl && typeof bannerEl.addEventListener === "function" && !bannerEl._workPrintBound) {
    bannerEl._workPrintBound = true;
    bannerEl.addEventListener("click", (ev) => {
      const toggleBibleBtn = ev?.target?.closest?.("[data-work-print-toggle-bible]");
      if (toggleBibleBtn) {
        if (state) state.showBibleAnchorPrint = !state.showBibleAnchorPrint;
        const nextOpen = Boolean(state?.showBibleAnchorPrint);
        getEl("biblePrintEditionsSheet", targetDoc)?.setAttribute?.("data-show-bible-anchor", nextOpen ? "true" : "false");
        toggleBibleBtn.setAttribute?.("aria-expanded", nextOpen ? "true" : "false");
        return;
      }
      const pBtn = ev?.target?.closest?.("[data-work-print-paper]");
      if (pBtn) {
        const paper = pBtn.getAttribute?.("data-work-print-paper");
        if (paper === "letter" || paper === "a4") {
          if (state) state.paperFormat = paper;
          getEl(paper === "letter" ? "toggleCarta" : "toggleA4", targetDoc)?.click?.();
          onConfigChanged?.();
        }
        return;
      }
      const actBtn = ev?.target?.closest?.("[data-work-print-action]");
      const act = actBtn?.getAttribute?.("data-work-print-action");
      if (act === "felices-sheets") getEl("linkSheets", targetDoc)?.click?.();
      else if (act === "felices-booklet") getEl("linkBooklet", targetDoc)?.click?.();
      else if (act === "evangelios-1n" || act === "evangelios-4n") {
        const paper = state?.paperFormat === "letter" ? "letter" : "a4";
        const modeVal = `${act === "evangelios-4n" ? "4n" : "book"}-${paper}`;
        const evStage = getEl("evangeliosV2Host", targetDoc) || getEl("evangeliosSovereignSection", targetDoc);
        const modeBtn = evStage?.querySelector?.(`[data-eva-set="binding:${modeVal}"]`);
        if (modeBtn) modeBtn.click?.();
        else evStage?.querySelector?.('[data-eva-action="run-wasm-pdf"]')?.click?.();
      }
    });
  }
}

/**
 * Renderiza y conecta la simulación de fotocopia legible (hasta 3ª generación) (`SLICE-V3HIG-05`).
 */
export function renderAndBindPhotocopyPanel({
  state,
  targetDoc,
  getEl,
} = {}) {
  const unifiedSauvola = resolveUnifiedSauvolaState(state);
  const photocopyBadge = getEl("biblePhotocopySimBadge", targetDoc);
  if (!photocopyBadge) return;
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");
  photocopyBadge.textContent = isEn
    ? "Crisp print strokes preserved for photocopying"
    : "Trazo limpio legible para fotocopias y cuadernillos";
  photocopyBadge.setAttribute("data-euler-delta", "0");
  photocopyBadge.setAttribute("data-photocopy-gen", String(unifiedSauvola.genIndex));
}

// --- [tanda_font_loader.js] ---
// ============================================================================
// web/mostrador/tanda_font_loader.js — Cargador Tipográfico + FSM Harel
// Extraído de `tanda_print_worker.js` along Clean Seam LCOM4 (`D-H17-16` / `SLICE-H17A-10`).
// ============================================================================

export const FONT_HAREL_STATES = {
  IDLE: "IDLE",
  TIER0_CORE_CHECK: "TIER0_CORE_CHECK",
  PROBING_VAULT: "PROBING_VAULT",
  FETCHING_SAME_ORIGIN_ZST: "FETCHING_SAME_ORIGIN_ZST",
  READY_OPENTYPE: "READY_OPENTYPE",
  HARFBUZZ_READY: "HARFBUZZ_READY",
  OFFLINE_CSS_FALLBACK: "OFFLINE_CSS_FALLBACK",
};

export function createFontLoadingHarelFsm() {
  let state = FONT_HAREL_STATES.IDLE;
  const history = [state];
  return {
    get state() {
      return state;
    },
    get history() {
      return history.slice();
    },
    transition(nextState) {
      if (FONT_HAREL_STATES[nextState]) {
        state = FONT_HAREL_STATES[nextState];
        history.push(state);
      }
      return state;
    },
  };
}

export const FONT_FILE_BY_SCRIPT = {
  Arab: "NotoSansArabic-Regular.ttf",
  Aran: "NotoNastaliqUrdu-Regular.ttf",
  Syrc: "NotoSansSyriac-Regular.ttf",
  Hebr: "NotoSansHebrew-Regular.ttf",
  Grek: "Cardo-Regular.ttf",
  Cyrl: "CharisSIL-Regular.ttf",
  Deva: "NotoSansDevanagari-Regular.ttf",
  Beng: "NotoSansBengali-Regular.ttf",
  Guru: "NotoSansGurmukhi-Regular.ttf",
  Gujr: "NotoSansGujarati-Regular.ttf",
  Orya: "NotoSansOriya-Regular.ttf",
  Taml: "NotoSansTamil-Regular.ttf",
  Telu: "NotoSansTelugu-Regular.ttf",
  Knda: "NotoSansKannada-Regular.ttf",
  Mlym: "NotoSansMalayalam-Regular.ttf",
  Sinh: "NotoSansSinhala-Regular.ttf",
  Thaa: "NotoSansThaana-Regular.ttf",
  Tibt: "NotoSerifTibetan-Regular.ttf",
  Hans: "NotoSansSC-Regular.ttf",
  Hant: "NotoSansTC-Regular.ttf",
  Jpan: "NotoSansJP-Regular.ttf",
  Hang: "NotoSansKR-Regular.ttf",
  Kore: "NotoSansKR-Regular.ttf",
  Thai: "NotoSansThai-Regular.ttf",
  Laoo: "NotoSansLao-Regular.ttf",
  Khmr: "NotoSansKhmer-Regular.ttf",
  Mymr: "NotoSansMyanmar-Regular.ttf",
  Ethi: "NotoSansEthiopic-Regular.ttf",
  Tfng: "NotoSansTifinagh-Regular.ttf",
  Geor: "NotoSerifGeorgian-Regular.ttf",
  Armn: "NotoSerifArmenian-Regular.ttf",
  Latn: "CharisSIL-Regular.ttf",
};

let cachedWorkerWasmExports = null;
let cachedPlayerWasmExports = null;
const cachedFontBytes = new Map();
let cachedFontManifestPromise = null;

export function resetFontLoaderCachesForTest() {
  cachedWorkerWasmExports = null;
  cachedPlayerWasmExports = null;
  cachedFontBytes.clear();
  cachedFontManifestPromise = null;
}

export async function ensureFontManifestLoaded() {
  if (typeof fetch !== "function") return { map: {}, scriptFonts: null };
  if (!cachedFontManifestPromise) {
    cachedFontManifestPromise = (async () => {
      for (const rel of ["../data/fonts_zst_manifest.json", "../../data/fonts_zst_manifest.json"]) {
        try {
          const r = await fetch(new URL(rel, import.meta.url));
          if (r && r.ok) {
            const doc = await r.json();
            const map = {};
            for (const f of doc?.fonts || []) if (f?.file) map[f.file] = f;
            const scriptFonts = doc?.script_fonts && typeof doc.script_fonts === "object" ? doc.script_fonts : null;
            if (scriptFonts) Object.assign(FONT_FILE_BY_SCRIPT, scriptFonts);
            return { map, scriptFonts };
          }
        } catch { }
      }
      return { map: {}, scriptFonts: null };
    })();
  }
  return cachedFontManifestPromise;
}

export async function resolveFontManifestEntry(fontFile, overrideMap = null) {
  if (overrideMap && typeof overrideMap === "object" && overrideMap[fontFile]) return overrideMap[fontFile];
  const { map } = await ensureFontManifestLoaded();
  return map?.[fontFile] || null;
}

export function resolveScriptIso15924ForLang(lang = "es", explicitScript = "", sampleText = "") {
  const raw = String(lang || "es").trim().toLowerCase().replace(/_/g, "-");
  if (raw.includes("hant") || raw === "zh-tw" || raw === "zh-hk" || raw === "zh-mo") return "Hant";
  if (raw.includes("hans") || raw === "zh-cn" || raw === "zh-sg") return "Hans";
  const cleanScript = String(explicitScript || "").trim();
  if (cleanScript && FONT_FILE_BY_SCRIPT[cleanScript]) return cleanScript;
  if (sampleText && String(sampleText).trim().length > 0) {
    const detected = detectScriptUax24Js(sampleText);
    if (detected !== "Latn") return detected;
  }
  for (const subtag of raw.split("-")) {
    if (subtag.length === 4) {
      const titleCase = subtag[0].toUpperCase() + subtag.slice(1);
      if (FONT_FILE_BY_SCRIPT[titleCase]) return titleCase;
    }
  }
  if (raw === "grc" || raw.startsWith("grc-")) return "Grek";
  if (raw && typeof Intl !== "undefined" && typeof Intl.Locale === "function") {
    try {
      const cldr = new Intl.Locale(raw).maximize().script;
      if (cldr && FONT_FILE_BY_SCRIPT[cldr]) return cldr;
    } catch { }
  }
  return sampleText && String(sampleText).trim().length > 0 ? detectScriptUax24Js(sampleText) : "Latn";
}

export function resolveFontFileForLangOrScript(lang = "es", script = "") {
  const iso15924 = resolveScriptIso15924ForLang(lang, script);
  return FONT_FILE_BY_SCRIPT[iso15924] || "CharisSIL-Regular.ttf";
}

export async function ensureWorkerWasmExports(wasmUrlOverride = "", wasmBytesOverride = null) {
  if (wasmBytesOverride instanceof Uint8Array && wasmBytesOverride.byteLength > 8) {
    const instantiated = await WebAssembly.instantiate(wasmBytesOverride, {});
    cachedWorkerWasmExports = instantiated.instance.exports;
    return cachedWorkerWasmExports;
  }
  if (cachedWorkerWasmExports) return cachedWorkerWasmExports;
  if (typeof fetch === "function" && typeof WebAssembly === "object") {
    const targetUrl = wasmUrlOverride || new URL("./ekovoz_typeset_worker.wasm", import.meta.url);
    try {
      const res = await fetch(targetUrl);
      if (res && res.ok) {
        const bytes = await res.arrayBuffer();
        const instantiated = await WebAssembly.instantiate(bytes, {});
        cachedWorkerWasmExports = instantiated.instance.exports;
        return cachedWorkerWasmExports;
      }
    } catch {
      return null;
    }
  }
  return null;
}

async function ensurePlayerZstdWasmLoaded() {
  if (cachedPlayerWasmExports) return { exports: cachedPlayerWasmExports };
  if (typeof fetch === "function" && typeof WebAssembly === "object") {
    try {
      const res = await fetch(new URL("../wasm/ekovoz_player_wasm.wasm", import.meta.url));
      if (res && res.ok) {
        const bytes = await res.arrayBuffer();
        const instantiated = await WebAssembly.instantiate(bytes, {});
        const exports = instantiated.instance.exports;
        if (typeof exports.ekovoz_wasm_abi_version === "function" && exports.ekovoz_wasm_abi_version() < 25) {
          return null;
        }
        cachedPlayerWasmExports = exports;
        return { exports: cachedPlayerWasmExports };
      }
    } catch {
      return null;
    }
  }
  return null;
}

export function resolveTier0AssetFontFilename(fontFile) {
  if (fontFile === "CharisSIL-Regular.ttf") return "CharisSIL-Regular.ttf";
  if (fontFile === "CharisSIL-Bold-Subset.ttf") return "CharisSIL-Bold-Subset.ttf";
  if (
    fontFile === "Cardo-Regular.ttf" ||
    fontFile === "Cardo-Hebrew-Biblical.ttf" ||
    fontFile === "NotoSansHebrew-Regular.ttf"
  ) {
    return "Cardo-Hebrew-Biblical.ttf";
  }
  if (fontFile === "EBGaramond-Regular.ttf" || fontFile === "EBGaramond-Greek-Biblical.ttf") {
    return "EBGaramond-Greek-Biblical.ttf";
  }
  return null;
}

function tier0OfflineCandidateForFont(fontFile) {
  const assetName = resolveTier0AssetFontFilename(fontFile);
  return assetName ? new URL(`../assets/fonts/${assetName}`, import.meta.url) : null;
}

export function extractGlyphContoursWithWorkerWasm(
  fontBytes,
  codepoint,
  wasmBytesOverride = null,
) {
  if (!(fontBytes instanceof Uint8Array) || fontBytes.byteLength < 64) return null;
  if (!cachedWorkerWasmExports && wasmBytesOverride instanceof Uint8Array && wasmBytesOverride.byteLength > 8) {
    const mod = new WebAssembly.Module(wasmBytesOverride);
    cachedWorkerWasmExports = new WebAssembly.Instance(mod, {}).exports;
  }
  const wasmExports = cachedWorkerWasmExports;
  if (
    !wasmExports ||
    !wasmExports.memory ||
    typeof wasmExports.wasm_alloc !== "function" ||
    typeof wasmExports.wasm_free !== "function" ||
    typeof wasmExports.wasm_extract_glyph_contours_f32 !== "function"
  ) {
    return null;
  }
  const fLen = fontBytes.byteLength;
  const outCap = 32768;
  const fPtr = wasmExports.wasm_alloc(fLen) >>> 0;
  const outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
  if (!fPtr || !outPtr || outPtr < 4096) {
    if (fPtr) wasmExports.wasm_free(fPtr, fLen);
    if (outPtr) wasmExports.wasm_free(outPtr, outCap);
    return null;
  }
  try {
    new Uint8Array(wasmExports.memory.buffer, fPtr, fLen).set(fontBytes);
    const written = wasmExports.wasm_extract_glyph_contours_f32(
      fPtr,
      fLen,
      Number(codepoint) >>> 0,
      outPtr,
      outCap,
    );
    if (written < 32) return null;
    const raw = new Uint8Array(written);
    raw.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
    return raw;
  } finally {
    wasmExports.wasm_free(fPtr, fLen);
    wasmExports.wasm_free(outPtr, outCap);
  }
}

export function getOrInitWorkerWasmExportsSync(wasmBytes = null) {
  if (!cachedWorkerWasmExports && wasmBytes instanceof Uint8Array && wasmBytes.byteLength > 8) {
    const mod = new WebAssembly.Module(wasmBytes);
    cachedWorkerWasmExports = new WebAssembly.Instance(mod, {}).exports;
  }
  return cachedWorkerWasmExports;
}

export function getCachedFontBytes(fontFile) {
  return cachedFontBytes.get(fontFile) || null;
}

export function hasCachedFontBytes(fontFile) {
  return cachedFontBytes.has(fontFile);
}

export function cacheLoadedFontInRam(fontFile, rawTtfBytes) {
  if (cachedFontBytes.size >= 4 && !cachedFontBytes.has(fontFile)) {
    cachedFontBytes.delete(cachedFontBytes.keys().next().value);
  }
  cachedFontBytes.set(fontFile, rawTtfBytes);
  return rawTtfBytes;
}

export async function ensureFontBytesLoaded(
  fontFile,
  fontUrlOverride = "",
  fontBytesOverride = null,
  fsm = null,
  manifestEntry = null,
) {
  const expectedRawSha = String(manifestEntry?.rawSha256 || "").trim().toLowerCase();
  const expectedZstSha = String(manifestEntry?.zstSha256 || "").trim().toLowerCase();
  if (fontBytesOverride instanceof Uint8Array && fontBytesOverride.byteLength > 0) {
    if (expectedRawSha && (await sha256HexBytes(fontBytesOverride)) !== expectedRawSha) {
      throw new Error(`SHA-256 mismatch for font '${fontFile}'`);
    }
    if (fontBytesOverride.byteLength > 64) {
      fsm?.transition("READY_OPENTYPE");
      return cacheLoadedFontInRam(fontFile, fontBytesOverride);
    }
  }
  if (cachedFontBytes.has(fontFile)) {
    const cached = cachedFontBytes.get(fontFile);
    if (!expectedRawSha || (await sha256HexBytes(cached)) === expectedRawSha) {
      fsm?.transition("READY_OPENTYPE");
      return cached;
    }
    cachedFontBytes.delete(fontFile);
  }

  fsm?.transition("PROBING_VAULT");
  try {
    const vaulted = await loadFontBytesFromVault(fontFile, { expectedRawSha256: expectedRawSha });
    if (vaulted instanceof Uint8Array && vaulted.byteLength > 64) {
      fsm?.transition("READY_OPENTYPE");
      return cacheLoadedFontInRam(fontFile, vaulted);
    }
  } catch {
    // Vault unavailable in headless/mock environment
  }

  if (typeof fetch === "function") {
    fsm?.transition("FETCHING_SAME_ORIGIN_ZST");
    const tier0Name = resolveTier0AssetFontFilename(fontFile);
    const tier0 = tier0OfflineCandidateForFont(fontFile);
    const sameOriginZstUrl = new URL(`../packs/fonts/${fontFile}.zst`, import.meta.url);
    const rootPacksZstUrl = new URL(`../../packs/fonts/${fontFile}.zst`, import.meta.url);
    const localAssetsRawUrl = new URL(`../../assets/fonts/${fontFile}`, import.meta.url);
    const isExactTier0 = tier0 && tier0Name === fontFile;
    const candidates = fontUrlOverride
      ? [{ url: fontUrlOverride, isZst: String(fontUrlOverride).endsWith(".zst") }]
      : [
        isExactTier0 ? { url: tier0, isZst: false } : null,
        { url: sameOriginZstUrl, isZst: true },
        { url: rootPacksZstUrl, isZst: true },
        tier0 && !isExactTier0 ? { url: tier0, isZst: false, substitute: true } : null,
        { url: localAssetsRawUrl, isZst: false },
      ].filter(Boolean);

    for (const cand of candidates) {
      try {
        const res = await fetch(cand.url);
        if (res && res.ok) {
          let bytes = new Uint8Array(await res.arrayBuffer());
          const hasZstdMagic =
            bytes.byteLength >= 4 &&
            bytes[0] === 0x28 &&
            bytes[1] === 0xb5 &&
            bytes[2] === 0x2f &&
            bytes[3] === 0xfd;
          if ((cand.isZst || hasZstdMagic) && hasZstdMagic) {
            if (expectedZstSha && (await sha256HexBytes(bytes)) !== expectedZstSha) {
              continue;
            }
            const playerWasm = await ensurePlayerZstdWasmLoaded();
            bytes = decodeRfc8878RawZstdFrameJs(bytes, playerWasm);
          }
          if (bytes instanceof Uint8Array && bytes.byteLength > 64) {
            const actualRawSha = await sha256HexBytes(bytes);
            if (!cand.substitute && expectedRawSha && actualRawSha !== expectedRawSha) {
              continue;
            }
            const persistedSha = cand.substitute ? actualRawSha : (expectedRawSha || actualRawSha);
            storeFontBytesInVault(fontFile, bytes, {
              fontFile,
              rawSha256: persistedSha,
            }).catch(() => undefined);
            fsm?.transition("READY_OPENTYPE");
            return cacheLoadedFontInRam(fontFile, bytes);
          }
        }
      } catch {
        // Try next Same-Origin candidate
      }
    }
  }
  fsm?.transition("OFFLINE_CSS_FALLBACK");
  return null;
}

export { CANONICAL_16_MACRO_TANDAS, planSequential16MacroTandasGeneration, renderCanonical16MacroTandasSelectorHtml, resolveMacroTandaForBlock } from "./dosis_editions_catalog.js";
export { syncPrintDrawerControlsFromEditionProfile } from "./drawer_print.js";
