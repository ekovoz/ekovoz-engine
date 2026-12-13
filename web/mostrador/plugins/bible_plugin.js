// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D02-HIG17 | plugins/bible_plugin.js]
// WorkPlugin adaptador declarativo de *La Biblia* (66 libros, 5 puertas L1).
// ============================================================================

export function createBibleWorkPlugin({ defaultStageMount } = {}) {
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
