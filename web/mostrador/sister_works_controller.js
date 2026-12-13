// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D8-R37 (8A) | sister_works_controller.js]
// web/mostrador/sister_works_controller.js — Controlador de Obras Hermanas (Los Felices + Evangelios V2)
// ============================================================================

import { parseBiblicalCoordinateReference } from "./reference.js";
import { WORK_REGISTRY, resolveWorkSurfaceContract } from "./projection_contract.js";
import { projectUnifiedHeaderActions } from "./work_shell_router.js";

/**
 * Sincroniza la visibilidad Harel XOR entre las 3 obras hermanas (`biblia`, `felices`, `evangelios`) (`D8-R37`).
 */
export function syncSisterWorksTabsDom(cleanWork = "biblia", getElFn) {
  if (typeof getElFn !== "function") return cleanWork;
  const contract = resolveWorkSurfaceContract(cleanWork);
  const workEntry = WORK_REGISTRY[contract.workId] || WORK_REGISTRY.biblia;
  const evaSec = getElFn("evangeliosSovereignSection");
  const drawersHost = getElFn("sovereignGlobalDrawersHost");

  projectUnifiedHeaderActions({ activeWork: workEntry.workId }, globalThis.document || null, getElFn);

  const isEv = workEntry.workId === "evangelios";
  for (const ctrlId of ["btnFontSerif", "btnFontSans", "btnScaleDown", "btnScaleUp", "toggleRollMode"]) {
    const ctrlEl = getElFn(ctrlId);
    if (ctrlEl) ctrlEl.hidden = false;
  }
  if (!isEv && typeof evaSec?._evaUnmount === "function") {
    evaSec._evaUnmount();
  }
  const hasDrawerAdapter = Array.isArray(contract.availableDoors) && contract.availableDoors.length > 0;
  const showGlobalDrawers =
    hasDrawerAdapter || Boolean(drawersHost?.getAttribute?.("data-inspector-open") === "true");
  if (drawersHost) {
    drawersHost.hidden = !showGlobalDrawers;
    drawersHost.setAttribute?.("data-active-work", showGlobalDrawers ? "true" : "false");
  }
  return workEntry.workId;
}

/**
 * Enlaza la cinta de perícopas de Biblia, tarjeta socrática de Los Felices e isla Evangelios V2.
 */
export function bindSisterWorksStageEvents(ctx = {}) {
  const {
    state,
    dataLayer,
    targetDoc,
    getEl,
    navigate,
    selectVerse,
    switchWork,
    hydrateBookAndChapterSelectors,
    syncActiveCorpusLabelDom,
    syncUrlFromState,
    t,
  } = ctx;

  const pericopesRibbon = getEl("bibleChapterPericopesRibbon", targetDoc);
  if (pericopesRibbon && typeof pericopesRibbon.addEventListener === "function") {
    pericopesRibbon.addEventListener("click", async (e) => {
      const synBtn = e?.target?.closest
        ? e.target.closest("[data-synoptic-jump]")
        : e?.target?.getAttribute?.("data-synoptic-jump")
          ? e.target
          : null;
      const synRef = synBtn?.getAttribute?.("data-synoptic-jump");
      if (synRef) {
        const parsedSyn = parseBiblicalCoordinateReference(synRef);
        if (parsedSyn && parsedSyn.bookCode) {
          await navigate(
            {
              book: parsedSyn.bookCode,
              chapter: parsedSyn.chapter || 1,
              verse: parsedSyn.verse || 1,
            },
            targetDoc,
          );
          hydrateBookAndChapterSelectors(targetDoc);
        }
        return;
      }
      const vBtn = e?.target?.closest
        ? e.target.closest("[data-pericope-verse]")
        : e?.target?.getAttribute?.("data-pericope-verse")
          ? e.target
          : null;
      const vNum = Number(vBtn?.getAttribute?.("data-pericope-verse"));
      if (Number.isFinite(vNum) && vNum >= 1) {
        await selectVerse(vNum, targetDoc);
      }
    });
  }

  let activeEvangeliosWorker = null;
  let activeEvangeliosReject = null;
  const dispatchEvangeliosWorker = async (job = {}, onProgress = null) => {
    if (typeof globalThis.Worker === "function" && typeof globalThis.window !== "undefined") {
      return new Promise((resolve, reject) => {
        const worker = new globalThis.Worker(new URL("./tanda_print_worker.js", import.meta.url), { type: "module" });
        activeEvangeliosWorker = worker;
        let settled = false;
        const done = (fn, val) => {
          if (settled) return;
          settled = true;
          if (activeEvangeliosWorker === worker) {
            activeEvangeliosWorker = null;
            activeEvangeliosReject = null;
          }
          try { worker.terminate(); } catch { /* Non-fatal */ }
          fn(val);
        };
        activeEvangeliosReject = (err) => done(reject, err);
        const jobId = `eva2-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
        worker.addEventListener("message", (ev) => {
          const d = ev?.data;
          if (d?.type === "evangelios-v2-progress") onProgress?.(d);
          else if (d?.type === "evangelios-v2-complete" || d?.type === "evangelios-v2-offline-notice") done(resolve, d);
          else if (d?.type === "tanda-error") done(reject, new Error(d.error || "Worker error"));
        });
        worker.addEventListener("error", (err) => done(reject, err?.error || new Error(err?.message || "Worker error")));
        worker.postMessage({ ...job, jobId });
      });
    }
    const workerMod = await import("./tanda_print_worker.js");
    return workerMod.runEvangeliosV2WorkerJob(job, onProgress);
  };

  const hydrateEvangeliosSection = async (_quarterFilter = "", weekOrEnc = state.evangeliosEncounterId || state.evangeliosWeekId || "") => {
    const evSec = getEl("evangeliosSovereignSection", targetDoc);
    if (!evSec) return null;
    if (typeof evSec._evaUnmount === "function") evSec._evaUnmount();
    const hostEl = getEl("evangeliosV2Host", targetDoc) || evSec;
    const activeEvLang = String(state.lang || state.evangeliosLang || "es").trim() || "es";
    state.evangeliosLang = activeEvLang;

    const initialWeekExplicit = String(
      weekOrEnc && weekOrEnc !== "work"
        ? weekOrEnc
        : state.evangeliosWeekId && state.evangeliosWeekId !== "work"
          ? state.evangeliosWeekId
          : "",
    );
    const resolvedCatalog = (state.offlinePacksCatalog?.packs ? state.offlinePacksCatalog : null)
      || dataLayer.getHydratedOfflinePacksCatalog?.()
      || (state.catalog?.packs ? state.catalog : null);
    const [{ mountEvangeliosV2Stage }, { renderEvangeliosPrintSheetHtml }] = await Promise.all([
      import("./evangelios_v2_boot.js"),
      import("./evangelios_v2_print_sheet.js"),
    ]);
    state.renderEvangeliosPrintSheetHtml = renderEvangeliosPrintSheetHtml;
    const mounted = await mountEvangeliosV2Stage({
      rootEl: hostEl,
      doc: targetDoc,
      dataLayer,
      dispatchWorker: dispatchEvangeliosWorker,
      lang: activeEvLang,
      uiLocale: state.uiLocale || "es",
      hostedShell: true,
      fontPt: Number(state.fontSizePt) >= 13 ? 13 : 11.5,
      initialEncounterId: state.evangeliosEncounterId || (/^(mrk|mat|luk|jhn)-/i.test(initialWeekExplicit) ? initialWeekExplicit : ""),
      initialWeek: initialWeekExplicit,
      catalog: resolvedCatalog,
      t: typeof t === "function" ? t : null,
      onRouteChange: ({ lang: rLang, encounterId = "", weekId = "", startRef = "", otRef = "", echoLabel = "", echoText = "", push = true } = {}) => {
        if (rLang) {
          state.lang = String(rLang);
          state.evangeliosLang = String(rLang);
        }
        state.evangeliosEncounterId = String(encounterId || "");
        state.evangeliosWeekId = String(weekId || "");
        if (startRef) {
          state.evangeliosAnchorRef = String(startRef);
          const parsedStart = parseBiblicalCoordinateReference(startRef);
          if (parsedStart?.bookCode) {
            state.book = parsedStart.bookCode;
            state.chapter = parsedStart.chapter || 1;
            state.verse = parsedStart.verse || 1;
          }
        }
        state.evangeliosEchoRef = String(otRef || "");
        state.evangeliosEchoLabel = String(echoLabel || "");
        syncUrlFromState?.(targetDoc, { push: Boolean(push) });
      },
      onChangeLang: async (newLang, targetEnc = "") => {
        const nextL = String(newLang || "").trim();
        if (!nextL || (nextL === state.lang && !targetEnc)) return;
        state.lang = nextL;
        state.evangeliosLang = nextL;
        state.evangeliosEncounterId = String(targetEnc || "");
        state.evangeliosWeekId = "";
        const sel = getEl("bibleSelectLang", targetDoc);
        if (sel) sel.value = nextL;
        syncActiveCorpusLabelDom?.(targetDoc);
        syncUrlFromState?.(targetDoc, { push: true });
        await hydrateEvangeliosSection("", state.evangeliosEncounterId);
      },
      onOpenBible: async (refStr) => {
        const parsed = parseBiblicalCoordinateReference(refStr);
        if (parsed?.bookCode) {
          await switchWork("biblia", targetDoc);
          await navigate(
            { book: parsed.bookCode, chapter: parsed.chapter || 1, verse: parsed.verse || 1 },
            targetDoc,
          );
          hydrateBookAndChapterSelectors(targetDoc);
        }
      },
    });
    state.dispatchEvangeliosWorker = dispatchEvangeliosWorker;
    state.evangeliosStageSession = {
      hostedShell: true,
      lang: activeEvLang,
      getState: () => mounted?.getState?.() || null,
      getPrintContext: () => mounted?.getPrintContext?.() || null,
      paint: () => mounted?.paint?.(),
      dispatchWorker: dispatchEvangeliosWorker,
    };
    evSec._evaUnmount = () => {
      const pendingReject = activeEvangeliosReject;
      activeEvangeliosReject = null;
      if (activeEvangeliosWorker) {
        try { activeEvangeliosWorker.terminate(); } catch { /* Non-fatal */ }
        activeEvangeliosWorker = null;
      }
      pendingReject?.(new Error("ABORTED"));
      mounted?.unmount?.();
      if (state.evangeliosStageSession?.getState === mounted?.getState) {
        state.evangeliosStageSession = null;
      }
      evSec._evaUnmount = null;
    };
    return mounted;
  };

  state.hydrateEvangeliosSection = hydrateEvangeliosSection;
  return hydrateEvangeliosSection;
}

export { bindFelicesStageEvents } from "./felices_stage_controller.js";
