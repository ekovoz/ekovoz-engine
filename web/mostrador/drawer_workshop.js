// ============================================================================
// web/mostrador/drawer_workshop.js — Gaveta 3 (Taller Comunitario Global WSH1)
// 1. Sugerir · 2. Por revisar · 3. Enviar (bandeja efímera anónima -> GitHub)
// ============================================================================

import { canonicalOrdinalOf, canonicalRefOfOrdinal } from "./canonical_versification.js";
import { createLatestSlotRunner } from "./dom_patch.js";
import { resolvePrimaryStrongForVerse } from "./drawer_study.js";
import { isClosedClassFunctionTag } from "./estudio.js";
import {
  WORKSHOP_INBOX_DEFAULT_ENDPOINT, buildCommunityReviewBatch, buildWorkshopReviewContextCardForState,
  clearWorkshopTray, enqueueWorkshopApproval, enqueueWorkshopSuggestion, formatWorkshopBatchHumanText,
  hydrateFieldWorkshopData, loadWorkshopTray,
  removeWorkshopTrayItem,
  renderCascadeAndLadderHtml, renderImproveDrawerHtml,
  renderWorkshopSubmitTrayHtml,
  serializeWorkshopBatchJson,
  submitWorkshopBatch, syncWorkshopBeforeAfterPreview, validateWorkshopProposalInput,
} from "./mejorar.js";
import { hydrateFieldWorkshopStpLexicon } from "./mejorar_locks_pda.js";
import { resolveActiveWorkDrawerContext } from "./projection_contract.js";
import { extractVerseKeyWords, resolveDefaultStrongForPassage } from "./study_verse_viewmodel.js";
import { resolveSurfacePlane } from "./surface_contract_l1.js";
import { renderStorageAndRelayBoundaryHtml } from "./workshop_inbox_client.js";
import { projectSurfaceLayoutFromState } from "./surface_compositor.js";
import {
  bindElicitAndModernizeControls,
  filterElicitationItemsByCorpus,
  renderWorkshopElicitAndCldfSectionHtml,
} from "./workshop_elicit_and_cldf.js";
import { projectLiveChapterWithOverlays, resolveLiveOverlayEntryForOsis, resolveLiveVerseWithOverlay } from "./workshop_live_overlay.js";

const workshopSlotRunner = createLatestSlotRunner();
const TALLER_32_ZST_LANGS = new Set(["adn", "ahr", "alw", "amo", "asj", "bdv", "bfz", "bgc", "bwo", "cug", "dhn", "dso", "ekk", "ena", "fin", "hau", "hrv", "hun", "jid", "kan", "mni", "ndg", "nob", "pol", "pon", "quc", "reg", "sbk", "slk", "stp", "wbi", "yao"]);
export const HAREL_WORKSHOP_SUBTABS = ["patch", "ladder", "audit"];
export function resolveOverlayEntryForOsis(state, lang = "es", osis = "") { return resolveLiveOverlayEntryForOsis(state, lang, osis); }
export function resolveVerseWithOverlay(state, lang = "es", osis = "", base = "") { return resolveLiveVerseWithOverlay(state, lang, osis, base); }
export function resolveAtomicBatchForPassage(book, chapter, verse) {
  const ordinal = canonicalOrdinalOf(book, Number(chapter), Number(verse));
  if (!Number.isInteger(ordinal) || ordinal < 1) return null;
  const batchNumber = Math.floor((ordinal - 1) / 25) + 1;
  return { ordinal, batchNumber, batchId: `BLK-${String(batchNumber).padStart(4, "0")}`, canonicalRef: canonicalRefOfOrdinal(ordinal) };
}
export function projectChapterWithLiveOverlays(state, lang = "es", ch = null) { return projectLiveChapterWithOverlays(state, lang, ch); }

function getTrayCountForLang(trayItems, lang) {
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  return (Array.isArray(trayItems) ? trayItems : []).filter(
    (it) => String(it?.lang || "").toLowerCase() === cleanLang,
  ).length;
}

function syncWorkshopTabBadgeCounts(state, targetDoc, getEl, trayItems) {
  const submitBtn = getEl?.("btnWorkshopSubtabAudit", targetDoc);
  if (!submitBtn) return;
  const count = getTrayCountForLang(trayItems, state?.lang || "es");
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const baseLabel = isEn ? "3. Send" : "3. Enviar";
  submitBtn.textContent = count > 0 ? `${baseLabel} (${count})` : baseLabel;
  submitBtn.setAttribute?.("data-tray-count", String(count));
}

export async function hydrateImproveDrawerPanel(ctx = {}) {
  const { state, dataLayer, targetDoc, getEl, getI18n, loadImproveModule } = ctx;
  return workshopSlotRunner.run("workshop", async (_signal, isCurrent) => {
    if (typeof loadImproveModule === "function") await loadImproveModule();
    const activeLang = String(state.lang || "es").trim().toLowerCase() || "es";
    const currentVerseText = state.lastNavResult?.chapter?.verses?.[String(state.verse)] || "";
    const osis = `${state.book}.${state.chapter}.${state.verse}`;
    const loadMatFn =
      typeof dataLayer?.loadChapterMatrix === "function"
        ? dataLayer.loadChapterMatrix.bind(dataLayer)
        : typeof dataLayer?.loadMatrixChapter === "function"
          ? dataLayer.loadMatrixChapter.bind(dataLayer)
          : null;

    const hydratedMasterCensus = typeof dataLayer?.getHydratedMasterCensusSummary === "function" ? dataLayer.getHydratedMasterCensusSummary() : null;
    const knownTier2List = Array.isArray(hydratedMasterCensus?.tier2_nt_human_ot_workshop_corpora)
      ? hydratedMasterCensus.tier2_nt_human_ot_workshop_corpora.map((x) => String(x || "").trim().toLowerCase())
      : ["stp"];
    const isStpWorkshopLang = activeLang === "stp";
    const isTier2WorkshopLang = isStpWorkshopLang || knownTier2List.includes(activeLang);
    const hasTallerPack = isTier2WorkshopLang || TALLER_32_ZST_LANGS.has(activeLang);

    const [matSettled, primaryStrongSettled, ladderSettled, fwSettled, stpLexSettled] = await Promise.allSettled([
      !state.lastNavResult?.matrix?.rows && loadMatFn ? loadMatFn(state.book || "GEN", state.chapter || 1) : Promise.resolve(null),
      resolvePrimaryStrongForVerse(state, dataLayer),
      isStpWorkshopLang && typeof dataLayer?.loadElicitationLadder250 === "function" ? dataLayer.loadElicitationLadder250() : Promise.resolve([]),
      hasTallerPack && typeof dataLayer?.loadFieldWorkshopData === "function" ? dataLayer.loadFieldWorkshopData(activeLang) : Promise.resolve(null),
      isStpWorkshopLang && typeof dataLayer?.loadFieldWorkshopStpLexicon === "function" ? dataLayer.loadFieldWorkshopStpLexicon() : Promise.resolve(null),
    ]);
    if (matSettled.status === "fulfilled" && matSettled.value) {
      const matRes = matSettled.value;
      const rows = Array.isArray(matRes?.rows) ? matRes.rows : Array.isArray(matRes?.data?.rows) ? matRes.data.rows : null;
      if (rows && rows.length > 0) { if (!state.lastNavResult) state.lastNavResult = {}; state.lastNavResult.matrix = { rows }; }
    }
    const rawPrimaryStrong = primaryStrongSettled.status === "fulfilled" ? primaryStrongSettled.value : "";
    const targetVerseNum = Number(state.verse || 1);
    const rawVerseMatrix = Array.isArray(state.lastNavResult?.matrix?.rows) ? state.lastNavResult.matrix.rows : [];
    const { contentRows, verseStrongs, firstContentStrong, keyWords } = extractVerseKeyWords(rawVerseMatrix, targetVerseNum, isClosedClassFunctionTag, state.uiLocale || "es");
    const existingStrong = String(state.activeStrongId || "").trim().toUpperCase();
    const activeStrongId = (existingStrong && (verseStrongs.size === 0 || verseStrongs.has(existingStrong)) ? existingStrong : "") || (firstContentStrong && firstContentStrong !== "∅" ? firstContentStrong : "") || rawPrimaryStrong || resolveDefaultStrongForPassage(state.book, contentRows, "");
    state.activeStrongId = activeStrongId;
    const rawLadder250 = ladderSettled.status === "fulfilled" ? ladderSettled.value : [];
    const ladder250 = Array.isArray(rawLadder250) ? rawLadder250 : Array.isArray(rawLadder250?.items) ? rawLadder250.items : [];
    state.celfLadder250 = ladder250;
    const fwData = fwSettled.status === "fulfilled" ? fwSettled.value : null;
    if (fwData) {
      hydrateFieldWorkshopData(fwData, ladder250);
      state.topUncertaintyQueue = Array.isArray(fwData.top_uncertainty_queue) ? fwData.top_uncertainty_queue : [];
    } else {
      state.topUncertaintyQueue = [];
    }
    if (stpLexSettled.status === "fulfilled" && Array.isArray(stpLexSettled.value) && stpLexSettled.value.length > 0) {
      hydrateFieldWorkshopStpLexicon(stpLexSettled.value);
    }
    if (!isCurrent()) return "";
    const trayItems = loadWorkshopTray();
    const i18nInstance = typeof getI18n === "function" ? getI18n() : null;
    const tFn = i18nInstance ? (k, p) => i18nInstance.t(k, p) : undefined;
    const workCtx = resolveActiveWorkDrawerContext(state);
    const contextHtml = buildWorkshopReviewContextCardForState({ state, osis, targetVerseNum, keyWords, activeStrongId, trayItems });
    const formHtml = renderImproveDrawerHtml({ lang: activeLang, locale: state.uiLocale || "es", ref: osis, osis, strongId: activeStrongId, currentVerseText, i18n: i18nInstance, t: tFn });
    const container = getEl?.("socraticElicitorContainer", targetDoc) || getEl?.("bibleFieldWorkshopSheet", targetDoc);
    if (container) {
      const safeLangCss = String(activeLang || "").replace(/"/g, "");
      const safeRefCss = String(osis || "").toUpperCase().replace(/"/g, "");
      const existingDrawer = container.querySelector?.(`.improve-drawer[data-lang="${safeLangCss}"][data-ref="${safeRefCss}"]`);
      if (!existingDrawer) {
        const prevNew = getEl?.("improveNewSurfaceInput", targetDoc)?.value;
        const prevReason = getEl?.("improveReasonSelect", targetDoc)?.value;
        const prevNote = getEl?.("improveNoteInput", targetDoc)?.value;
        if (typeof prevNew === "string" || typeof prevNote === "string") {
          const draftKey = `${activeLang}:${osis}`;
          const prevMap = (state.workshopDraftByKey && typeof state.workshopDraftByKey === "object") ? state.workshopDraftByKey : {};
          if (String(prevNew || "").trim() || String(prevNote || "").trim() || (prevReason && prevReason !== "naturalness")) {
            const nextMap = { ...prevMap, [draftKey]: { newText: String(prevNew || ""), reasonTag: String(prevReason || "naturalness"), note: String(prevNote || "") } };
            state.workshopDraftByKey = nextMap;
            try { globalThis.sessionStorage?.setItem("ekovoz_workshop_draft_v1", JSON.stringify(nextMap)); } catch { }
          }
        }
        const batchInfo = resolveAtomicBatchForPassage(state.book || "GEN", state.chapter || 1, targetVerseNum);
        container.innerHTML = contextHtml + formHtml;
        if (batchInfo) container.setAttribute?.("data-batch-id", batchInfo.batchId);
      }
      container.setAttribute?.("data-field-workshop-lang", activeLang);
      container.setAttribute?.("data-active-work", workCtx.activeWork);
      container.setAttribute?.("data-taller-32-packs", String(TALLER_32_ZST_LANGS.size));
      container.setAttribute?.("data-eight-locks", "8");
      container.setAttribute?.("data-celf-ladder", String(ladder250.length || 250));
    }

    const queueEl = getEl?.("cascadeImpactPreviewList", targetDoc);
    if (queueEl) {
      const ladderSrc = isStpWorkshopLang ? filterElicitationItemsByCorpus(state.celfLadder250 || [], { lang: activeLang }) : [];
      const effectiveBook = activeLang === "stp" && (!state.book || state.book === "GEN") ? "MAT" : (state.book || "GEN");
      queueEl.innerHTML =
        renderCascadeAndLadderHtml({
          ladderItems: isStpWorkshopLang ? ladderSrc : [],
          lang: activeLang,
          currentRef: osis,
          osis,
          activeRung: state.activeCelfRung || "ALL",
          limit: 3,
          uiLocale: state.uiLocale || "es",
          topUncertaintyQueue: filterElicitationItemsByCorpus(state.topUncertaintyQueue || [], { lang: activeLang }),
        }) +
        renderWorkshopElicitAndCldfSectionHtml({
          lang: activeLang,
          book: effectiveBook,
          chapter: Number(state.chapter || 1),
          ladderItems: ladderSrc,
          masterCensusSummary: state.masterCensusSummary || null,
          elicitSessionIndex: state.elicitSessionIndex || 0,
          previewWorks: state.previewWorks || [],
          activeStrongId: state.activeStrongId || "H0430",
          osis,
          uiLocale: state.uiLocale || "es",
        });
      bindElicitAndModernizeControls({ hostId: "cascadeImpactPreviewList", state, targetDoc, getEl, refreshFn: () => hydrateImproveDrawerPanel(ctx), switchToPatchFn: () => switchSubtab?.("patch") });
    }

    const renderSubmitTray = (statusMsg = "") => {
      const itemsNow = loadWorkshopTray();
      syncWorkshopTabBadgeCounts(state, targetDoc, getEl, itemsNow);
      const submitHost = getEl?.("tallerArtifactsDynamicList", targetDoc) || getEl?.("tallerArtifactsCatalog", targetDoc);
      if (submitHost) {
        submitHost.innerHTML =
          renderWorkshopSubmitTrayHtml({
            lang: activeLang,
            uiLocale: state.uiLocale || "es",
            trayItems: itemsNow,
            endpointConfigured: Boolean(WORKSHOP_INBOX_DEFAULT_ENDPOINT),
            submitStatusMessage: statusMsg,
          }) +
          renderStorageAndRelayBoundaryHtml({
            uiLocale: state.uiLocale || "es",
            empiricalRegime: state.empiricalRegime || "R1",
          });
      }
    };
    state.refreshWorkshopSubmitTray = renderSubmitTray;
    renderSubmitTray(state.lastWorkshopSubmitMessage || "");

    bindImproveFormControlsInDrawer(null, ctx);
    getEl?.("bibleFieldWorkshopSheet", targetDoc)?.setAttribute?.("data-workshop-tasks", "3");
    projectSurfaceLayoutFromState(state, targetDoc, getEl);
    return contextHtml + formHtml;
  });
}

export function bindImproveFormControlsInDrawer(_mod, ctx = {}) {
  const { state, targetDoc, getEl, navigate, hydrateBookAndChapterSelectors, switchSubtab } = ctx;
  const activeLang = String(state?.lang || "es").trim().toLowerCase() || "es";
  const osis = `${state.book}.${state.chapter}.${state.verse}`;
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");

  const oldInput = getEl?.("improveOldSurfaceInput", targetDoc);
  const newInput = getEl?.("improveNewSurfaceInput", targetDoc);
  const reasonSel = getEl?.("improveReasonSelect", targetDoc);
  const noteInput = getEl?.("improveNoteInput", targetDoc);
  const noticeEl = getEl?.("workshopValidationNotice", targetDoc);
  const addBtn = getEl?.("btnAddSuggestionToTray", targetDoc);
  const approveBtn = getEl?.("btnApproveVerseReview", targetDoc);
  const contextCard = getEl?.("workshopReviewContextCard", targetDoc);

  const showNotice = (msg) => {
    if (!noticeEl) return;
    noticeEl.textContent = msg || "";
    if (msg) noticeEl.removeAttribute?.("hidden");
    else noticeEl.setAttribute?.("hidden", "");
  };

  const draftKey = `${activeLang}:${osis}`;
  if (!state.workshopDraftByKey || typeof state.workshopDraftByKey !== "object") {
    state.workshopDraftByKey = {};
  }
  try {
    const rawSavedMap = globalThis.sessionStorage?.getItem?.("ekovoz_workshop_draft_v1");
    if (rawSavedMap) {
      const parsedMap = JSON.parse(rawSavedMap);
      if (parsedMap && typeof parsedMap === "object") {
        state.workshopDraftByKey = { ...parsedMap, ...state.workshopDraftByKey };
      }
    }
  } catch { }
  const savedDraft = state.workshopDraftByKey[draftKey] || null;
  if (savedDraft) {
    if (newInput && !newInput.value && typeof savedDraft.newText === "string") newInput.value = savedDraft.newText;
    if (reasonSel && typeof savedDraft.reasonTag === "string" && savedDraft.reasonTag) reasonSel.value = savedDraft.reasonTag;
    if (noteInput && !noteInput.value && typeof savedDraft.note === "string") noteInput.value = savedDraft.note;
  }
  const saveDraftState = () => {
    const nextDraft = { newText: String(newInput?.value || ""), reasonTag: String(reasonSel?.value || "naturalness"), note: String(noteInput?.value || "") };
    const nextMap = { ...(state.workshopDraftByKey || {}), [draftKey]: nextDraft };
    if (typeof state.store?.setState === "function") state.store.setState({ workshopDraftByKey: nextMap }, "workshop");
    else state.workshopDraftByKey = nextMap;
    try { globalThis.sessionStorage?.setItem("ekovoz_workshop_draft_v1", JSON.stringify(nextMap)); } catch { }
  };

  const syncPreview = () => syncWorkshopBeforeAfterPreview(targetDoc, getEl, oldInput?.value || "", newInput?.value || "", state?.uiLocale || "es");
  if (newInput) {
    if (String(newInput.value || "").trim() && String(newInput.value || "").trim() !== String(oldInput?.value || "").trim()) syncPreview();
    if (typeof newInput.addEventListener === "function" && !newInput._wshInputBound) {
      newInput._wshInputBound = true;
      const onNewInput = () => { saveDraftState(); syncPreview(); showNotice(""); };
      newInput.addEventListener("input", onNewInput);
      newInput.addEventListener("change", onNewInput);
    }
  }
  if (reasonSel && !reasonSel._wshReasonBound && typeof reasonSel.addEventListener === "function") { reasonSel._wshReasonBound = true; reasonSel.addEventListener("change", saveDraftState); }
  if (noteInput && !noteInput._wshNoteBound && typeof noteInput.addEventListener === "function") {
    noteInput._wshNoteBound = true;
    noteInput.addEventListener("input", saveDraftState);
    noteInput.addEventListener("change", saveDraftState);
  }
  if (contextCard && !contextCard._wshCtxBound && typeof contextCard.addEventListener === "function") {
    contextCard._wshCtxBound = true;
    contextCard.addEventListener("click", (ev) => { const sId = ev?.target?.closest?.("[data-review-keyword-strong]")?.getAttribute?.("data-review-keyword-strong"); if (sId) state.activeStrongId = String(sId).toUpperCase(); });
  }
  if (approveBtn && !approveBtn._wshApproveBound && typeof approveBtn.addEventListener === "function") {
    approveBtn._wshApproveBound = true;
    approveBtn.addEventListener("click", () => {
      const nextItems = enqueueWorkshopApproval({ lang: activeLang, ref: osis, strongId: state.activeStrongId || "", oldText: oldInput?.value || "" });
      approveBtn.setAttribute?.("aria-pressed", "true");
      approveBtn.textContent = isEn ? "Added: Sounds clear" : "Agregado: Se entiende claro";
      state.refreshWorkshopSubmitTray?.(isEn ? `Added confirmation for ${osis}. Open «3. Send» when finished.` : `Confirmación de ${osis} agregada. Abre «3. Enviar» cuando termines.`);
      syncWorkshopTabBadgeCounts(state, targetDoc, getEl, nextItems);
    });
  }

  if (addBtn && typeof addBtn.addEventListener === "function" && !addBtn._wshAddBound) {
    addBtn._wshAddBound = true;
    addBtn.addEventListener("click", () => {
      const res = enqueueWorkshopSuggestion({
        lang: activeLang,
        ref: osis,
        strongId: state.activeStrongId || "",
        oldText: oldInput?.value || "",
        newText: newInput?.value || "",
        reasonTag: reasonSel?.value || "naturalness",
        note: noteInput?.value || "",
        uiLocale: state?.uiLocale || "es",
      });
      if (!res.ok) {
        showNotice(res.error?.message || validateWorkshopProposalInput({ oldText: oldInput?.value, newText: newInput?.value, uiLocale: state?.uiLocale }).message);
        return;
      }
      showNotice(isEn ? `Added suggestion for ${osis} to tab «3. Send».` : `Propuesta de ${osis} agregada a «3. Enviar».`);
      state.refreshWorkshopSubmitTray?.("");
      ctx.renderViewportFromState?.(targetDoc);
    });
  }

  const queueHost = getEl?.("cascadeImpactPreviewList", targetDoc);
  if (queueHost && typeof queueHost.addEventListener === "function" && !queueHost._wshQueueBound) {
    queueHost._wshQueueBound = true;
    queueHost.addEventListener("click", async (ev) => {
      const filterBtn = ev?.target?.closest?.("[data-celf-rung-filter]");
      if (filterBtn) {
        state.activeCelfRung = filterBtn.getAttribute("data-celf-rung-filter") || "ALL";
        await hydrateImproveDrawerPanel(ctx);
        return;
      }
      const refBtn = ev?.target?.closest?.("[data-ladder-ref]");
      const refStr = refBtn?.getAttribute?.("data-ladder-ref");
      if (refStr && typeof navigate === "function") {
        const m = String(refStr).match(/^([A-Z0-9]+)\.(\d+)(?:\.(\d+))?/i);
        if (m) {
          await navigate({ book: m[1].toUpperCase(), chapter: Number(m[2]) || 1, verse: Number(m[3]) || 1 }, targetDoc);
          hydrateBookAndChapterSelectors?.(targetDoc);
          switchSubtab?.("patch");
        }
      }
    });
  }

  const submitHost = getEl?.("tallerArtifactsCatalog", targetDoc);
  if (submitHost && typeof submitHost.addEventListener === "function" && !submitHost._wshSubmitBound) {
    submitHost._wshSubmitBound = true;
    submitHost.addEventListener("click", async (ev) => {
      const removeBtn = ev?.target?.closest?.("[data-remove-tray-id]");
      if (removeBtn) {
        removeWorkshopTrayItem(removeBtn.getAttribute("data-remove-tray-id"));
        state.refreshWorkshopSubmitTray?.("");
        ctx.renderViewportFromState?.(targetDoc);
        return;
      }
      const btn = ev?.target?.closest?.("button");
      if (!btn) return;
      const trayItems = loadWorkshopTray();
      const batch = buildCommunityReviewBatch({ lang: state.lang || "es", uiLocale: state.uiLocale || "es", items: trayItems });

      if (btn.id === "btnClearWorkshopTray") {
        clearWorkshopTray();
        state.refreshWorkshopSubmitTray?.(isEn ? "Local drafts cleared." : "Borradores borrados de este dispositivo.");
        ctx.renderViewportFromState?.(targetDoc);
        return;
      }
      if (btn.id === "btnCopyWorkshopBatch") {
        const summary = formatWorkshopBatchHumanText(batch, state.uiLocale || "es");
        await navigator?.clipboard?.writeText?.(summary).catch(() => { });
        state.refreshWorkshopSubmitTray?.(isEn ? "Summary copied. Paste it in your preferred channel." : "Resumen copiado. Pégalo en tu canal seguro preferido.");
        return;
      }
      if (btn.id === "btnDownloadWorkshopBatch") {
        const jsonText = serializeWorkshopBatchJson(batch);
        if (typeof Blob !== "undefined" && URL?.createObjectURL && targetDoc?.createElement) {
          const a = targetDoc.createElement("a");
          a.href = URL.createObjectURL(new Blob([jsonText], { type: "application/json" }));
          a.download = `ekovoz-review-${batch.lang}.json`;
          a.click?.();
        }
        state.refreshWorkshopSubmitTray?.(isEn ? "Batch file saved." : "Archivo de revisión descargado.");
        return;
      }
      if (btn.id === "btnSubmitWorkshopBatch") {
        const res = await submitWorkshopBatch({ endpoint: WORKSHOP_INBOX_DEFAULT_ENDPOINT, batch });
        state.refreshWorkshopSubmitTray?.(res.ok
          ? (isEn ? "Received anonymously for community triage. Thank you!" : "Enviado de forma anónima a revisión comunitaria. ¡Gracias!")
          : (isEn ? "Direct relay unavailable offline. Use «Copy summary» or «Save file (.json)» above; your drafts were kept." : "El buzón directo no está disponible sin red aquí. Usa «Copiar resumen» o «Guardar archivo (.json)»; tus aportes siguen a salvo."));
      }
    });
  }
}
