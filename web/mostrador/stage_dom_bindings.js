import {
  getActivePlateIndex,
  setActivePlateIndex,
  setPaperFormat,
  syncFelicesWithCorpusLang,
  syncI18nUiFromState,
} from "../i18n_ui.js";
import {
  APPEARANCE_FONT_BINDINGS,
  APPEARANCE_SCALE_BINDINGS,
  APPEARANCE_THEME_BINDINGS,
  ORTHO_PROFILE_BINDINGS,
  ROVING_TABLIST_SELECTORS,
  SISTER_WORK_TAB_BINDINGS,
} from "./boot.js";
import {
  HAREL_SHEET_MAP,
  LIFE_TRAILS_ANCHORS,
  escapeHtml,
  lookupWordTokenStrongEntry,
} from "./bridge_and_chapter.js";
import { bindBibleToyFirstInteractions, projectCrossWorkCoordinate } from "./chapter_viewport_and_bridge.js";
import { SEED_PACKS_FALLBACK_COUNT } from "./data_layer_catalog.js";
import { resolveLocalizedBookMeta } from "./data_layer_wasm_codecs.js";
import { resolvePrintStageDescriptorsForTier } from "./dosis_editions_catalog.js";
import { DEFAULT_PRINT_CONFIG } from "./dosis_profiles_and_fonts.js";
import { normalizeEditionSlug } from "./dosis.js";
import { syncActiveStrongInStudyDrawer, bindLifeTrailsNavigation } from "./drawer_study.js";
import {
  resolveEvangeliosRehydrateTarget,
  syncSisterWorksTabsDom,
  renderEvangeliosPrintSheetHtml,
  runEvangeliosWasmExport,
} from "./evangelios.js";
import { searchMultiBookConcordance } from "./mejorar_locks_pda.js";
import { ROSETTA_66_BOOKS, parseBiblicalCoordinateReference, searchSpotlightCorpus } from "./orthography_wfst.js";
import { bindCorpusPolyglotAndUiPreferences } from "./polyglot_picker_view.js";
import {
  resolvePublicOrPreviewWork,
  createNativeDialogController,
  setActiveWork,
  createDialogA11yManager,
} from "./state_store.js";
import {
  bindUnifiedHeaderSheetButtons,
  resolveWorkShellRoute,
  filterCorpusLanguageDrawerByWork,
  bindChromeAndPlaneEvents,
} from "./surface_compositor.js";
import { bindMobileDockAndOverlayGuard, bindSurfaceActions, attachRovingTabindex } from "./surface_contracts.js";
import { bindSupportContactDialog } from "./workshop_inbox_and_support.js";

// @ekovoz-spec[REQ-BIB-012 | D10-R45 (10A+) | stage_dom_bindings.js]
// web/mostrador/stage_dom_bindings.js — Costura Declarativa ∂_mut(C) = 0 de Listeners DOM del Escenario
// Extraído de web/mostrador.js (SLICE-186): brújula canónica, embudo 7,164 lenguas, selectores de libro/capítulo,
// píldoras de registro/ortografía, configuración de impresión/fotocopia y conmutación entre las 3 Obras Hermanas.
/**
 * Renderiza el paso actual de la Brújula dentro de `#bibleCoordinateCompassGrid`:
 * Paso 1 = grupo bíblico + libros del grupo (Cowan <= 8.50); Paso 2 = cuadrícula táctil de capítulos `1..N`.
 */
const COMPASS_BOOK_GROUPS = [
  { id: "pentateuch", start: 0, end: 5, es: "Pentateuco (5)", en: "Pentateuch (5)" },
  { id: "history", start: 5, end: 17, es: "Históricos (12)", en: "History (12)" },
  { id: "poetry", start: 17, end: 22, es: "Poéticos (5)", en: "Poetry (5)" },
  { id: "major_prophets", start: 22, end: 27, es: "Profetas Mayores (5)", en: "Major Prophets (5)" },
  { id: "minor_prophets", start: 27, end: 39, es: "Profetas Menores (12)", en: "Minor Prophets (12)" },
  { id: "gospels_acts", start: 39, end: 44, es: "Evangelios y Hechos (5)", en: "Gospels & Acts (5)" },
  { id: "paul_letters", start: 44, end: 57, es: "Cartas de Pablo (13)", en: "Paul's Letters (13)" },
  { id: "general_letters", start: 57, end: 65, es: "Cartas Generales (8)", en: "General Letters (8)" },
  { id: "revelation", start: 65, end: 66, es: "Apocalipsis (1)", en: "Revelation (1)" },
];

function resolveCompassBookGroupId(bookCode = "GEN") {
  const idx = ROSETTA_66_BOOKS.findIndex((b) => b.code === String(bookCode || "GEN").trim().toUpperCase());
  const pos = idx >= 0 ? idx : 0;
  return (COMPASS_BOOK_GROUPS.find((g) => pos >= g.start && pos < g.end) || COMPASS_BOOK_GROUPS[0]).id;
}

export function renderCompassBooksOrChaptersGridHtml({ state = {}, resolveLocalizedBookMeta = null } = {}) {
  const isEn = String(state.uiLocale || state.lang || "es").trim().toLowerCase().startsWith("en");
  const selectedCode = state.compassSelectedBook ? String(state.compassSelectedBook).trim().toUpperCase() : "";
  const bookMeta = selectedCode ? ROSETTA_66_BOOKS.find((b) => b.code === selectedCode) : null;
  if (bookMeta) {
    const locMeta = typeof resolveLocalizedBookMeta === "function" ? resolveLocalizedBookMeta(state.localizedBookNames, bookMeta.code, bookMeta) : null;
    const bookTitle = locMeta?.name || (String(state.lang || "es").startsWith("es") ? bookMeta.es || bookMeta.en : bookMeta.en);
    const maxCh = Math.max(1, Number(locMeta?.chapters || bookMeta.chapters) || 1);
    const hdr =
      `<div class="ek-span-full ek-row-wrap">` +
      `<button type="button" id="btnCompassBackToBooks" class="uls-chip" data-compass-back="books">← ${isEn ? "66 Books" : "66 Libros"}</button>` +
      `<strong>${escapeHtml(bookTitle)} <span class="ek-meta">(${maxCh} ${isEn ? "ch." : "cap."})</span></strong>` +
      `</div>`;
    const chCells = [];
    for (let c = 1; c <= maxCh; c += 1) {
      const active = bookMeta.code === state.book && c === Number(state.chapter) ? ' aria-current="true"' : "";
      chCells.push(
        `<button type="button" class="uls-chip compass-book-cell compass-chapter-cell" data-compass-chapter="${c}" data-compass-book-target="${escapeHtml(bookMeta.code)}"${active}><strong>${c}</strong></button>`,
      );
    }
    return `${hdr}${chCells.join("")}`;
  }
  const activeGroupId = String(state.compassSelectedGroup || "").trim() || resolveCompassBookGroupId(state.book || "GEN");
  const activeGroup = COMPASS_BOOK_GROUPS.find((g) => g.id === activeGroupId) || COMPASS_BOOK_GROUPS[0];
  const groupOptsHtml = COMPASS_BOOK_GROUPS
    .map((g) => `<option value="${g.id}"${g.id === activeGroup.id ? " selected" : ""}>${escapeHtml(isEn ? g.en : g.es)}</option>`)
    .join("");
  const selectorBar =
    `<div class="ek-span-full ek-row-wrap ek-mb-xs">` +
    `<label class="ek-meta" for="compassBookGroupSelect">${isEn ? "Section:" : "Sección:"} ` +
    `<select id="compassBookGroupSelect" class="ek-select-compact" aria-label="${isEn ? "Biblical section" : "Sección bíblica"}">${groupOptsHtml}</select></label>` +
    `</div>`;
  const cells = ROSETTA_66_BOOKS.slice(activeGroup.start, activeGroup.end)
    .map((b) => {
      const active = b.code === state.book ? ' aria-current="true"' : "";
      const locMeta = typeof resolveLocalizedBookMeta === "function" ? resolveLocalizedBookMeta(state.localizedBookNames, b.code, b) : null;
      const title = locMeta?.name || (String(state.lang || "es").startsWith("es") ? b.es || b.en : b.en);
      const nsmSub = locMeta?.nsmSubtitle || "";
      return `<button type="button" class="uls-chip compass-book-cell" data-compass-book="${escapeHtml(b.code)}" data-chapters="${b.chapters}" data-nsm-subtitle="${escapeHtml(nsmSub)}" title="${escapeHtml(nsmSub ? `${title} — ${nsmSub}` : title)}"${active}><span class="compass-book-name">${escapeHtml(title)}</span></button>`;
    })
    .join("");
  return `${selectorBar}${cells}`;
}
/**
 * Conecta los listeners declarativos del escenario principal sobre `targetDoc` con contexto inyectado.
 */
export function bindStageDomEvents(ctx = {}) {
  const {
    state,
    store,
    dataLayer,
    targetDoc,
    getEl,
    navigate,
    selectVerse,
    dispenseDose1,
    setUiLocale,
    updateDoseLinks,
    hydrateCompassGrid,
    hydrateBookAndChapterSelectors,
    syncOrthographyPillsVisibility,
    renderViewportFromState,
    renderPrintDrawerPanelsSync,
    updateCompassTriggerDom,
    syncLifeTrailsActiveState,
    syncUrlFromState,
    buildDrawerHydratorContext,
    hydrateStudyDrawer,
    hydrateImproveDrawer,
    hydratePrintDrawerPanels,
    hydrateShareAndAuditDrawer,
    transitionSheet,
    hydrateEvangeliosSection,
  } = ctx;
  if (!targetDoc || !state || typeof getEl !== "function") return null;
  const stickyJumpBtn = getEl("btnStickyJumpToCanvas", targetDoc);
  if (stickyJumpBtn && typeof stickyJumpBtn.addEventListener === "function") {
    stickyJumpBtn.setAttribute?.("data-action", "jump-to-canvas");
    bindSurfaceActions(stickyJumpBtn, { "jump-to-canvas": () => getEl("bibleVerseViewport", targetDoc)?.scrollIntoView?.({ behavior: "smooth", block: "start" }) }, { scope: "sticky-jump", events: ["click"] });
  }
  const cTabs = [["btnCompassTabBooks", "books", "compassPanelBooks"], ["btnCompassTabConcordance", "concordance", "compassPanelConcordance"], ["btnCompassTabTrails", "trails", "compassPanelTrails"]];
  const switchCompassTab = (tabName) => {
    state.activeCompassTab = tabName === "trails" ? "trails" : tabName === "concordance" ? "concordance" : "books";
    const mode = state.activeCompassTab;
    if (mode === "books") {
      state.compassSelectedBook = null;
      if (typeof hydrateCompassGrid === "function") hydrateCompassGrid(targetDoc);
    }
    for (const [bId, key, pId] of cTabs) {
      getEl(bId, targetDoc)?.setAttribute?.("aria-selected", mode === key ? "true" : "false");
      const p = getEl(pId, targetDoc);
      if (p) p.hidden = mode !== key;
    }
    const rInp = getEl("mostradorRefInput", targetDoc);
    const searchRow = rInp?.closest?.(".compass-search-row") || getEl("btnGoReference", targetDoc)?.parentNode;
    if (searchRow && "hidden" in searchRow) {
      searchRow.hidden = mode === "trails";
    }
    if (rInp) {
      const isEn = String(state.uiLocale || "es").toLowerCase().startsWith("en");
      rInp.hidden = mode === "trails";
      rInp.placeholder = mode === "concordance" ? (isEn ? "Word or phrase…" : "Palabra o frase…") : (isEn ? "Ref (Jn 3:16) or book" : "Cita (Jn 3:16) o libro");
    }
  };
  const tskAccEl = getEl("studyTskFormulaicAccordion", targetDoc);
  if (tskAccEl && typeof tskAccEl.addEventListener === "function") tskAccEl.addEventListener("toggle", () => { if (tskAccEl.open) tskAccEl.scrollIntoView?.({ behavior: "smooth", block: "nearest" }); });
  const pericopesRibbonEl = getEl("bibleChapterPericopesRibbon", targetDoc);
  if (pericopesRibbonEl && typeof pericopesRibbonEl.addEventListener === "function" && !pericopesRibbonEl._expandBound) {
    pericopesRibbonEl._expandBound = true;
    pericopesRibbonEl.addEventListener("click", (ev) => {
      const toggleBtn = ev?.target?.closest?.(".pericope-ribbon-toggle");
      if (toggleBtn) {
        const nextOpen = pericopesRibbonEl.getAttribute?.("data-expanded") !== "true";
        pericopesRibbonEl.setAttribute?.("data-expanded", nextOpen ? "true" : "false");
        toggleBtn.setAttribute?.("aria-expanded", nextOpen ? "true" : "false");
        return;
      }
      if (ev?.target?.closest?.("button")) {
        pericopesRibbonEl.setAttribute?.("data-expanded", pericopesRibbonEl.getAttribute?.("data-expanded") === "true" ? "false" : "true");
      }
    });
  }
  for (const [bId, key] of cTabs) {
    const b = getEl(bId, targetDoc);
    if (b) { b.setAttribute?.("data-action", `compass-tab-${key}`); bindSurfaceActions(b, { [`compass-tab-${key}`]: () => switchCompassTab(key) }, { scope: `compass-${key}`, events: ["click"] }); }
  }
  if (targetDoc && typeof targetDoc.addEventListener === "function" && !targetDoc._r8JumpDelegationBound) {
    targetDoc._r8JumpDelegationBound = true;
    targetDoc.addEventListener("click", (ev) => {
      const btn = ev?.target?.closest ? ev.target.closest("[data-jump-target]") : ev?.target?.getAttribute?.("data-jump-target") ? ev.target : null;
      const el = btn?.getAttribute?.("data-jump-target") ? getEl(btn.getAttribute("data-jump-target"), targetDoc) : null;
      if (el) { if (el.hidden) el.hidden = false; el.scrollIntoView?.({ behavior: "smooth", block: "start" }); }
    });
  }
  const bookSelect = getEl("bibleSelectBook", targetDoc);
  if (bookSelect && typeof bookSelect.addEventListener === "function") {
    bookSelect.addEventListener("change", async (e) => {
      const nextBook = e?.target?.value || bookSelect.value || "GEN";
      state.book = String(nextBook).toUpperCase();
      state.chapter = 1;
      state.verse = 1;
      hydrateBookAndChapterSelectors(targetDoc);
      await navigate({ book: state.book, chapter: 1, verse: 1 }, targetDoc);
    });
  }
  const chapSelect = getEl("bibleSelectChapter", targetDoc);
  if (chapSelect && typeof chapSelect.addEventListener === "function") {
    chapSelect.addEventListener("change", async (e) => {
      const nextChap = Number(e?.target?.value || chapSelect.value) || 1;
      await navigate({ chapter: nextChap, verse: 1 }, targetDoc);
    });
  }
  const prevBtn = getEl("btnPrevChapter", targetDoc);
  if (prevBtn && typeof prevBtn.addEventListener === "function") {
    prevBtn.addEventListener("click", async () => {
      if (state.chapter > 1) {
        await navigate({ chapter: state.chapter - 1, verse: 1 }, targetDoc);
      } else {
        const idx = ROSETTA_66_BOOKS.findIndex((b) => b.code === state.book);
        const prevBook =
          idx > 0 ? ROSETTA_66_BOOKS[idx - 1] : ROSETTA_66_BOOKS[ROSETTA_66_BOOKS.length - 1];
        await navigate({ book: prevBook.code, chapter: prevBook.chapters, verse: 1 }, targetDoc);
      }
      hydrateBookAndChapterSelectors(targetDoc);
    });
  }
  const nextBtn = getEl("btnNextChapter", targetDoc);
  if (nextBtn && typeof nextBtn.addEventListener === "function") {
    nextBtn.addEventListener("click", async () => {
      const bookMeta = ROSETTA_66_BOOKS.find((b) => b.code === state.book) || ROSETTA_66_BOOKS[0];
      if (state.chapter < bookMeta.chapters) {
        await navigate({ chapter: state.chapter + 1, verse: 1 }, targetDoc);
      } else {
        const idx = ROSETTA_66_BOOKS.findIndex((b) => b.code === state.book);
        const nextBook =
          idx >= 0 && idx + 1 < ROSETTA_66_BOOKS.length ? ROSETTA_66_BOOKS[idx + 1] : ROSETTA_66_BOOKS[0];
        await navigate({ book: nextBook.code, chapter: 1, verse: 1 }, targetDoc);
      }
      hydrateBookAndChapterSelectors(targetDoc);
    });
  }
  const compassBtn = getEl("btnOpenCompass", targetDoc);
  const compassModal = getEl("bibleCoordinateCompassModal", targetDoc);
  const closeCompassBtn = getEl("btnCloseCompassModal", targetDoc);
  const compassGrid = getEl("bibleCoordinateCompassGrid", targetDoc);
  const syncBodyWorkAndOverlayAttrs = (docRef = targetDoc) => {
    const bodyEl = docRef?.body;
    if (!bodyEl || typeof bodyEl.setAttribute !== "function") return;
    const curWork = String(state.activeWork || "biblia").trim().toLowerCase() || "biblia";
    bodyEl.setAttribute("data-work", curWork);
    const langDlgOpen = Boolean(getEl("languagePickerDialog", docRef)?.open);
    const corpusOpen = Boolean(getEl("bibleLanguageAndRegisterDrawer", docRef)?.open);
    const compassOpen = Boolean(getEl("bibleCoordinateCompassModal", docRef)?.open);
    const appPopEl = getEl("appearancePopover", docRef);
    const appPopOpen = Boolean(appPopEl && appPopEl.hidden === false);
    bodyEl.setAttribute("data-appearance-open", appPopOpen ? "true" : "false");
    const anyOverlay = langDlgOpen || corpusOpen || compassOpen || Boolean(state.activeModal && state.activeModal !== "more");
    bodyEl.setAttribute("data-overlay-open", anyOverlay ? "true" : "false");
  };
  syncBodyWorkAndOverlayAttrs(targetDoc);
  const dialogManager = createDialogA11yManager({ targetDoc, getEl, store: ctx.store || state.store || null });
  dialogManager?.registerDialog("languagePickerDialog", {
    modalId: "language",
    openerFallback: getEl("sovereignCorpusLangBtn", targetDoc),
    closeButtonIds: ["btnCloseLanguagePicker"],
    onClose: () => {
      getEl("sovereignCorpusLangBtn", targetDoc)?.setAttribute?.("aria-expanded", "false");
      if (state.activeModal === "language") state.activeModal = null;
      syncBodyWorkAndOverlayAttrs(targetDoc);
    },
  });
  dialogManager?.registerDialog("plateModal", { modalId: "plate", closeButtonIds: ["plateModalCloseBtn", "btnPlateClose"], onClose: () => syncBodyWorkAndOverlayAttrs(targetDoc) });
  const compassDialogCtrl =
    dialogManager?.registerDialog("bibleCoordinateCompassModal", {
      modalId: "compass",
      openerFallback: compassBtn,
      closeButtonIds: ["btnCloseCompassModal"],
      onClose: () => {
        state.compassSelectedBook = null;
        if (state.activeModal === "compass") state.activeModal = null;
        syncBodyWorkAndOverlayAttrs(targetDoc);
      },
    }) || createNativeDialogController(compassModal, { modalId: "compass", openerFallback: compassBtn, targetDoc, store: ctx.store || state.store || null });
  const closeCompassModalDialog = () => {
    state.compassSelectedBook = null;
    compassDialogCtrl.close();
    state.activeModal = null;
    syncBodyWorkAndOverlayAttrs(targetDoc);
  };
  if (compassBtn && typeof compassBtn.addEventListener === "function") {
    compassBtn.addEventListener("click", () => {
      state.compassSelectedBook = null;
      hydrateCompassGrid(targetDoc);
      if (compassModal) {
        if (compassDialogCtrl.isOpen()) closeCompassModalDialog();
        else { compassDialogCtrl.open(compassBtn); state.activeModal = "compass"; syncBodyWorkAndOverlayAttrs(targetDoc); }
      }
    });
  }
  if (compassGrid && typeof compassGrid.addEventListener === "function") {
    compassGrid.addEventListener("change", (e) => {
      if (e?.target?.id === "compassBookGroupSelect" && e.target.value) {
        state.compassSelectedGroup = String(e.target.value).trim();
        state.compassSelectedBook = null;
        hydrateCompassGrid(targetDoc);
        if (typeof compassGrid.scrollTop === "number") compassGrid.scrollTop = 0;
      }
    });
    compassGrid.addEventListener("click", async (e) => {
      const backEl = e?.target?.closest
        ? e.target.closest("[data-compass-back]")
        : e?.target?.getAttribute?.("data-compass-back")
          ? e.target
          : null;
      if (backEl) {
        state.compassSelectedBook = null;
        hydrateCompassGrid(targetDoc);
        if (typeof compassGrid.scrollTop === "number") compassGrid.scrollTop = 0;
        return;
      }
      const chEl = e?.target?.closest
        ? e.target.closest("[data-compass-chapter]")
        : e?.target?.getAttribute?.("data-compass-chapter")
          ? e.target
          : null;
      if (chEl) {
        const chNum = Math.max(1, Number(chEl.getAttribute?.("data-compass-chapter") || chEl.dataset?.compassChapter) || 1);
        const bookTarget =
          chEl.getAttribute?.("data-compass-book-target") ||
          chEl.dataset?.compassBookTarget ||
          state.compassSelectedBook ||
          state.book;
        state.compassSelectedBook = null;
        closeCompassModalDialog();
        await navigate({ book: bookTarget, chapter: chNum, verse: 1 }, targetDoc);
        hydrateBookAndChapterSelectors(targetDoc);
        return;
      }
      const target = e?.target?.closest
        ? e.target.closest("[data-compass-book]")
        : e?.target?.getAttribute?.("data-compass-book")
          ? e.target
          : null;
      const bookCode = target?.getAttribute
        ? target.getAttribute("data-compass-book")
        : target?.dataset?.compassBook;
      if (bookCode) {
        const bookMeta = ROSETTA_66_BOOKS.find((b) => b.code === bookCode);
        if (bookMeta && Number(bookMeta.chapters) <= 1) {
          state.compassSelectedBook = null;
          closeCompassModalDialog();
          await navigate({ book: bookCode, chapter: 1, verse: 1 }, targetDoc);
          hydrateBookAndChapterSelectors(targetDoc);
          return;
        }
        state.compassSelectedBook = bookCode;
        hydrateCompassGrid(targetDoc);
        if (typeof compassGrid.scrollTop === "number") compassGrid.scrollTop = 0;
      }
    });
  }
  const viewport = getEl("bibleVerseViewport", targetDoc);
  const showQuickBar = bindBibleToyFirstInteractions({ state, targetDoc, getEl, viewport, transitionSheet, navigate, hydrateBookAndChapterSelectors, books: ROSETTA_66_BOOKS });
  if (viewport && typeof viewport.addEventListener === "function") {
    viewport.addEventListener("click", async (e) => {
      const celfTrigger = e?.target?.closest
        ? e.target.closest('[data-action="open-celf250-workshop"]')
        : e?.target?.getAttribute?.("data-action") === "open-celf250-workshop"
          ? e.target
          : null;
      if (celfTrigger) {
        await transitionSheet("field", targetDoc);
        return;
      }
      const wordTokenEl = e?.target?.closest
        ? e.target.closest(".bible-word-token[data-word-surface]")
        : e?.target?.getAttribute?.("data-word-surface")
          ? e.target
          : null;
      if (wordTokenEl) {
        const wordSurface = wordTokenEl.getAttribute?.("data-word-surface") || "";
        const tokenVerse = Number(wordTokenEl.getAttribute?.("data-verse")) || state.verse;
        const tokenStrongAttr = wordTokenEl.getAttribute?.("data-strong-id") || "";
        const lookedUp = lookupWordTokenStrongEntry(
          wordSurface,
          state.reverseOrthoMap,
          state.tokenStrongPairs || [],
        );
        const resolvedStrong = String(tokenStrongAttr || lookedUp.strongId || "").toUpperCase();
        if (resolvedStrong && resolvedStrong !== "∅") {
          state.activeStrongId = resolvedStrong;
        }
        if (Number.isFinite(tokenVerse) && tokenVerse >= 1 && tokenVerse !== Number(state.verse)) {
          await selectVerse(tokenVerse, targetDoc);
        }
        if (e?.altKey) {
          await transitionSheet("field", targetDoc);
          const oldInp = getEl("improveOldSurfaceInput", targetDoc);
          if (oldInp && wordSurface) oldInp.value = wordSurface;
        } else {
          await transitionSheet("study", targetDoc);
          if (state.activeStrongId) {
            syncActiveStrongInStudyDrawer(state.activeStrongId, buildDrawerHydratorContext(targetDoc));
          }
        }
        return;
      }
      const verseEl = e?.target?.closest
        ? e.target.closest("[data-verse]")
        : e?.target?.getAttribute?.("data-verse")
          ? e.target
          : null;
      const vNum = verseEl?.getAttribute
        ? Number(verseEl.getAttribute("data-verse"))
        : Number(verseEl?.dataset?.verse);
      if (Number.isFinite(vNum) && vNum >= 1) {
        await selectVerse(vNum, targetDoc);
        showQuickBar(vNum);
      }
    });
  }
  const isEnRole = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const activePacksCount = Array.isArray(state.availablePackLangs24) && state.availablePackLangs24.length > 0 ? state.availablePackLangs24.length : SEED_PACKS_FALLBACK_COUNT;
  getEl("sovereignCorpusLangBtn", targetDoc)?.setAttribute?.("data-lang-role", "corpus");
  getEl("sovereignCorpusLangBtn", targetDoc)?.setAttribute?.("aria-label", isEnRole ? `Bible text language (${activePacksCount} Bibles and 7,164 languages)` : `Idioma del texto bíblico (${activePacksCount} Biblias y 7,164 lenguas)`);
  getEl("ulsTriggerBtn", targetDoc)?.setAttribute?.("data-lang-role", "app-ui");
  const uiLocaleCount = getEl("langSelect", targetDoc)?.options?.length || 24;
  if (getEl("ulsUiCountBadge", targetDoc)) getEl("ulsUiCountBadge", targetDoc).textContent = isEnRole ? `App language · ${uiLocaleCount}` : `Idioma de la app · ${uiLocaleCount}`;
  bindCorpusPolyglotAndUiPreferences({
    state,
    dataLayer,
    targetDoc,
    getEl,
    navigate,
    setUiLocale,
    updateDoseLinks,
    hydrateEvangeliosSection,
    syncFelicesWithCorpusLang,
    renderViewportFromState,
    syncUrlFromState,
    hydratePrintDrawerPanels,
  });
  const toggleRoll = getEl("toggleRollMode", targetDoc);
  if (toggleRoll && typeof toggleRoll.addEventListener === "function") {
    toggleRoll.addEventListener("click", () => {
      state.rollMode = state.rollMode === "roll" ? "chapter" : "roll";
      toggleRoll.setAttribute("aria-pressed", state.rollMode === "roll" ? "true" : "false");
      renderViewportFromState(targetDoc);
      syncUrlFromState(targetDoc, { push: false });
    });
  }
  for (const [orthoBtnId, profile, altProfile] of ORTHO_PROFILE_BINDINGS) {
    const oBtn = getEl(orthoBtnId, targetDoc);
    if (oBtn && typeof oBtn.addEventListener === "function") {
      oBtn.addEventListener("click", () => {
        state.orthographyProfile = altProfile && state.orthographyProfile === profile ? altProfile : profile;
        syncOrthographyPillsVisibility(targetDoc);
        renderViewportFromState(targetDoc);
        syncUrlFromState(targetDoc, { push: false });
      });
    }
  }
  bindLifeTrailsNavigation({ state, dataLayer, targetDoc, getEl, navigate, hydrateBookAndChapterSelectors, anchors: LIFE_TRAILS_ANCHORS });
  const appearanceBtn = getEl("btnAppearanceMenu", targetDoc);
  const appearancePopover = getEl("appearancePopover", targetDoc);
  const closeAppearancePopover = bindChromeAndPlaneEvents({
    state,
    store,
    targetDoc,
    getEl,
    isEnRole,
    navigate,
    dataLayer,
    renderViewportFromState,
    syncUrlFromState,
    hydratePrintDrawerPanels,
    syncActiveChromeProjection: ctx.syncActiveChromeProjection,
    syncBodyWorkAndOverlayAttrs,
    transitionSheet,
    hydrateShareAndAuditDrawer,
    appearances: {
      themes: APPEARANCE_THEME_BINDINGS,
      fonts: APPEARANCE_FONT_BINDINGS,
      scales: APPEARANCE_SCALE_BINDINGS,
    },
  });
  state.closeAppearancePopover = closeAppearancePopover;
  bindMobileDockAndOverlayGuard({ targetDoc, getEl, state, closeAppearancePopover, syncBodyWorkAndOverlayAttrs });
  const refInput = getEl("mostradorRefInput", targetDoc);
  const refBtn = getEl("btnGoReference", targetDoc);
  const spotlightHost = getEl("spotlightSearchResults", targetDoc);
  let activeSpotlightSeq = 0;
  const executeSpotlightMatch = async (match) => {
    if (!match) return false;
    closeCompassModalDialog();
    state.activeSearchHighlight =
      match.kind === "concordance" ? String(match.matchQuery || "").trim() : "";
    const vpEl = getEl("bibleVerseViewport", targetDoc);
    if (vpEl && typeof vpEl.removeAttribute === "function") {
      vpEl.removeAttribute("data-render-sig");
    }
    if (match.kind === "lexicon" && match.work === "felices" && typeof ctx.switchWork === "function") {
      state.activePlateIndex = Number(match.plates?.[0]) || 1;
      await ctx.switchWork("felices", targetDoc);
      return true;
    }
    if (match.strongId) {
      state.activeStrongId = match.strongId;
    }
    await navigate(
      {
        book: match.book || state.book || "GEN",
        chapter: match.chapter || 1,
        verse: match.verse || 1,
      },
      targetDoc,
    );
    hydrateBookAndChapterSelectors(targetDoc);
    return true;
  };
  const scopeSel = getEl("compassConcordanceScopeSelect", targetDoc);
  const concordanceResultsHost = getEl("compassConcordanceResults", targetDoc);
  const renderConcordanceEmptyGuide = (qStr = "") => {
    const isEn = String(state.uiLocale || "es").toLowerCase().startsWith("en");
    if (!concordanceResultsHost) return;
    concordanceResultsHost.innerHTML = qStr
      ? `<p class="ek-meta ek-m-0" data-concordance-empty="true">${isEn ? `No matches for "${escapeHtml(qStr)}". Try another word or switch scope to full Vault.` : `Sin resultados para «${escapeHtml(qStr)}». Prueba otro término o cambia el alcance arriba.`}</p>`
      : `<p class="ek-meta ek-m-0" data-concordance-empty="prompt">${isEn ? "Type a word (e.g., light, shepherd) or verse ref above to search." : "Escribe una palabra (ej. luz, pastor) o cita arriba para buscar."}</p>`;
    concordanceResultsHost._lastMatches = [];
  };
  if (concordanceResultsHost && !concordanceResultsHost.innerHTML.trim()) renderConcordanceEmptyGuide("");
  if (scopeSel && typeof scopeSel.addEventListener === "function") {
    scopeSel.addEventListener("change", () => { if (refInput?.value) renderSpotlightResults(refInput.value); });
  }
  const renderSpotlightResults = async (rawQuery) => {
    const qStr = String(rawQuery || "").trim();
    const seq = ++activeSpotlightSeq;
    if (!qStr) {
      if (spotlightHost) { spotlightHost.hidden = true; spotlightHost.innerHTML = ""; }
      renderConcordanceEmptyGuide("");
      return [];
    }
    if (!state.canonLexicon && typeof dataLayer?.loadJson === "function") {
      try { state.canonLexicon = await dataLayer.loadJson("canon_lexicon.json"); } catch { state.canonLexicon = null; }
    }
    const lexMatches = searchSpotlightCorpus({
      query: qStr,
      canonLexicon: state.canonLexicon || null,
      loadedVerses: state.lastNavResult?.chapter?.verses || null,
      book: state.book || "GEN",
      chapter: state.chapter || 1,
      lang: state.lang || "es",
      limit: 6,
    });
    const concScope = scopeSel?.value === "vault" ? "vault" : "book";
    let concMatches = [];
    if (qStr.length >= 2 && !parseBiblicalCoordinateReference(qStr) && typeof dataLayer?.loadBookText === "function") {
      concMatches = await searchMultiBookConcordance({
        dataLayer, lang: String(state.lang || "es").trim() || "es",
        activeBook: String(state.book || "GEN").toUpperCase(), query: qStr, scope: concScope, limit: 8,
      });
    }
    if (seq !== activeSpotlightSeq) return [];
    const seenKeys = new Set();
    const matches = [];
    for (const m of [...lexMatches, ...concMatches]) {
      const k = `${m.kind}:${m.book || ""}:${m.chapter || 1}:${m.verse || 1}:${m.label || ""}`;
      if (seenKeys.has(k)) continue;
      seenKeys.add(k);
      matches.push(m);
      if (matches.length >= 10) break;
    }
    const htmlList = matches.map((m, idx) =>
      `<button type="button" class="uls-chip ${m.kind === "concordance" ? "concordance-match-btn" : "spotlight-result-chip"}" role="option" data-spotlight-idx="${idx}" data-spotlight-kind="${m.kind}" data-spotlight-book="${m.book || ""}" data-spotlight-chapter="${m.chapter || 1}" data-spotlight-verse="${m.verse || 1}">🔎 <strong>${escapeHtml(m.label)}</strong>${m.snippet ? ` — ${escapeHtml(String(m.snippet).replace(/[\r\n]+/g, " "))}` : ""}</button>`,
    ).join("");
    const isConcordanceTab = state.activeCompassTab === "concordance";
    if (spotlightHost) {
      if (isConcordanceTab) {
        spotlightHost.hidden = true;
        spotlightHost.innerHTML = "";
        spotlightHost._lastMatches = [];
      } else {
        spotlightHost.hidden = matches.length === 0;
        spotlightHost.innerHTML = htmlList;
        spotlightHost._lastMatches = matches;
      }
    }
    if (concordanceResultsHost) {
      if (!isConcordanceTab) {
        concordanceResultsHost.innerHTML = "";
        concordanceResultsHost._lastMatches = [];
      } else if (matches.length === 0) {
        renderConcordanceEmptyGuide(qStr);
      } else {
        concordanceResultsHost.innerHTML = htmlList;
        concordanceResultsHost._lastMatches = matches;
      }
    }
    return matches;
  };
  if (spotlightHost && typeof spotlightHost.addEventListener === "function") {
    spotlightHost.addEventListener("click", async (e) => {
      const optEl = e?.target?.closest
        ? e.target.closest("[data-spotlight-idx]")
        : e?.target?.getAttribute?.("data-spotlight-idx") != null
          ? e.target
          : null;
      const idx = Number(optEl?.getAttribute?.("data-spotlight-idx"));
      const list = Array.isArray(spotlightHost._lastMatches) ? spotlightHost._lastMatches : [];
      if (Number.isInteger(idx) && list[idx]) {
        await executeSpotlightMatch(list[idx]);
      }
    });
  }
  if (refInput && typeof refInput.addEventListener === "function") {
    refInput.addEventListener("input", () => {
      renderSpotlightResults(refInput.value);
    });
    refInput.addEventListener("keydown", async (e) => {
      if (e?.key === "Enter") {
        const matches = await renderSpotlightResults(refInput.value);
        if (matches.length > 0) await executeSpotlightMatch(matches[0]);
      }
    });
  }
  if (refBtn && typeof refBtn.addEventListener === "function") {
    refBtn.addEventListener("click", async () => {
      const qVal = refInput ? refInput.value : "";
      const parsed = parseBiblicalCoordinateReference(qVal);
      if (parsed && parsed.bookCode) {
        closeCompassModalDialog();
        await navigate(
          { book: parsed.bookCode, chapter: parsed.chapter || 1, verse: parsed.verse || 1 },
          targetDoc,
        );
        hydrateBookAndChapterSelectors(targetDoc);
        return;
      }
      const matches = await renderSpotlightResults(qVal);
      if (matches.length > 0) {
        await executeSpotlightMatch(matches[0]);
      }
    });
  }
  const shellRouter = resolveWorkShellRoute({ state, targetDoc, getEl, switchWork: (...args) => state.switchWork?.(...args), transitionSheet, openStudioLayer: ctx.openStudioLayer || state.openStudioLayer });
  bindUnifiedHeaderSheetButtons({ targetDoc, getEl, sheetMap: HAREL_SHEET_MAP, transitionSheet, shellRouter, state });
  const handleDose1Trigger = async () => {
    const pkg = await dispenseDose1();
    if (typeof Blob !== "undefined" && typeof URL !== "undefined" && URL.createObjectURL) {
      const pdfBlobParts =
        Array.isArray(pkg.blobParts) && pkg.blobParts.length > 0 ? pkg.blobParts : [pkg.bytes];
      const blob = new Blob(pdfBlobParts, { type: "application/pdf" });
      const url = URL.createObjectURL(blob);
      const a = targetDoc.createElement ? targetDoc.createElement("a") : null;
      if (a) {
        a.href = url;
        a.download = pkg.filename;
        if (typeof a.click === "function") a.click();
      }
    }
    return pkg;
  };
  const btnDose1 = getEl("btnDose1Sheets", targetDoc);
  if (btnDose1 && typeof btnDose1.addEventListener === "function") {
    const printDesc = resolvePrintStageDescriptorsForTier({
      lang: state.effectiveCorpusLang || state.lang || "es",
      book: state.book || "JHN",
      chapter: state.chapter || 1,
      uiLocale: state.uiLocale || "en",
    });
    if (printDesc?.heading) btnDose1.setAttribute?.("title", printDesc.heading);
    btnDose1.addEventListener("click", handleDose1Trigger);
  }
  const fontSlider = getEl("kindleFontSizeSlider", targetDoc);
  const colSel = getEl("kindleColumnSelector", targetDoc);
  const paperSel = getEl("kindlePaperFormatSelector", targetDoc);
  const orientSel = getEl("kindleOrientationSelector", targetDoc);
  const foliationSel = getEl("bibleFoliationModeSelect", targetDoc);
  const duplexToggle = getEl("kindleDuplexToggle", targetDoc);
  const btnSimPhotocopy = getEl("btnSimulatePhotocopy3Gen", targetDoc);
  const syncKindlePrintConfig = async () => {
    if (fontSlider?.value) state.fontSizePt = Number(fontSlider.value) || DEFAULT_PRINT_CONFIG.fontPt;
    const fontValEl = getEl("kindleFontSizeValue", targetDoc);
    if (fontValEl) fontValEl.textContent = `${Number(state.fontSizePt || DEFAULT_PRINT_CONFIG.fontPt).toFixed(1)} pt`;
    if (colSel?.value) state.columns = Number(colSel.value) || 2;
    if (paperSel?.value) {
      state.paperFormat = String(paperSel.value).toLowerCase();
      if (state.paperFormat === "a4" || state.paperFormat === "letter") {
        setPaperFormat(state.paperFormat, targetDoc);
      }
    }
    if (orientSel?.value) state.orientation = String(orientSel.value).toLowerCase();
    if (foliationSel?.value) state.foliationMode = String(foliationSel.value);
    if (duplexToggle && typeof duplexToggle.checked === "boolean") state.duplex = duplexToggle.checked;
    state.edition = normalizeEditionSlug(state.edition, {
      paperFormat: state.paperFormat,
      columns: state.columns,
      largePrint: state.fontSizePt >= 13,
    });
    syncI18nUiFromState(state, targetDoc);
    syncUrlFromState(targetDoc, { push: false });
    hydratePrintDrawerPanels(targetDoc);
    await updateDoseLinks(targetDoc);
  };
  for (const kCtrl of [fontSlider, colSel, paperSel, orientSel, foliationSel, duplexToggle]) {
    if (kCtrl && typeof kCtrl.addEventListener === "function") {
      kCtrl.addEventListener("change", syncKindlePrintConfig);
      kCtrl.addEventListener("input", syncKindlePrintConfig);
    }
  }
  const bindPaperFormatBtn = (btnEl, fmt) => {
    if (btnEl && typeof btnEl.addEventListener === "function") {
      btnEl.addEventListener("click", async () => {
        state.paperFormat = fmt;
        if (paperSel) paperSel.value = fmt;
        setPaperFormat(fmt, targetDoc);
        state.edition = normalizeEditionSlug(state.edition, {
          paperFormat: state.paperFormat,
          columns: state.columns,
          largePrint: state.fontSizePt >= 13,
        });
        syncI18nUiFromState(state, targetDoc);
        syncUrlFromState(targetDoc, { push: false });
        hydratePrintDrawerPanels(targetDoc);
        await updateDoseLinks(targetDoc);
      });
    }
  };
  bindPaperFormatBtn(getEl("toggleA4", targetDoc), "a4");
  bindPaperFormatBtn(getEl("toggleCarta", targetDoc), "letter");
  if (btnSimPhotocopy && typeof btnSimPhotocopy.addEventListener === "function") {
    btnSimPhotocopy.addEventListener("click", () => {
      const cycleOrder = [1, 2, 3, 5, 0];
      const currentGen = Number.isInteger(state.photocopyGen) ? state.photocopyGen : 3;
      const nextGen = cycleOrder[(cycleOrder.indexOf(currentGen) + 1) % cycleOrder.length];
      state.photocopyGen = nextGen;
      state.sauvolaK = Number((0.2 + nextGen * 0.024).toFixed(2));
      renderPrintDrawerPanelsSync(targetDoc);
    });
  }
  const tskCard = getEl("tskCrossRefsStratumCard", targetDoc);
  if (tskCard && typeof tskCard.addEventListener === "function") {
    tskCard.addEventListener("click", async (e) => {
      const pill = e?.target?.closest ? e.target.closest("[data-tsk-ref]") : (e?.target?.getAttribute?.("data-tsk-ref") ? e.target : null);
      const ref = pill?.getAttribute ? pill.getAttribute("data-tsk-ref") : pill?.dataset?.tskRef;
      if (ref) {
        const parsed = parseBiblicalCoordinateReference(ref);
        if (parsed && parsed.bookCode) {
          await navigate({ book: parsed.bookCode, chapter: parsed.chapter || 1, verse: parsed.verse || 1 }, targetDoc);
          hydrateBookAndChapterSelectors(targetDoc);
        }
      }
    });
  }
  const workPluginHost = createWorkPluginHost({
    resolvePlugin: (id) => getWorkPlugin(id),
  });
  const switchWork = async (workId, docRef = targetDoc, { pushHistory = true } = {}) => {
    const cleanWork = resolvePublicOrPreviewWork(workId, state);
    const prevWork = state.activeWork || "biblia";
    if (cleanWork !== "biblia" && state.activeSheet) await transitionSheet(null, docRef);
    await workPluginHost.activateWork(cleanWork, { doc: docRef, state });
    if (store) setActiveWork(store, cleanWork);
    else state.activeWork = cleanWork;
    syncBodyWorkAndOverlayAttrs(docRef);
    syncSisterWorksTabsDom(cleanWork, (id) => getEl(id, docRef));
    filterCorpusLanguageDrawerByWork(cleanWork, docRef, getEl);
    closeAppearancePopover();
    const hadExplicitEvaCoord = Boolean((state.evangeliosEncounterId && String(state.evangeliosEncounterId).trim()) || (state.evangeliosWeekId && state.evangeliosWeekId !== "work"));
    const projected = projectCrossWorkCoordinate({
      fromWork: prevWork,
      toWork: cleanWork,
      book: state.book,
      chapter: state.chapter,
      verse: state.verse,
      plateIndex: state.activePlateIndex ?? getActivePlateIndex(),
      dichaIndex: state.activeDichaIndex,
      weekId: hadExplicitEvaCoord ? state.evangeliosWeekId : "",
      evangeliosQuarter: state.evangeliosQuarter || "T1",
    });
    state.book = projected.book;
    state.chapter = projected.chapter;
    state.verse = projected.verse;
    state.activePlateIndex = projected.plateIndex;
    state.activeDichaIndex = projected.felicesDicha;
    state.evangeliosWeekId = cleanWork === "evangelios" && !hadExplicitEvaCoord ? "" : projected.evangeliosWeekId;
    state.evangeliosQuarter = projected.evangeliosQuarter;
    if (cleanWork === "evangelios" && typeof hydrateEvangeliosSection === "function") {
      const [evaQ, evaTarget] = resolveEvangeliosRehydrateTarget(state);
      await hydrateEvangeliosSection(evaQ, hadExplicitEvaCoord ? evaTarget : "");
    } else if (cleanWork === "felices") {
      setActivePlateIndex(state.activePlateIndex ?? 24, docRef);
    } else if (cleanWork === "biblia") {
      await navigate({ book: state.book, chapter: state.chapter, verse: state.verse }, docRef);
    }
    hydrateBookAndChapterSelectors(docRef);
    updateCompassTriggerDom(docRef);
    syncLifeTrailsActiveState(docRef);
    syncI18nUiFromState(state, docRef);
    syncUrlFromState(docRef, { push: Boolean(pushHistory) && prevWork !== cleanWork });
    shellRouter.projectHeader();
    if (state.activeSheet === "study") await hydrateStudyDrawer(docRef);
    else if (state.activeSheet === "field") await hydrateImproveDrawer(docRef);
    else if (state.activeSheet === "print") hydratePrintDrawerPanels(docRef);
    else if (state.activeSheet === "share" || state.activeSheet === "offline") hydrateShareAndAuditDrawer(docRef);
    return cleanWork;
  };
  state.switchWork = switchWork;
  ctx.switchWork = switchWork;
  globalThis.switchSovereignWork = (w) => switchWork(w, targetDoc);
  for (const [btnId, workId] of SISTER_WORK_TAB_BINDINGS) {
    const tabBtn = getEl(btnId, targetDoc);
    if (tabBtn && typeof tabBtn.addEventListener === "function") tabBtn.addEventListener("click", () => switchWork(workId, targetDoc));
  }
  if (typeof targetDoc.querySelectorAll === "function") {
    for (const tablistSel of ROVING_TABLIST_SELECTORS) {
      const listEl = targetDoc.querySelector?.(tablistSel);
      if (listEl) attachRovingTabindex(listEl, '[role="tab"]:not([hidden]), [data-context-sheet]:not([hidden])');
    }
  }
  const rawSearch = typeof globalThis?.location?.search === "string" ? globalThis.location.search : "";
  bindSupportContactDialog({ state, store: ctx.store, doc: targetDoc, getEl, search: rawSearch });
  return switchWork;
}
// --- [plugins/bible_plugin.js] ---
// @ekovoz-spec[REQ-BIB-012 | D02-HIG17 | plugins/bible_plugin.js]
// WorkPlugin adaptador declarativo de *La Biblia* (66 libros, 5 puertas L1).
function createBibleWorkPlugin({ defaultStageMount } = {}) {
  return {
    workId: "biblia",
    sectionId: "bibleSovereignSection",
    tabButtonId: "tabWorkBiblia",
    langCatalogKey: "biblia",
    printMode: "biblia-3-doses",
    allowedSheets: ["print", "share", "offline", "field", "study"],
    showBibleCorpusTabs: true,
    showBibleRegisterSelector: true,
    studyPriority: "verse-15col",
    workshopTarget: "chapter-verse",
    shareTarget: "passage-pack",
    llmsManifestPrefix: "llms/biblia",
    mountStage(ctx = {}) {
      const { targetDoc, getEl } = ctx;
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      const studyBtn = resolve("bibleEasyDrawer");
      const fieldBtn = resolve("btnOpenFieldWorkshopSheet");
      if (studyBtn) studyBtn.hidden = false;
      if (fieldBtn) fieldBtn.hidden = false;
      return typeof defaultStageMount === "function"
        ? defaultStageMount({ ...ctx, workId: "biblia" })
        : { workId: "biblia", sectionId: "bibleSovereignSection", mounted: true };
    },
    mountReadingOptions({ targetDoc, getEl }) {
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      return { mounted: Boolean(resolve("appearancePopover")), workId: "biblia" };
    },
    mountPrint({ targetDoc, getEl }) {
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      const host = resolve("evangeliosHostedPrintSheetHost");
      if (host) host.hidden = true;
      return { mounted: true, workId: "biblia", printMode: "biblia-3-doses" };
    },
    mountStudy({ state }) {
      return { mounted: true, workId: "biblia", studyPriority: state?.activeWork || "verse-15col" };
    },
    mountShare({ state }) {
      return { mounted: true, workId: "biblia", shareTarget: state?.activeWork || "passage-pack" };
    },
    unmount() {},
  };
}
// --- [plugins/evangelios_plugin.js] ---
// @ekovoz-spec[REQ-BIB-012 | D09-HIG17 | plugins/evangelios_plugin.js]
// WorkPlugin real para *Evangelios V2* (renderEvangeliosPrintSheetHtml 2-pass WASM,
// Solo este encuentro, 4N >= 7.8pt, STUDY_LAYER_V21 OFF y cierre mutuo con Aa).
function escapeAttr(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}
function mountOrGetHostedPrintContainer(sheetEl, targetDoc, hostId) {
  if (!sheetEl || typeof targetDoc?.getElementById !== "function") return null;
  let host = targetDoc.getElementById(hostId);
  if (!host && typeof targetDoc.createElement === "function") {
    host = targetDoc.createElement("section");
    host.id = hostId;
    host.className = "ek-card-muted ek-mt-xs";
    const banner = targetDoc.getElementById("printActiveWorkBanner");
    if (banner && banner.parentNode === sheetEl) {
      banner.insertAdjacentElement?.("afterend", host);
      if (!banner.insertAdjacentElement && typeof sheetEl.insertBefore === "function") {
        sheetEl.insertBefore(host, banner.nextSibling || null);
      }
    } else if (typeof sheetEl.insertBefore === "function") {
      sheetEl.insertBefore(host, sheetEl.firstChild || null);
    }
  }
  return host;
}
function renderEvangeliosArchiveDownloadsHtml(archiveIndex, lang, uiLocale) {
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  const byLang = archiveIndex?.editions?.[cleanLang]
    || archiveIndex?.by_lang?.[cleanLang]
    || archiveIndex?.[cleanLang]
    || null;
  const entries = Array.isArray(byLang)
    ? byLang
    : Array.isArray(byLang?.items)
      ? byLang.items
      : byLang && typeof byLang === "object"
        ? Object.values(byLang).filter((x) => x && typeof x === "object" && (x.archive_pdf_url || x.url || x.href))
        : [];
  if (entries.length === 0) return "";
  const items = entries.slice(0, 4).map((it) => {
    const href = String(it.archive_pdf_url || it.archive_item_url || it.url || it.href || "").trim();
    const label = escapeAttr(it.label || it.title || it.book || it.id || cleanLang.toUpperCase());
    return href
      ? `<li><a class="ek-btn-link" href="${escapeAttr(href)}" target="_blank" rel="noopener">${label}</a></li>`
      : "";
  }).filter(Boolean);
  if (items.length === 0) return "";
  return (
    `<section class="ek-card ek-mt-xs" data-eva-archive-links="true">` +
    `<strong class="ek-title-sm">${isEn ? "Ready-to-download Gospel archive PDFs" : "PDFs de Evangelios listos en archivo"}</strong>` +
    `<ul class="ek-list ek-mt-xs">${items.join("")}</ul>` +
    `</section>`
  );
}
function createEvangeliosWorkPlugin({ defaultStageMount } = {}) {
  const mountEvangeliosPrint = ({
    state = {},
    targetDoc = null,
    getEl = null,
    dispatchWorker = null,
    archiveIndex = null,
    renderPrintSheet = null,
  } = {}) => {
    const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
    const sheetEl = resolve("biblePrintEditionsSheet");
    if (!sheetEl) return { mounted: false, workId: "evangelios" };
    state?.closeAppearancePopover?.();
    const showBibleAnchor = Boolean(state.showBibleAnchorPrint);
    sheetEl.setAttribute?.("data-print-work-mode", "evangelios");
    sheetEl.setAttribute?.("data-show-bible-anchor", showBibleAnchor ? "true" : "false");
    const evaSession = state.evangeliosStageSession || {};
    const liveSt = typeof evaSession.getState === "function" ? evaSession.getState() : null;
    const lang = String(state.evangeliosLang || state.lang || liveSt?.lang || "es").trim() || "es";
    const uiLocale = String(state.uiLocale || liveSt?.uiLocale || "es");
    const isEn = uiLocale.toLowerCase().startsWith("en");
    const baseCfg = {
      paper: state.paperFormat === "letter" ? "letter" : "a4",
      fontPt: Number(state.fontSizePt) >= 13 ? 13 : 11.5,
      booklet4n: false,
      diglossic: false,
      studyNotes: false,
    };
    const printSt = liveSt
      ? { ...liveSt, printOpen: true, uiLocale, cfg: { ...baseCfg, ...(liveSt.cfg || {}), studyNotes: Boolean(liveSt.cfg?.studyNotes) } }
      : {
          lang,
          uiLocale,
          cfg: baseCfg,
          shelf: { books: [{ book: "MRK", encounterCount: 18 }, { book: "MAT", encounterCount: 18 }, { book: "LUK", encounterCount: 18 }, { book: "JHN", encounterCount: 18 }] },
          printBook: state.book && ["MRK", "MAT", "LUK", "JHN"].includes(state.book) ? state.book : "MRK",
          pdfLinks: [],
        };
    const host = mountOrGetHostedPrintContainer(sheetEl, targetDoc, "evangeliosHostedPrintSheetHost");
    if (host) {
      host.hidden = false;
      host.setAttribute?.("data-work-print", "evangelios");
      const sheetRenderer = typeof renderPrintSheet === "function"
        ? renderPrintSheet
        : typeof state.renderEvangeliosPrintSheetHtml === "function"
          ? state.renderEvangeliosPrintSheetHtml
          : renderEvangeliosPrintSheetHtml;
      const sheetHtml = sheetRenderer(printSt);
      const archiveHtml = renderEvangeliosArchiveDownloadsHtml(archiveIndex || state.evangeliosArchiveIndex, lang, uiLocale);
      const anchorBtnLabel = showBibleAnchor
        ? (isEn ? "Hide anchor Bible print options" : "Ocultar impresión de Biblia ancla")
        : (isEn ? "Also print anchor Bible chapter" : "También imprimir capítulo bíblico ancla");
      host.innerHTML =
        `<div class="ek-stack-xs" data-eva-hosted-print-panel="true">` +
        `<div class="ek-row-between">` +
        `<strong>${isEn ? "Gospels Workbook Print (1..N / 4N)" : "Imprenta de Evangelios (Libro 1..N / Cuadernillo 4N)"}</strong>` +
        `<button type="button" class="uls-chip" data-work-print-toggle-bible="true" aria-expanded="${showBibleAnchor}">${anchorBtnLabel}</button>` +
        `</div>` +
        `<div data-eva-print-action="sheet">${sheetHtml}</div>` +
        archiveHtml +
        `<div id="evangeliosHostedPrintStatus" class="ek-meta" aria-live="polite"></div>` +
        `</div>`;
      if (typeof host.addEventListener === "function" && !host._evaHostedPrintBound) {
        host._evaHostedPrintBound = true;
        host.addEventListener("click", async (ev) => {
          state?.closeAppearancePopover?.();
          const btnToggle = ev?.target?.closest?.("[data-work-print-toggle-bible]");
          if (btnToggle) {
            state.showBibleAnchorPrint = !state.showBibleAnchorPrint;
            sheetEl.setAttribute?.("data-show-bible-anchor", state.showBibleAnchorPrint ? "true" : "false");
            btnToggle.setAttribute?.("aria-expanded", String(Boolean(state.showBibleAnchorPrint)));
            return;
          }
          const el = ev?.target?.closest?.("[data-eva-set], [data-eva-set-book], [data-eva-action]");
          if (!el) return;
          const act = el.getAttribute?.("data-eva-action");
          const setVal = el.getAttribute?.("data-eva-set");
          const setBook = el.getAttribute?.("data-eva-set-book");
          const evaCtx = evaSession.getPrintContext?.();
          if (setBook && liveSt) {
            liveSt.printBook = setBook;
            await evaSession.paint?.();
            return mountEvangeliosPrint({ state, targetDoc, getEl, dispatchWorker, archiveIndex });
          }
          if (setVal && liveSt?.cfg) {
            const [k, v] = setVal.split(":");
            if (k === "binding") { liveSt.cfg.booklet4n = v.startsWith("4"); liveSt.cfg.paper = v.endsWith("letter") ? "letter" : "a4"; state.paperFormat = liveSt.cfg.paper; }
            else liveSt.cfg[k] = v === "1";
            await evaSession.paint?.();
            return mountEvangeliosPrint({ state, targetDoc, getEl, dispatchWorker, archiveIndex });
          }
          const effectiveDw = dispatchWorker || evaSession.dispatchWorker || state.dispatchEvangeliosWorker;
          if (act?.startsWith("run-wasm") && typeof effectiveDw === "function") {
            const statusEl = resolve("evangeliosHostedPrintStatus");
            if (evaCtx) {
              const { runEvangeliosWasmExport } = await import("./evangelios.js");
              await runEvangeliosWasmExport({
                ...evaCtx,
                dw: effectiveDw,
                single: act.endsWith("single"),
                pin: false,
                paint: async () => {
                  await evaSession.paint?.();
                  mountEvangeliosPrint({ state, targetDoc, getEl, dispatchWorker: effectiveDw, archiveIndex });
                },
              });
            } else {
              const res = await effectiveDw({ type: "evangelios-v2-build", lang, book: printSt.printBook || "MRK", paper: printSt.cfg?.paper || "a4", booklet4n: Boolean(printSt.cfg?.booklet4n) });
              if (statusEl && res?.url) statusEl.innerHTML = `<a class="ek-btn-link" href="${escapeAttr(res.url)}" target="_blank" rel="noopener">${isEn ? "Download compiled Gospel PDF" : "Descargar PDF compilado del Evangelio"}</a>`;
            }
          }
        });
      }
    }
    return { mounted: true, workId: "evangelios", hostId: "evangeliosHostedPrintSheetHost", studyLayerOff: !printSt.cfg?.studyNotes };
  };
  return {
    workId: "evangelios",
    sectionId: "evangeliosSovereignSection",
    tabButtonId: "tabWorkEvangelios",
    langCatalogKey: "evangelios",
    printMode: "booklet-4n",
    allowedSheets: ["print", "share", "offline"],
    showBibleCorpusTabs: false,
    showBibleRegisterSelector: false,
    studyPriority: "gospel-encounter",
    workshopTarget: "encounter-verse",
    shareTarget: "encounter-pack",
    llmsManifestPrefix: "llms/evangelios",
    mountStage(ctx = {}) {
      const { targetDoc, getEl, state } = ctx;
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      const hostEl = resolve("evangeliosV2Host");
      hostEl?.classList?.add?.("bible-stage-card");
      const studyBtn = resolve("bibleEasyDrawer");
      const fieldBtn = resolve("btnOpenFieldWorkshopSheet");
      if (studyBtn) studyBtn.hidden = true;
      if (fieldBtn) fieldBtn.hidden = true;
      state?.closeAppearancePopover?.();
      return typeof defaultStageMount === "function"
        ? defaultStageMount({ ...ctx, workId: "evangelios" })
        : { workId: "evangelios", sectionId: "evangeliosSovereignSection", mounted: true };
    },
    mountReadingOptions({ targetDoc, getEl }) {
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      return { mounted: Boolean(resolve("appearancePopover")), workId: "evangelios" };
    },
    mountPrint: mountEvangeliosPrint,
    mountStudy({ state }) {
      return { mounted: false, skipped: true, workId: "evangelios", studyPriority: state?.activeWork || "evangelios" };
    },
    mountShare({ state }) {
      return { mounted: true, workId: "evangelios", shareTarget: state?.activeWork || "encounter-pack" };
    },
    unmount({ targetDoc, getEl } = {}) {
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      const studyBtn = resolve("bibleEasyDrawer");
      const fieldBtn = resolve("btnOpenFieldWorkshopSheet");
      if (studyBtn) studyBtn.hidden = false;
      if (fieldBtn) fieldBtn.hidden = false;
    },
  };
}
// --- [plugins/felices_plugin.js] ---
// @ekovoz-spec[REQ-BIB-012 | D08-HIG17 | plugins/felices_plugin.js]
// WorkPlugin declarativo para *Los Felices* (27 láminas para colorear, PDF 1-clic).
// Expone las descargas PDF directamente en el escenario y oculta puertas incompatibles.
function createFelicesWorkPlugin({ defaultStageMount } = {}) {
  return {
    workId: "felices",
    sectionId: "felicesSovereignSection",
    tabButtonId: "tabWorkFelices",
    langCatalogKey: "felices",
    printMode: "plate-and-booklet",
    allowedSheets: ["print", "share", "offline"],
    showBibleCorpusTabs: false,
    showBibleRegisterSelector: false,
    studyPriority: "anchor-passage",
    workshopTarget: "plate-dicha",
    shareTarget: "plate-card",
    llmsManifestPrefix: "llms/felices",
    mountStage(ctx = {}) {
      const { targetDoc, getEl, state } = ctx;
      const base = typeof defaultStageMount === "function"
        ? defaultStageMount({ ...ctx, workId: "felices" })
        : { workId: "felices", sectionId: "felicesSovereignSection", mounted: true };
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      const sec = resolve("felicesSovereignSection");
      if (sec) {
        const pdfGroup = sec.querySelector?.(".felices-pdf-download-group") || resolve("felicesPdfDownloadGroup");
        if (pdfGroup) {
          pdfGroup.hidden = false;
          pdfGroup.removeAttribute?.("hidden");
          pdfGroup.removeAttribute?.("data-routed-to-print");
        }
      }
      const studyBtn = resolve("bibleEasyDrawer");
      const fieldBtn = resolve("btnOpenFieldWorkshopSheet");
      if (studyBtn) studyBtn.hidden = true;
      if (fieldBtn) fieldBtn.hidden = true;
      state?.closeAppearancePopover?.();
      return {
        ...base,
        directPdfVisible: true,
        routedToPrint: false,
      };
    },
    mountReadingOptions({ targetDoc, getEl }) {
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      return { mounted: Boolean(resolve("appearancePopover")), workId: "felices" };
    },
    mountPrint({ state = {}, targetDoc, getEl }) {
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      const host = resolve("evangeliosHostedPrintSheetHost");
      if (host) host.hidden = true;
      const sheetEl = resolve("biblePrintEditionsSheet");
      if (sheetEl) {
        const lCode = String(state?.lang || "es").toLowerCase();
        const isRtl = /^(ar|fa|ur|he|ps|sd|ug)/.test(lCode);
        sheetEl.setAttribute?.("data-felices-rtl", isRtl ? "true" : "false");
        sheetEl.setAttribute?.("data-print-work-mode", "felices");
      }
      return { mounted: true, workId: "felices", printMode: "plate-and-booklet" };
    },
    mountStudy({ state }) {
      return { mounted: false, skipped: true, workId: "felices", studyPriority: state?.activeWork || "felices" };
    },
    mountShare({ state }) {
      return { mounted: true, workId: "felices", shareTarget: state?.activeWork || "plate-card" };
    },
    unmount({ targetDoc, getEl } = {}) {
      const resolve = typeof getEl === "function" ? getEl : (id) => targetDoc?.getElementById?.(id) || null;
      const studyBtn = resolve("bibleEasyDrawer");
      const fieldBtn = resolve("btnOpenFieldWorkshopSheet");
      if (studyBtn) studyBtn.hidden = false;
      if (fieldBtn) fieldBtn.hidden = false;
    },
  };
}
// --- [work_plugins.js] ---
// web/mostrador/work_plugins.js — Registro Polimórfico SSOT WorkPlugin (<= 280 LOC)
// Orquesta plugins declarativos (biblia | felices | evangelios | N+1) sin ifs dispersos.
export const REQUIRED_PLUGIN_PORTS = Object.freeze([
  "mountStage",
  "mountPrint",
  "mountStudy",
  "mountShare",
]);
function defaultStageMount({ state, targetDoc, workId }) {
  const secId = getWorkPlugin(workId)?.sectionId || "bibleSovereignSection";
  const sec = targetDoc?.getElementById?.(secId);
  if (sec) {
    sec.hidden = false;
    sec.setAttribute?.("data-active-work", "true");
  }
  return { workId, sectionId: secId, mounted: Boolean(sec || state) };
}
function buildWorkPlugin(spec = {}) {
  const workId = String(spec.workId || "").trim().toLowerCase();
  const frozenSheets = Object.freeze(
    Array.isArray(spec.allowedSheets) ? [...spec.allowedSheets] : ["print", "share", "offline"],
  );
  return Object.freeze({
    ...spec,
    workId,
    allowedSheets: frozenSheets,
    availableDoors: frozenSheets,
    showBibleCorpusTabs: Boolean(spec.showBibleCorpusTabs),
    showBibleRegisterSelector: Boolean(spec.showBibleRegisterSelector),
    mountStage: spec.mountStage || ((ctx = {}) => defaultStageMount({ ...ctx, workId })),
    mountReadingOptions: spec.mountReadingOptions || (({ targetDoc, getEl }) => ({
      mounted: Boolean((getEl || ((id) => targetDoc?.getElementById?.(id)))("appearancePopover")),
      workId,
    })),
    mountPrint: spec.mountPrint || (({ targetDoc, getEl }) => {
      const host = (getEl || ((id) => targetDoc?.getElementById?.(id)))("evangeliosHostedPrintSheetHost");
      if (host) host.hidden = true;
      return { mounted: true, workId, printMode: spec.printMode || "standard" };
    }),
    mountStudy: spec.mountStudy || (({ state }) => ({ mounted: true, workId, studyPriority: state?.activeWork || workId })),
    mountShare: spec.mountShare || (({ state }) => ({ mounted: true, workId, shareTarget: state?.activeWork || workId })),
    unmount: spec.unmount || (() => {}),
  });
}
const WORK_PLUGINS = Object.create(null);
export function registerWorkPlugin(pluginSpec = {}) {
  const workId = String(pluginSpec?.workId || "").trim().toLowerCase();
  if (!workId) throw new Error("registerWorkPlugin requires non-empty workId");
  for (const port of REQUIRED_PLUGIN_PORTS) {
    if (typeof pluginSpec[port] !== "function") {
      throw new Error(`WorkPlugin '${workId}' missing required port '${port}()'`);
    }
  }
  const normalized = buildWorkPlugin({ ...pluginSpec, workId });
  WORK_PLUGINS[workId] = normalized;
  return normalized;
}
registerWorkPlugin(createBibleWorkPlugin({ defaultStageMount }));
registerWorkPlugin(createFelicesWorkPlugin({ defaultStageMount }));
registerWorkPlugin(createEvangeliosWorkPlugin({ defaultStageMount }));
export function resolvePluginSurfaceContract(workId = "biblia") {
  const p = getWorkPlugin(workId);
  return Object.freeze({
    workId: p.workId,
    releaseStage: "public",
    availableDoors: p.allowedSheets,
    allowedSheets: p.allowedSheets,
    showBibleCorpusTabs: p.showBibleCorpusTabs,
    showBibleRegisterSelector: p.showBibleRegisterSelector,
  });
}
export function getWorkPlugin(workId = "biblia") {
  const key = String(workId || "biblia").trim().toLowerCase();
  return (Object.hasOwn(WORK_PLUGINS, key) ? WORK_PLUGINS[key] : null) || WORK_PLUGINS.biblia;
}
export function listWorkPlugins() {
  return Object.values(WORK_PLUGINS);
}
// --- [work_plugin_host.js] ---
// web/mostrador/work_plugin_host.js — Ciclo determinista de montaje WorkPlugin
// Patrón micro-fe (loader.js + AbortController): 0 fugas de listeners y recarga limpia ante fallos de red.
const DEFAULT_LOAD_TIMEOUT_MS = 8000;
function withTimeout(promise, ms, label) {
  let timerId = null;
  const timeoutPromise = new Promise((_, reject) => {
    timerId = setTimeout(() => {
      reject(new Error(`WorkPlugin '${label}' timed out after ${ms}ms`));
    }, ms);
  });
  return Promise.race([Promise.resolve(promise), timeoutPromise]).finally(() => {
    if (timerId !== null) clearTimeout(timerId);
  });
}
/**
 * Orquestador polimórfico que garantiza ciclo exclusivo mount -> abort/unmount entre obras (`D02`).
 */
export function createWorkPluginHost({
  resolvePlugin,
  onError = null,
  defaultTimeoutMs = DEFAULT_LOAD_TIMEOUT_MS,
} = {}) {
  if (typeof resolvePlugin !== "function") {
    throw new TypeError("createWorkPluginHost requires resolvePlugin(workId)");
  }
  const moduleCache = new Map();
  let activeMount = null;
  let activateSeq = 0;
  async function resolveWithRetryableCache(workId, pluginSpec) {
    if (typeof pluginSpec?.load !== "function") {
      return pluginSpec;
    }
    if (!moduleCache.has(workId)) {
      moduleCache.set(
        workId,
        withTimeout(pluginSpec.load(), defaultTimeoutMs, workId),
      );
    }
    try {
      const loaded = await moduleCache.get(workId);
      return loaded && typeof loaded === "object"
        ? Object.freeze({ ...pluginSpec, ...loaded })
        : pluginSpec;
    } catch (err) {
      moduleCache.delete(workId);
      throw err;
    }
  }
  async function unmountActive() {
    if (!activeMount) return;
    const prev = activeMount;
    activeMount = null;
    try {
      prev.controller.abort();
    } catch {
      // Ignore abort errors on teardown
    }
    if (typeof prev.unmount === "function") {
      try {
        await prev.unmount(prev.ctx);
      } catch (err) {
        if (typeof onError === "function") onError(err, prev.workId, "unmount");
      }
    }
  }
  async function activateWork(rawWorkId, ctx = {}) {
    const seq = ++activateSeq;
    const workId = String(rawWorkId || "biblia").trim().toLowerCase() || "biblia";
    const baseSpec = resolvePlugin(workId);
    if (!baseSpec) {
      throw new Error(`No WorkPlugin registered for '${workId}'`);
    }
    await unmountActive();
    if (seq !== activateSeq) {
      return { workId, mounted: false, superseded: true };
    }
    let effectivePlugin = baseSpec;
    try {
      effectivePlugin = await resolveWithRetryableCache(baseSpec.workId || workId, baseSpec);
    } catch (err) {
      if (typeof onError === "function") onError(err, workId, "load");
      throw err;
    }
    if (seq !== activateSeq) {
      return { workId, mounted: false, superseded: true };
    }
    const controller = new AbortController();
    const mountCtx = {
      ...ctx,
      workId: effectivePlugin.workId || workId,
      signal: controller.signal,
    };
    const stageRes = await effectivePlugin.mountStage(mountCtx);
    if (seq !== activateSeq) {
      controller.abort();
      if (typeof effectivePlugin.unmount === "function") {
        try { await effectivePlugin.unmount(mountCtx); } catch { }
      }
      return { workId, mounted: false, superseded: true };
    }
    activeMount = {
      workId: mountCtx.workId,
      controller,
      ctx: mountCtx,
      plugin: effectivePlugin,
      unmount: typeof stageRes?.unmount === "function"
        ? stageRes.unmount
        : typeof effectivePlugin.unmount === "function"
          ? effectivePlugin.unmount
          : null,
    };
    return {
      workId: mountCtx.workId,
      mounted: true,
      signal: controller.signal,
      plugin: effectivePlugin,
      stageResult: stageRes,
    };
  }
  return Object.freeze({
    activateWork,
    unmountActive,
    getActiveWorkId: () => activeMount?.workId || null,
    getActiveSignal: () => activeMount?.controller?.signal || null,
    getCacheSize: () => moduleCache.size,
  });
}
