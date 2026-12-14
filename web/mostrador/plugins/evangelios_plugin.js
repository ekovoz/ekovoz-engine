// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D09-HIG17 | plugins/evangelios_plugin.js]
// WorkPlugin real para *Evangelios V2* (renderEvangeliosPrintSheetHtml 2-pass WASM,
// Solo este encuentro, 4N >= 7.8pt, STUDY_LAYER_V21 OFF y cierre mutuo con Aa).
// ============================================================================

import { renderEvangeliosPrintSheetHtml } from "../evangelios_v2_print_sheet.js";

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

export function createEvangeliosWorkPlugin({ defaultStageMount } = {}) {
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
              const { runEvangeliosWasmExport } = await import("../evangelios_v2_wasm_export.js");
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
