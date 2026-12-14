// ============================================================================
// web/mostrador/felices_stage_controller.js — Escenario Focal de Los Felices
// Extraído desde costura LCOM4 ∂(C)=0 (`D8-R3` + `D6-R3`):
// - `bindFelicesStageEvents` sin listener legado duplicado en `#footerContactBtn`.
// - `renderLocalizedFelicesPlateCardHtml` para láminas tipográficas multilingües (`bn-BD`, `ar`, etc.).
// ============================================================================

import {
  nextPlate,
  nextSlide,
  openActivePlateZoom,
  openModal,
  closeModal,
  prevPlate,
  prevSlide,
  printActivePlate,
  registerPlateCoordinateListener,
  resolvePlateForBibleCoordinate,
  setActivePlateIndex,
  setSlide,
  syncFelicesWithCorpusLang,
  updateDownloadLinks,
  updateFocalPlate,
  updateUI,
} from "../i18n_ui.js";
import { BIBLE_CONSTANTS } from "../bible_constants.js";
import { escapeHtml } from "./bridge_and_chapter.js";
import { resolveFelicesDichaCoordinate } from "./evangelios.js";
import { parseBiblicalCoordinateReference } from "./reference.js";

/**
 * Compone una lámina tipográfica SVG/HTML nativa para idiomas distintos de `es` (`bn-BD`, `ar`, `hi`, `stp`, `en`)
 * evitando mostrar JPGs con tipografía española quemada dentro de la cuota de 403 KB en `web/`.
 */
export function renderLocalizedFelicesPlateCardHtml({
  plateIndex = 1,
  totalPlates = 27,
  lang = "en",
  uiLocale = "es",
  verseText = "",
  refLabel = "",
  dir = "ltr",
} = {}) {
  const cleanLang = String(lang || "en").trim();
  const cleanUi = String(uiLocale || cleanLang || "es").trim().toLowerCase();
  const baseUi = cleanUi.split("-")[0];
  const cleanDir = dir === "rtl" ? "rtl" : "ltr";
  const PLATE_WORDS = {
    es: "Lámina", pt: "Lâmina", fr: "Planche", it: "Tavola", tr: "Levha", id: "Lembar",
    ar: "لوحة", fa: "لوحه", ur: "لوح", bn: "পাতা", hi: "पत्र", npi: "पत्र",
    ja: "図版", ko: "도판", zh: "图版", ru: "Лист", mya: "ပုံ", lao: "ຮູບ", vie: "Tranh", sw: "Ukurasa", hau: "Shafi",
  };
  const plateWord = (cleanLang.toLowerCase().startsWith("bn") || baseUi === "bn")
    ? "পাতা"
    : (PLATE_WORDS[cleanUi] || PLATE_WORDS[baseUi] || "Plate");
  const badgeLang = cleanLang.toUpperCase();
  return (
    `<article class="felices-localized-plate-card is-unoccluded" data-hides-overlay-duplicate="true" lang="${escapeHtml(cleanLang)}" dir="${cleanDir}" data-localized-plate="${Number(plateIndex) || 1}" data-plate-lang="${escapeHtml(cleanLang)}">` +
    `<div class="felices-localized-plate-top">` +
    `<svg class="felices-localized-crest" viewBox="0 0 64 20" aria-hidden="true">` +
    `<line x1="2" y1="10" x2="22" y2="10" stroke="currentColor" stroke-width="1.2" />` +
    `<circle cx="32" cy="10" r="4" fill="none" stroke="currentColor" stroke-width="1.4" />` +
    `<line x1="42" y1="10" x2="62" y2="10" stroke="currentColor" stroke-width="1.2" />` +
    `</svg>` +
    `<span class="felices-localized-plate-meta uls-badge is-active-lang" data-active-lang-pill="true"><bdi>${escapeHtml(plateWord)} ${Number(plateIndex) || 1} / ${Number(totalPlates) || 27} · ${escapeHtml(badgeLang)}</bdi></span>` +
    `</div>` +
    `<blockquote class="felices-localized-plate-verse">${escapeHtml(verseText || "")}</blockquote>` +
    `<footer class="felices-localized-plate-ref">${escapeHtml(refLabel || "")}</footer>` +
    `</article>`
  );
}

/**
 * Enlaza el visor focal de *Los Felices* (27 láminas, 12 dichas, carrusel, modales y puente a La Biblia).
 */
export function bindFelicesStageEvents(ctx = {}) {
  const {
    state,
    targetDoc,
    getEl,
    navigate,
    switchWork,
    transitionSheet,
    hydrateBookAndChapterSelectors,
    updateCompassTriggerDom,
    syncLifeTrailsActiveState,
    syncUrlFromState,
    hydrateStudyDrawer,
    hydrateImproveDrawer,
    hydratePrintDrawerPanels,
    hydrateShareAndAuditDrawer,
  } = ctx;

  const syncFelicesCoverAndCtaContext = (coordPlateIndex) => {
    const plateIdx = Number(coordPlateIndex ?? state.activePlateIndex ?? 1);
    const baseLang = String(state.lang || "es").split("-")[0].toLowerCase();
    const isCoverPlate = plateIdx === 1 && baseLang === "es";
    const hideSpanishCoverImg = plateIdx === 1 && baseLang !== "es";
    const felicesSec = getEl("felicesSovereignSection", targetDoc);
    if (felicesSec && state.activeWork === "felices") {
      felicesSec.hidden = false;
      felicesSec.removeAttribute?.("hidden");
    }
    const frame = getEl("focalPlateFrame", targetDoc);
    const img = getEl("focalPlateImg", targetDoc);
    const locArt = getEl("focalPlateLocalizedArt", targetDoc);
    const locCard = getEl("focalLocalizedPlateCard", targetDoc);
    if (frame) {
      frame.hidden = false;
      frame.removeAttribute?.("hidden");
    }
    if (img) {
      if (hideSpanishCoverImg) {
        img.hidden = true;
        img.setAttribute?.("hidden", "");
      } else {
        img.hidden = false;
        img.removeAttribute?.("hidden");
        img.src = `assets/felices/plates/${String(plateIdx).padStart(2, "0")}.jpg`;
      }
    }
    for (const el of [frame, img]) {
      if (!el?.setAttribute || !el?.removeAttribute) continue;
      if (isCoverPlate) el.setAttribute("data-plate-cover", "true");
      else el.removeAttribute("data-plate-cover");
    }
    for (const dlId of ["linkSheets", "linkBooklet"]) {
      getEl(dlId, targetDoc)?.setAttribute?.("data-cta-balanced", "true");
    }
    const targetLocHost = locArt || locCard;
    if (targetLocHost) {
      if (hideSpanishCoverImg) {
        const dir = /^(ar|fa|ur|he|syc)$/i.test(baseLang) ? "rtl" : "ltr";
        targetLocHost.innerHTML = renderLocalizedFelicesPlateCardHtml({
          plateIndex: plateIdx,
          totalPlates: Number(BIBLE_CONSTANTS?.FELICES_PLATES_COUNT) || 27,
          lang: state.lang || baseLang,
          uiLocale: state.uiLocale || baseLang,
          dir,
        });
        targetLocHost.hidden = false;
        targetLocHost.removeAttribute?.("hidden");
      } else {
        targetLocHost.hidden = true;
        targetLocHost.setAttribute?.("hidden", "");
      }
    }
    if (locCard && locArt && locCard !== targetLocHost) {
      locCard.hidden = true;
      locCard.setAttribute?.("hidden", "");
    }
    const drawersHost = getEl("sovereignGlobalDrawersHost", targetDoc);
    if (drawersHost?.setAttribute && drawersHost?.removeAttribute) {
      if (state.activeWork === "felices") drawersHost.setAttribute("data-work-context", "felices");
      else drawersHost.removeAttribute("data-work-context");
    }
  };
  const felicesSec = getEl("felicesSovereignSection", targetDoc);
  if (felicesSec) {
    felicesSec.setAttribute?.("data-desktop-fold-compact", "true");
    felicesSec.setAttribute?.("data-pdf-above-fold", "true");
    felicesSec.removeAttribute?.("data-pdf-routed-to-print");
  }
  const pdfGrp = felicesSec?.querySelector?.(".felices-pdf-download-group");
  if (pdfGrp) {
    pdfGrp.hidden = false;
    pdfGrp.removeAttribute?.("hidden");
    pdfGrp.removeAttribute?.("data-routed-to-print");
  }
  syncFelicesCoverAndCtaContext(state.activePlateIndex);

  registerPlateCoordinateListener(async (coord) => {
    if (!coord) return;
    state.activePlateIndex = coord.plateIndex;
    syncFelicesCoverAndCtaContext(coord.plateIndex);
    if (coord.dichaIndex) state.activeDichaIndex = coord.dichaIndex;
    if (state.activeWork === "felices") {
      if (coord.book) state.book = coord.book;
      if (coord.chapter) state.chapter = coord.chapter;
      if (coord.verse) state.verse = coord.verse;
    }
    hydrateBookAndChapterSelectors(targetDoc);
    updateCompassTriggerDom(targetDoc);
    syncLifeTrailsActiveState(targetDoc);
    syncUrlFromState(targetDoc, { push: false });
    if (state.activeSheet === "study") {
      await hydrateStudyDrawer(targetDoc);
    } else if (state.activeSheet === "field") {
      await hydrateImproveDrawer(targetDoc);
    } else if (state.activeSheet === "print") {
      hydratePrintDrawerPanels(targetDoc);
    } else if (state.activeSheet === "share") {
      hydrateShareAndAuditDrawer(targetDoc);
    }
  });

  const focalFrame = getEl("focalPlateFrame", targetDoc);
  if (focalFrame && typeof focalFrame.addEventListener === "function") {
    focalFrame.addEventListener("click", () => openActivePlateZoom(targetDoc));
  }
  const btnOpenPreview = getEl("btnOpenPreviewCarousel", targetDoc);
  if (btnOpenPreview && typeof btnOpenPreview.addEventListener === "function") {
    btnOpenPreview.addEventListener("click", () => openModal("previewModal", targetDoc));
  }
  const btnPrevP = getEl("btnPrevPlate", targetDoc);
  if (btnPrevP && typeof btnPrevP.addEventListener === "function") {
    btnPrevP.addEventListener("click", () => prevPlate(targetDoc));
  }
  const btnNextP = getEl("btnNextPlate", targetDoc);
  if (btnNextP && typeof btnNextP.addEventListener === "function") {
    btnNextP.addEventListener("click", () => nextPlate(targetDoc));
  }
  const btnPrintP = getEl("btnPrintPlate", targetDoc);
  if (btnPrintP && typeof btnPrintP.addEventListener === "function") {
    btnPrintP.addEventListener("click", () => printActivePlate());
  }
  for (const dlId of ["linkSheets", "linkBooklet"]) {
    const dlLink = getEl(dlId, targetDoc);
    if (dlLink && typeof dlLink.addEventListener === "function") {
      dlLink.addEventListener("click", async (e) => {
        const href = String(dlLink.getAttribute?.("href") || dlLink.href || "");
        if (!href.startsWith("dist/") || typeof globalThis.fetch !== "function") return;
        e.preventDefault?.();
        let reachable = false;
        try {
          const headRes = await globalThis.fetch(href, { method: "HEAD" });
          reachable = Boolean(headRes?.ok);
        } catch {
          reachable = false;
        }
        if (reachable && typeof globalThis.window?.open === "function") {
          globalThis.window.open(href, "_blank", "noopener");
          return;
        }
        const toastEl = getEl("toastNotification", targetDoc);
        if (toastEl) {
          const isEn = String(state?.uiLocale || state?.lang || "es").toLowerCase().startsWith("en");
          toastEl.textContent = isEn
            ? "Offline standalone build: opening local print view"
            : "Modo web autónomo: abriendo vista local de impresión";
          toastEl.classList?.add?.("show");
        }
        printActivePlate();
      });
    }
  }
  const foldTrig = getEl("foldGuideTrigger", targetDoc);
  if (foldTrig && typeof foldTrig.addEventListener === "function") {
    foldTrig.addEventListener("click", () => {
      const isEnFold = String(state?.uiLocale || state?.lang || "es").toLowerCase().startsWith("en");
      let foldDlg = getEl("felicesFoldGuideDialog", targetDoc);
      if (!foldDlg && targetDoc?.createElement && targetDoc?.body?.appendChild) {
        foldDlg = targetDoc.createElement("dialog");
        foldDlg.id = "felicesFoldGuideDialog";
        foldDlg.setAttribute("aria-label", isEnFold ? "How to Print and Fold" : "Cómo Imprimir y Doblar");
        foldDlg.innerHTML =
          `<div class="modal-header">` +
          `<h3 class="modal-title">${isEnFold ? "How to Print and Fold" : "Cómo Imprimir y Doblar"}</h3>` +
          `<button type="button" class="modal-close" id="btnCloseFelicesFoldDialog" aria-label="${isEnFold ? "Close" : "Cerrar"}">✕</button>` +
          `</div>` +
          `<div class="support-dialog-body ek-stack-sm">` +
          `<p><strong>${isEnFold ? "1. Print double-sided" : "1. Imprime frente y vuelta"}</strong><br>${isEnFold ? "In your printer settings, select Double-sided flipping on the short edge." : "En tu impresora, activa «Doble cara» volteando por el borde corto."}</p>` +
          `<p><strong>${isEnFold ? "2. Fold in half" : "2. Dobla a la mitad"}</strong><br>${isEnFold ? "Stack all printed pages in order and fold them together along the center." : "Junta todas las hojas impresas en orden y pliégalas juntas por el centro."}</p>` +
          `<p><strong>${isEnFold ? "3. Staple on spine" : "3. Engrapa en el lomo"}</strong><br>${isEnFold ? "Apply 2 staples along the center fold. Ready to color!" : "Aplica 2 grapas en el pliegue central. ¡Listo para colorear!"}</p>` +
          `<button type="button" class="btn-modal-action" id="btnDismissFelicesFoldDialog">${isEnFold ? "Got it" : "Entendido"}</button>` +
          `</div>`;
        targetDoc.body.appendChild(foldDlg);
        const closeFold = () => {
          if (typeof foldDlg.close === "function") foldDlg.close();
          else foldDlg.open = false;
        };
        getEl("btnCloseFelicesFoldDialog", targetDoc)?.addEventListener?.("click", closeFold);
        getEl("btnDismissFelicesFoldDialog", targetDoc)?.addEventListener?.("click", closeFold);
      }
      if (foldDlg) {
        if (typeof foldDlg.showModal === "function") {
          try { if (!foldDlg.open) foldDlg.showModal(); } catch { foldDlg.open = true; }
        } else {
          foldDlg.open = true;
        }
      }
    });
  }
  const felPlateSel = getEl("felicesPlateSelect", targetDoc);
  const felDichaSel = getEl("felicesDichaSelect", targetDoc);
  felPlateSel?.setAttribute?.("data-selector-unified", "true");
  felDichaSel?.setAttribute?.("data-selector-unified", "true");
  if (felPlateSel && typeof felPlateSel.addEventListener === "function") {
    felPlateSel.addEventListener("change", (e) => {
      const maxPlates = Number(BIBLE_CONSTANTS?.FELICES_PLATES_COUNT) || 27;
      const pIdx = Math.max(1, Math.min(maxPlates, Number(e?.target?.value || felPlateSel.value) || 24));
      setActivePlateIndex(pIdx, targetDoc);
      if (felDichaSel && felDichaSel.value) state.activeDichaIndex = Number(felDichaSel.value) || state.activeDichaIndex || 1;
    });
  }
  if (felDichaSel && typeof felDichaSel.addEventListener === "function") {
    felDichaSel.addEventListener("change", (e) => {
      const dIdx = Math.max(1, Math.min(12, Number(e?.target?.value || felDichaSel.value) || 1));
      state.explicitPlateRequested = false;
      state.activeDichaIndex = dIdx;
      const dCoord = resolveFelicesDichaCoordinate(dIdx);
      if (dCoord) {
        state.book = dCoord.book;
        state.chapter = dCoord.chapter;
        state.verse = dCoord.verse;
        const pIdx = resolvePlateForBibleCoordinate(dCoord.book, dCoord.chapter, dCoord.verse);
        setActivePlateIndex(pIdx, targetDoc);
      }
    });
  }
  const btnFelOpenBib = getEl("btnFelicesOpenInBible", targetDoc);
  if (btnFelOpenBib && typeof btnFelOpenBib.addEventListener === "function") {
    btnFelOpenBib.addEventListener("click", async () => {
      const rawOsis =
        btnFelOpenBib.getAttribute?.("data-felices-osis") ||
        `${state.book}.${state.chapter}.${state.verse}`;
      const parsed = parseBiblicalCoordinateReference(rawOsis);
      await switchWork("biblia", targetDoc);
      if (parsed && parsed.bookCode) {
        await navigate(
          {
            book: parsed.bookCode,
            chapter: parsed.chapter || 1,
            verse: parsed.verse || 1,
          },
          targetDoc,
        );
        hydrateBookAndChapterSelectors(targetDoc);
      }
    });
  }
  for (const [closeBtnId, modalId] of [
    ["previewModalCloseBtn", "previewModal"],
    ["btnPreviewClose", "previewModal"],
    ["plateModalCloseBtn", "plateModal"],
    ["btnPlateClose", "plateModal"],
  ]) {
    const cBtn = getEl(closeBtnId, targetDoc);
    if (cBtn && typeof cBtn.addEventListener === "function") {
      cBtn.addEventListener("click", () => closeModal(modalId, targetDoc));
    }
  }
  const cPrev = getEl("carouselPrevBtn", targetDoc);
  if (cPrev && typeof cPrev.addEventListener === "function") {
    cPrev.addEventListener("click", () => prevSlide(targetDoc));
  }
  const cNext = getEl("carouselNextBtn", targetDoc);
  if (cNext && typeof cNext.addEventListener === "function") {
    cNext.addEventListener("click", () => nextSlide(targetDoc));
  }
  for (const [pillId, slideIdx] of [
    ["termPill_1", 0],
    ["termPill_2", 1],
    ["termPill_3", 2],
  ]) {
    const pEl = getEl(pillId, targetDoc);
    if (pEl && typeof pEl.addEventListener === "function") {
      pEl.addEventListener("click", () => setSlide(slideIdx, targetDoc));
    }
  }
}
