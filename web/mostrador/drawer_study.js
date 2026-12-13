// ============================================================================
// web/mostrador/drawer_study.js — Gaveta 1 (Estudio 15-Col, Rosetta NSM-65 & Calibración WFST/Diacrónica)
// Decisiones D1-R41, D2-R41, D3-R41, D8-R41 · Costura Limpia ∂(C)=0
// ============================================================================

import { CANONICAL_TOTAL_VERSES } from "./canonical_versification.js";
import { hydrateDiachronicRegister, renderAnalyticalThermometerHtml } from "./diachronic_register.js";
import { listOrthographyProfilesForLang, renderWfstAndScriptioContinuaInspectorHtml } from "./orthography_wfst.js";
import { bindSurfaceActions, patchStoreState, patchTextAndAttrs, reconcileKeyedList } from "./dom_patch.js";
import { highlightStudyCardByStrongId, hydrateCulturalGlossesLexicon, hydratePhilologyRosettaIndex, isClosedClassFunctionTag, renderPhilologyRosettaExplorerHtml, renderPhilologyRosettaInspectorHtml, renderPhilologyRosettaResultsRowsHtml, searchPhilologyRosettaIndex } from "./estudio.js";
import { hydratePericopesAndGlosses } from "./evangelios.js";
import { resolveActiveWorkDrawerContext, resolveSurfacePlane } from "./projection_contract.js";
import { parseBiblicalCoordinateReference } from "./reference.js";
import { attachRovingTabindex, selectStudyMasterWordIndex } from "./roving_and_master_detail.js";
import { FELICES_PLATE_TO_BIBLE_COORDINATE } from "./url_route_lens.js";
import { hydrateOnomasticonAndUbsPanels, renderFormulaicParallelsCardHtml, bindLifeTrailsNavigation, hydrateLifeTrailsFromPericopesArtifact } from "./study_onomasticon_and_ubs.js";
export { bindLifeTrailsNavigation, hydrateLifeTrailsFromPericopesArtifact };
import { buildRosettaMultiPivotCompareHtml } from "./study_verse_viewmodel.js";
import { svgIcon } from "./svg_icons.js";
import { bindStudyWordPagerEvents, resolveDefaultStudyPageSize } from "./study_word_pager.js";

export const HAREL_STUDY_SUBTABS = ["words", "rosetta", "calibrate"];

function escHtml(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function renderProBovedaStudyAccordionHtml(uiLocale = "es", { lang = "es", work = "biblia" } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const datosHref = `datos/?work=${encodeURIComponent(work)}&lang=${encodeURIComponent(lang)}#calibracion`;
  return (
    `<details id="proBovedaCalibrationDetails" class="r9-stratum-accordion ek-mt-sm" data-pro-boveda="true" data-contextual-details="true" data-canonical-total-verses="${CANONICAL_TOTAL_VERSES}">` +
    `<summary>${isEn ? "More details & open data" : "Más detalles y datos abiertos"}</summary>` +
    `<div id="proBovedaStudyCalibSlot" class="ek-mt-xs"><p class="ek-meta">${isEn ? "Open to review passage style clarity, or explore complete research benchmarks in Open Data." : "Abre para revisar la claridad del pasaje o consulta la investigación completa en Datos Abiertos."} <a class="ek-btn-link" href="${escHtml(datosHref)}">${isEn ? "Open calibration lab in Open Data →" : "Abrir laboratorio en Datos Abiertos →"}</a></p></div>` +
    `</details>`
  );
}

/** Hidrata metadatos de nombres de libros (`web/data/book_names/<lang>.json`). */
export function hydrateBookNamesSourceBadge(bookNamesDoc = null) {
  const books = Array.isArray(bookNamesDoc?.books) ? bookNamesDoc.books : [];
  return { lang: String(bookNamesDoc?.lang || "es"), nameSource: String(bookNamesDoc?.name_source || bookNamesDoc?.lang || "es"), booksCount: books.length, sampleNsmSubtitle: String(books[0]?.nsm_subtitle || "") };
}

/** Hidrata integridad de módulos WASM (`web/wasm/wasm_manifest.json`). */
export function hydrateWasmManifestStatus(wasmManifest = null) {
  const modules = wasmManifest?.modules && typeof wasmManifest.modules === "object" ? wasmManifest.modules : { ekovoz_player_wasm: { path: "wasm/ekovoz_player_wasm.wasm" } };
  return { modules, hasPlayerWasm: Boolean(modules.ekovoz_player_wasm) };
}

/**
* Monta el HTML de una tarjeta con `id` raíz dentro de su contenedor anfitrión existente
* sin anidar un segundo `<div id="...">` duplicado (Apple HIG R36 — Decisión 4A / INV-ERG-16).
*/
export function mountCardHtmlIntoHost(hostEl, fullCardHtml) {
  if (!hostEl || typeof fullCardHtml !== "string") return false;
  const trimmed = fullCardHtml.trim();
  const hostId = typeof hostEl.getAttribute === "function" ? hostEl.getAttribute("id") : hostEl.id;
  if (hostId && trimmed.startsWith("<") && trimmed.includes(`id="${hostId}"`)) {
    const firstTagEnd = trimmed.indexOf(">");
    const lastTagStart = trimmed.lastIndexOf("</");
    if (firstTagEnd > 0 && lastTagStart > firstTagEnd) {
      const openTag = trimmed.slice(0, firstTagEnd + 1);
      const innerHtml = trimmed.slice(firstTagEnd + 1, lastTagStart);
      const attrRegex = /([a-zA-Z0-9_-]+)="([^"]*)"/g;
      let match;
      while ((match = attrRegex.exec(openTag)) !== null) {
        const [, attrName, attrVal] = match;
        if (attrName !== "id" && typeof hostEl.setAttribute === "function") {
          hostEl.setAttribute(attrName, attrVal);
        }
      }
      hostEl.innerHTML = innerHtml;
      return true;
    }
  }
  hostEl.innerHTML = trimmed;
  return true;
}

/**
* Sincroniza un código Strong activo en la Gaveta 1 (`#bibleEasyDrawerPanel`):
* resalta la tarjeta de la Matriz 15-Col, actualiza `#rosettaSearchInput` y filtra `#rosettaExplorerResultsRows` (`D2-R38`).
*/
export function syncActiveStrongInStudyDrawer(
  strongId,
  { state, targetDoc, getEl, mod = null, rosettaIndex = null } = {},
) {
  const cleanStrong = String(strongId || "").trim().toUpperCase();
  if (!cleanStrong || cleanStrong === "∅") return "";
  if (state) {
    state.activeStrongId = cleanStrong;
    state.rosettaQuery = cleanStrong;
  }
  if (!targetDoc || typeof getEl !== "function") return cleanStrong;

  const container = getEl("leipzig14ColStratumAction", targetDoc) || getEl("bibleEasyDrawerPanel", targetDoc);
  if (container) (mod?.highlightStudyCardByStrongId || highlightStudyCardByStrongId)(container, cleanStrong);
  const searchInp = getEl("rosettaSearchInput", targetDoc);
  if (searchInp) searchInp.value = cleanStrong;
  const rowsEl = getEl("rosettaExplorerResultsRows", targetDoc);
  if (rowsEl) {
    const renderRowsFn = mod?.renderPhilologyRosettaResultsRowsHtml || renderPhilologyRosettaResultsRowsHtml;
    const activeCat = state?.rosettaCategory || "all";
    const activeRef = state?.book ? `${state.book}.${Number(state.chapter) || 1}.${Number(state.verse) || 1}` : "";
    const idx = rosettaIndex || state?.rosettaIndex || null;
    rowsEl.innerHTML = renderRowsFn({ query: cleanStrong, category: activeCat, activeRef, rosettaIndex: idx });
    const listEl = getEl("rosettaExplorerResultsList", targetDoc);
    if (listEl) listEl.setAttribute("data-results-count", String(searchPhilologyRosettaIndex(cleanStrong, activeCat, 12, idx, activeRef).length));
  }
  return cleanStrong;
}

/**
* Hidrata la Gaveta 1 (Estudio 15-Col + Rosetta + Calibración WFST/Diacrónica) (`D3-R41` / `D10-R38` / `D2-R38`).
*/
export async function hydrateStudyDrawerPanel(ctx = {}) {
  const {
    state,
    dataLayer,
    targetDoc,
    getEl,
    getI18n,
    loadStudyModule,
    navigate,
    hydrateBookAndChapterSelectors,
    transitionSheet,
  } = ctx;
  if (state.activeWork === "felices") {
    const felCoord = FELICES_PLATE_TO_BIBLE_COORDINATE?.[Number(state.activePlateIndex) || 1] || null;
    if (felCoord && (!state.book || String(state.book).toUpperCase() !== felCoord.book || Number(state.chapter) !== felCoord.chapter)) {
      state.book = felCoord.book;
      state.chapter = felCoord.chapter;
      state.verse = felCoord.verse;
    }
  } else if (state.activeWork === "evangelios") {
    const evaHost = getEl("evangeliosV2Host", targetDoc);
    const stash = evaHost?._evaStash || null;
    const rawAnchor = state.evangeliosAnchorRef || stash?.sr || stash?.startRef || "";
    const parsedAnchor = parseBiblicalCoordinateReference(rawAnchor);
    if (parsedAnchor?.bookCode) {
      state.book = parsedAnchor.bookCode;
      state.chapter = parsedAnchor.chapter || 1;
      state.verse = parsedAnchor.verse || 1;
    }
    const otRef = stash?.ot || stash?.otRef;
    if (otRef && !state.evangeliosEchoRef) state.evangeliosEchoRef = otRef;
    if (stash?.echoLabel && !state.evangeliosEchoLabel) state.evangeliosEchoLabel = stash.echoLabel;
  }
  const isEnStudySync = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const profilesSync = listOrthographyProfilesForLang(state.lang);
  const wfstHostSync = getEl("wfstAndScriptioContinuaHost", targetDoc);
  if (wfstHostSync) wfstHostSync.innerHTML = renderWfstAndScriptioContinuaInspectorHtml({ lang: state.lang, profileId: state.orthographyProfile || profilesSync[0]?.id || "INALI_PRACTICAL", sampleText: state.lastNavResult?.chapter?.verses?.[String(state.verse)] || undefined, uiLocale: state.uiLocale || "es" });
  const thermoPanelSync = getEl("bibleAnalyticalThermometerPanel", targetDoc);
  if (thermoPanelSync) thermoPanelSync.innerHTML = renderAnalyticalThermometerHtml({ verses: state.lastNavResult?.chapter?.verses || {}, bookCode: state.book, osisRef: `${state.book}.${state.chapter}.${state.verse}`, includeInlineSubstitutionsDetails: false, uiLocale: state.uiLocale || state.lang || "es" });
  const [mod, matrixChapter, nsmLexicon, rosettaIndex] = await Promise.all([
    loadStudyModule(),
    dataLayer.loadMatrixChapter(state.book, state.chapter),
    typeof dataLayer.loadNsmRealiaLexicon === "function" ? dataLayer.loadNsmRealiaLexicon() : null,
    typeof dataLayer.loadPhilologyRosettaIndex === "function" ? dataLayer.loadPhilologyRosettaIndex() : null,
  ]);
  if (rosettaIndex) { hydratePhilologyRosettaIndex(rosettaIndex); state.rosettaIndex = rosettaIndex; }
  if (!state.pericopesAndGlossesLoaded && typeof dataLayer.loadPericopesAndGlosses === "function") {
    state.pericopesAndGlossesLoaded = true;
    try { const pgData = await dataLayer.loadPericopesAndGlosses(); if (pgData) { hydratePericopesAndGlosses(pgData); hydrateCulturalGlossesLexicon(pgData.cultural_glosses || pgData); state.hydratedLifeTrails = hydrateLifeTrailsFromPericopesArtifact(pgData); } } catch { /* Non-fatal */ }
  }
  if (!state.diachronicRegisterLoaded && typeof dataLayer.loadDiachronicRegisterAudit === "function") {
    state.diachronicRegisterLoaded = true;
    try { const drData = await dataLayer.loadDiachronicRegisterAudit(); if (drData) { hydrateDiachronicRegister(drData); } } catch { /* Non-fatal */ }
  }
  if (!state.annotationIndexReport && typeof dataLayer?.loadAnnotationIndexReport === "function") {
    try { const ann = await dataLayer.loadAnnotationIndexReport(); if (ann) state.annotationIndexReport = ann; } catch { /* Non-fatal */ }
  }
  if (!state.blindCalibrationReport && typeof dataLayer?.loadBlindCalibrationReport === "function") {
    try { const br = await dataLayer.loadBlindCalibrationReport(); if (br) state.blindCalibrationReport = br; } catch { /* Non-fatal */ }
  }
  const i18nInstance = typeof getI18n === "function" ? getI18n() : null;
  const staticRosettaHostEl = getEl("philologyRosettaStaticHost", targetDoc);
  const studyOpts = {
    book: state.book, chapter: state.chapter, verse: state.verse, lang: state.lang,
    uiLocale: state.uiLocale || "es", scope: state.studyScope || "verse",
    studyWordPage: state.studyWordPage || 1, pageSize: resolveDefaultStudyPageSize(targetDoc?.defaultView),
    activeStrongId: state.activeStrongId || "", nsmLexicon, rosettaIndex,
    rosettaQuery: state.rosettaQuery || "", rosettaCategory: state.rosettaCategory || "all",
    includeInlineStrata: false, includeRosettaInspector: !staticRosettaHostEl, includeExplorer: !staticRosettaHostEl,
    i18n: i18nInstance, t: i18nInstance ? (k, p) => i18nInstance.t(k, p) : undefined,
  };
  const workCtx = resolveActiveWorkDrawerContext(state);
  const echoLabel = String(state.evangeliosEchoLabel || state.evangeliosEchoRef || "").trim();
  const echoParsed = state.evangeliosEchoRef ? parseBiblicalCoordinateReference(String(state.evangeliosEchoRef).split("-")[0]) : null;
  const echoHtml = workCtx.activeWork === "evangelios" && echoLabel
    ? ` · <button type="button" class="uls-chip" data-study-evangelios-echo="${escHtml(echoParsed ? `${echoParsed.bookCode}.${echoParsed.chapter}.${echoParsed.verse}` : "")}">${isEnStudySync ? "OT Echo:" : "Eco AT:"} ${escHtml(echoLabel)}</button>`
    : "";
  const workBannerHtml = workCtx.isSisterWork
    ? `<aside class="work-context-drawer-banner" data-work-context="${escHtml(workCtx.activeWork)}"><strong>${escHtml(workCtx.bannerText)}</strong>${echoHtml}</aside>`
    : "";
  const html = workBannerHtml + mod.renderStudy14ColDrawerHtml(matrixChapter, studyOpts);
  const container =
    getEl("leipzig14ColStratumAction", targetDoc) ||
    getEl("bibleEasyDrawerPanel", targetDoc);
  if (container) {
    container.setAttribute?.("data-study-contextual-tabs", "3");
    if (targetDoc?.activeElement?.id !== "rosettaSearchInput") {
      container.innerHTML = html;
    }
    if (state.activeStrongId) {
      syncActiveStrongInStudyDrawer(state.activeStrongId, {
        state,
        targetDoc,
        getEl,
        mod,
        rosettaIndex,
      });
    }
    const staticRowsEl = getEl("rosettaExplorerResultsRows", targetDoc);
    if (staticRosettaHostEl) {
      if (!staticRosettaHostEl.innerHTML || !staticRosettaHostEl.innerHTML.includes("rosettaExplorerResultsRows")) {
        const renderExplorerFn =
          typeof mod.renderPhilologyRosettaExplorerHtml === "function"
            ? mod.renderPhilologyRosettaExplorerHtml
            : renderPhilologyRosettaExplorerHtml;
        staticRosettaHostEl.innerHTML = renderExplorerFn({
          query: state.rosettaQuery || "",
          category: state.rosettaCategory || "all",
          activeRef: `${state.book}.${state.chapter}.${state.verse}`,
          rosettaIndex,
          uiLocale: state.uiLocale || "es",
        });
      }
      let summarySlot = getEl("philologyRosettaSummarySlot", targetDoc);
      if (!summarySlot && targetDoc?.createElement && typeof staticRosettaHostEl.appendChild === "function") {
        let auditDetails = getEl("rosettaCalibrationAuditDetails", targetDoc);
        if (!auditDetails) {
          auditDetails = targetDoc.createElement("details");
          auditDetails.id = "rosettaCalibrationAuditDetails";
          auditDetails.className = "r9-stratum-accordion ek-mt-sm";
          const auditSummary = targetDoc.createElement("summary");
          const isEnLoc = String(state.uiLocale || "es").toLowerCase().startsWith("en");
          auditSummary.innerHTML = `${svgIcon("layers", { size: 14 })} ${isEnLoc
            ? "Roots in this passage vs global search (12 languages)"
            : "En este pasaje vs búsqueda global (12 lenguas)"}`;
          summarySlot = targetDoc.createElement("div");
          summarySlot.id = "philologyRosettaSummarySlot";
          summarySlot.setAttribute?.("data-passage-ref", `${state.book}.${state.chapter}.${state.verse}`);
          auditDetails.appendChild(auditSummary);
          auditDetails.appendChild(summarySlot);
          staticRosettaHostEl.appendChild(auditDetails);
        } else {
          summarySlot = getEl("philologyRosettaSummarySlot", targetDoc);
        }
      }
      if (summarySlot) {
        const renderInspectorFn =
          typeof mod.renderPhilologyRosettaInspectorHtml === "function"
            ? mod.renderPhilologyRosettaInspectorHtml
            : renderPhilologyRosettaInspectorHtml;
        summarySlot.innerHTML =
          renderInspectorFn(matrixChapter?.rows || [], {
            ...studyOpts,
            includeExplorer: false,
          }) +
          buildRosettaMultiPivotCompareHtml({
            book: state.book,
            chapter: state.chapter,
            verse: state.verse,
            rosettaIndex,
            activeRows: matrixChapter?.rows || [],
            uiLocale: state.uiLocale || "es",
          });
      }
      if (staticRowsEl) {
        const renderRowsFn =
          typeof mod.renderPhilologyRosettaResultsRowsHtml === "function"
            ? mod.renderPhilologyRosettaResultsRowsHtml
            : renderPhilologyRosettaResultsRowsHtml;
        staticRowsEl.innerHTML = renderRowsFn({
          query: state.rosettaQuery || "",
          category: state.rosettaCategory || "all",
          activeRef: `${state.book}.${state.chapter}.${state.verse}`,
          rosettaIndex,
        });
      }
    }
    const syncRosettaRows = () => {
      const rowsEl = getEl("rosettaExplorerResultsRows", targetDoc);
      if (!rowsEl) return false;
      const activeRef = `${state.book}.${state.chapter}.${state.verse}`;
      const bookPref = `${String(state.book || "").toUpperCase()}.`;
      const cleanRq = String(state.rosettaQuery || "").trim();
      const items = searchPhilologyRosettaIndex(cleanRq, state.rosettaCategory || "all", cleanRq ? 12 : 1, rosettaIndex, activeRef)
        .sort((a, b) => (String(b?.ref || "").toUpperCase().startsWith(bookPref) ? 1 : 0) - (String(a?.ref || "").toUpperCase().startsWith(bookPref) ? 1 : 0));
      if (typeof rowsEl.insertBefore === "function" && targetDoc?.createElement) {
        reconcileKeyedList(rowsEl, items, (it) => it.id, (_it, _i, d) => d.createElement("button"), (btn, it) => {
          btn.type = "button";
          btn.className = "uls-chip rosetta-jump-chip";
          patchTextAndAttrs(btn, [{ text: `${it.title} → ${it.ref}`, attrs: { "data-rosetta-ref": it.ref, "data-rosetta-strong": it.strong, "data-rosetta-category": it.category, title: it.detail } }]);
        });
      } else {
        reconcileKeyedList(rowsEl, items, (it) => it.id, (it) => it);
        const renderRowsFn = typeof mod.renderPhilologyRosettaResultsRowsHtml === "function" ? mod.renderPhilologyRosettaResultsRowsHtml : renderPhilologyRosettaResultsRowsHtml;
        rowsEl.innerHTML = renderRowsFn({ query: state.rosettaQuery || "", category: state.rosettaCategory || "all", activeRef, rosettaIndex });
      }
      const listEl = getEl("rosettaExplorerResultsList", targetDoc);
      if (listEl) patchTextAndAttrs(listEl, [{ attrs: { "data-results-count": String(items.length) } }]);
      return true;
    };
    const catSel = getEl("rosettaFilterCategorySelect", targetDoc);
    if (catSel && typeof catSel.addEventListener === "function") {
      catSel.setAttribute?.("data-action", "rosetta-filter-cat");
      bindSurfaceActions(catSel, { "rosetta-filter-cat": async (e) => { patchStoreState(ctx, { rosettaCategory: String(e?.target?.value || catSel.value || "all") }); if (!syncRosettaRows()) await hydrateStudyDrawerPanel(ctx); } }, { scope: "rosetta-cat", events: ["change"] });
    }
    const searchInp = getEl("rosettaSearchInput", targetDoc);
    if (searchInp && typeof searchInp.addEventListener === "function") {
      searchInp.setAttribute?.("data-action", "rosetta-search");
      bindSurfaceActions(searchInp, { "rosetta-search": async (e) => { patchStoreState(ctx, { rosettaQuery: String(e?.target?.value ?? searchInp.value ?? "") }); if (!syncRosettaRows()) await hydrateStudyDrawerPanel(ctx); } }, { scope: "rosetta-search", events: ["input", "change"] });
    }
    const handleRosettaNavClick = async (e) => {
      const rosettaBtn = e?.target?.closest ? e.target.closest("[data-rosetta-ref]") : e?.target?.getAttribute?.("data-rosetta-ref") ? e.target : null;
      const rosettaRef = rosettaBtn?.getAttribute?.("data-rosetta-ref");
      if (!rosettaRef) return false;
      const rosettaStrong = rosettaBtn?.getAttribute?.("data-rosetta-strong");
      if (rosettaStrong) state.activeStrongId = String(rosettaStrong).toUpperCase();
      const parsedRosetta = parseBiblicalCoordinateReference(rosettaRef);
      if (parsedRosetta && parsedRosetta.bookCode) {
        await navigate({ book: parsedRosetta.bookCode, chapter: parsedRosetta.chapter || 1, verse: parsedRosetta.verse || 1 }, targetDoc);
        hydrateBookAndChapterSelectors(targetDoc);
      }
      return true;
    };
    if (staticRosettaHostEl && typeof staticRosettaHostEl.addEventListener === "function" && !staticRosettaHostEl._rosettaClickBound) {
      staticRosettaHostEl._rosettaClickBound = true;
      staticRosettaHostEl.addEventListener("click", handleRosettaNavClick);
    }
    bindStudyWordPagerEvents({ containerEl: container, state, onPageChange: () => hydrateStudyDrawerPanel(ctx) });
    if (typeof container.addEventListener === "function" && !container._scopeListenerBound) {
      container._scopeListenerBound = true;
      container.addEventListener("click", async (e) => {
        if (await handleRosettaNavClick(e)) return;
        const proposeBtn = e?.target?.closest ? e.target.closest("[data-propose-strong-id]") : e?.target?.getAttribute?.("data-propose-strong-id") ? e.target : null;
        if (proposeBtn) {
          const propStrong = proposeBtn.getAttribute?.("data-propose-strong-id");
          if (propStrong && propStrong !== "∅") state.activeStrongId = String(propStrong).toUpperCase();
          await transitionSheet("field", targetDoc);
          return;
        }
        const slotBtn = e?.target?.closest ? e.target.closest("[data-elicitation-slot]") : e?.target?.getAttribute?.("data-elicitation-slot") ? e.target : null;
        if (slotBtn) {
          const slotStrong = slotBtn.getAttribute?.("data-strong") || slotBtn.getAttribute?.("data-strong-id");
          const slotVerse = Number(slotBtn.getAttribute?.("data-verse")) || state.verse;
          if (slotStrong && slotStrong !== "∅") state.activeStrongId = String(slotStrong).toUpperCase();
          state.verse = slotVerse;
          await transitionSheet("field", targetDoc);
          return;
        }
        const mdChip = e?.target?.closest?.("[data-study-word-idx]");
        if (mdChip) {
          const nextIdx = Number(mdChip.getAttribute?.("data-study-word-idx"));
          if (Number.isInteger(nextIdx)) {
            state.activeWordIdx = nextIdx;
            const hitStrong = selectStudyMasterWordIndex(container, nextIdx)?.getAttribute?.("data-strong-id");
            if (hitStrong && hitStrong !== "∅") syncActiveStrongInStudyDrawer(hitStrong, { state, targetDoc, getEl, mod, rosettaIndex });
          }
          return;
        }
        const mdNav = e?.target?.closest?.("[data-md-nav]");
        if (mdNav && !mdNav.disabled) {
          const cards = Array.from(container.querySelectorAll?.(".leipzig-14col-card") || []);
          const curIdx = Math.max(0, cards.findIndex((c) => !c.hidden));
          const delta = mdNav.getAttribute?.("data-md-nav") === "prev" ? -1 : 1;
          const nextIdx = Math.max(0, Math.min(cards.length - 1, curIdx + delta));
          state.activeWordIdx = nextIdx;
          const hitStrong = selectStudyMasterWordIndex(container, nextIdx)?.getAttribute?.("data-strong-id");
          if (hitStrong && hitStrong !== "∅") syncActiveStrongInStudyDrawer(hitStrong, { state, targetDoc, getEl, mod, rosettaIndex });
          return;
        }
        const cardEl = e?.target?.closest ? e.target.closest(".leipzig-14col-card[data-strong-id]") : e?.target?.getAttribute?.("data-strong-id") ? e.target : null;
        if (cardEl) {
          const cardStrong = cardEl.getAttribute?.("data-strong-id");
          if (cardStrong && cardStrong !== "∅") syncActiveStrongInStudyDrawer(cardStrong, { state, targetDoc, getEl, mod, rosettaIndex });
          return;
        }
        const btn = e?.target?.closest ? e.target.closest("[data-study-scope]") : e?.target?.getAttribute?.("data-study-scope") ? e.target : null;
        const nextScope = btn?.getAttribute?.("data-study-scope");
        if (nextScope === "verse" || nextScope === "chapter" || nextScope === "gmis") {
          state.studyScope = nextScope;
          state.studyWordPage = 1;
          await hydrateStudyDrawerPanel(ctx);
        }
      });
    }
  }

  if (typeof mod.renderStudyStrataCards === "function") {
    const strata = mod.renderStudyStrataCards(matrixChapter, studyOpts);
    const nsmCard = getEl("nsm65StratumCard", targetDoc);
    if (nsmCard) nsmCard.innerHTML = strata.nsmHtml;
    const realiaCard = getEl("realiaMetrologyStratumCard", targetDoc);
    if (realiaCard) realiaCard.innerHTML = strata.realiaHtml;
    const tskCard = getEl("tskCrossRefsStratumCard", targetDoc);
    if (tskCard) tskCard.innerHTML = strata.tskHtml;
  }

  await hydrateOnomasticonAndUbsPanels({ state, dataLayer, targetDoc, getEl, navigate, hydrateBookAndChapterSelectors, parseBiblicalCoordinateReference });
  const formulaicHost = getEl("studyFormulaicParallelsHost", targetDoc);
  if (formulaicHost) {
    if (!state.formulaicIndexData && typeof dataLayer?.loadJson === "function") {
      try { const fj = await dataLayer.loadJson("data/formulaic_index.json"); if (fj) state.formulaicIndexData = fj; } catch { /* Non-fatal fallback */ }
    }
    formulaicHost.innerHTML = renderFormulaicParallelsCardHtml({ book: state.book, chapter: state.chapter, verse: state.verse, formulaicIndex: state.formulaicIndexData || null, uiLocale: state.uiLocale || "es" });
    if (typeof formulaicHost.addEventListener === "function" && !formulaicHost._formulaicBound) {
      formulaicHost._formulaicBound = true;
      formulaicHost.addEventListener("click", async (e) => {
        const btn = e?.target?.closest ? e.target.closest("[data-formulaic-ref]") : e?.target?.getAttribute?.("data-formulaic-ref") ? e.target : null;
        const targetRef = btn?.getAttribute?.("data-formulaic-ref");
        if (!targetRef) return;
        const parsed = parseBiblicalCoordinateReference(targetRef);
        if (parsed && parsed.bookCode && typeof navigate === "function") {
          await navigate({ book: parsed.bookCode, chapter: parsed.chapter || 1, verse: parsed.verse || 1 }, targetDoc);
          if (typeof hydrateBookAndChapterSelectors === "function") hydrateBookAndChapterSelectors(targetDoc);
        }
      });
    }
  }

  const strataChipsBar = getEl("studyStrataChipsBar", targetDoc);
  const stratumTargets = ["studyTskFormulaicAccordion", "studyOnomasticonAccordion", "studyUbsAccordion", "studyRealiaAccordion"];
  const applySingleActiveStratum = (activeId) => {
    const chosenId = stratumTargets.includes(activeId) ? activeId : stratumTargets[0];
    state.activeStudyStratum = chosenId;
    if (container) container.setAttribute?.("data-single-active-stratum", chosenId);
    for (const sId of stratumTargets) {
      const panel = getEl(sId, targetDoc);
      if (!panel) continue;
      const openThis = sId === chosenId;
      panel.hidden = !openThis;
      if ("open" in panel) panel.open = openThis;
      panel.setAttribute?.("data-active-stratum", openThis ? "true" : "false");
    }
    if (strataChipsBar) {
      for (const btn of Array.from(strataChipsBar.querySelectorAll?.("[data-stratum-target]") || [])) {
        const isSel = btn.getAttribute?.("data-stratum-target") === chosenId;
        btn.classList?.toggle?.("is-active", isSel);
        btn.setAttribute?.("aria-selected", isSel ? "true" : "false");
      }
    }
  };
  applySingleActiveStratum(state.activeStudyStratum || stratumTargets[0]);
  if (strataChipsBar) {
    attachRovingTabindex(strataChipsBar, '[role="tab"]', { activateOnArrow: true });
    if (typeof strataChipsBar.addEventListener === "function" && !strataChipsBar._strataChipsBound) {
      strataChipsBar._strataChipsBound = true;
      strataChipsBar.addEventListener("click", (ev) => {
        const targetId = ev?.target?.closest?.("[data-stratum-target]")?.getAttribute?.("data-stratum-target");
        if (!targetId) return;
        applySingleActiveStratum(targetId);
        getEl(targetId, targetDoc)?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
      });
    }
  }

  const mdStripEl = container?.querySelector?.(".md-master-strip");
  if (mdStripEl) {
    attachRovingTabindex(mdStripEl, '[role="tab"]', {
      activateOnArrow: true,
      onSelect: (_el, idx) => {
        state.activeWordIdx = idx;
        const hitStrong = selectStudyMasterWordIndex(container, idx)?.getAttribute?.("data-strong-id");
        if (hitStrong && hitStrong !== "∅") syncActiveStrongInStudyDrawer(hitStrong, { state, targetDoc, getEl, mod, rosettaIndex });
      },
    });
  }

  const proAccSlot = getEl("proBovedaStudyAccordionSlot", targetDoc);
  resolveSurfacePlane(state);
  if (proAccSlot) {
    mountCardHtmlIntoHost(
      proAccSlot,
      renderProBovedaStudyAccordionHtml(state.uiLocale || "es", {
        lang: state.lang || "es",
        work: state.activeWork || "biblia",
      }),
    );
  }

  return html;
}

export async function resolvePrimaryStrongForVerse(state, dataLayer) {
  try {
    const matrixChapter = await dataLayer.loadMatrixChapter(state.book, state.chapter);
    const rows = Array.isArray(matrixChapter?.rows) ? matrixChapter.rows : [];
    let fallbackStrong = "";
    for (const r of rows) {
      const isArr = Array.isArray(r);
      const vNum = isArr ? Number(r[1]) : Number(r?.verse);
      const strong = String(isArr ? (r[6] || "") : (r?.c07_strong_id || "")).trim().toUpperCase();
      if (vNum !== Number(state.verse) || !strong || strong === "∅") continue;
      if (!fallbackStrong) fallbackStrong = strong;
      const morph = isArr ? (r[4] || "") : (r?.c08_morph_code || "");
      const role = isArr ? (r[9] || "") : (r?.c09_macula_role || "");
      const domain = isArr ? (r[5] || "") : (r?.c11_semantic_domain || "");
      const nsm = isArr ? (r[11] || "") : (r?.c13_nsm_65 || "");
      if (strong.includes("+") || !isClosedClassFunctionTag(domain, role, morph, nsm)) return strong;
    }
    if (fallbackStrong) return fallbackStrong;
  } catch {
    // Fallback by testament
  }
  return "";
}

