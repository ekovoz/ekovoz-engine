// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D08-HIG17 | plugins/felices_plugin.js]
// WorkPlugin declarativo para *Los Felices* (27 láminas para colorear, PDF 1-clic).
// Expone las descargas PDF directamente en el escenario y oculta puertas incompatibles.
// ============================================================================

export function createFelicesWorkPlugin({ defaultStageMount } = {}) {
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
