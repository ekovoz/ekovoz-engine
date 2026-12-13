// ============================================================================
// web/mostrador/work_shell_router.js — Unified 3-Work Shell & Action Router
// Single declarative routing across biblia | felices | evangelios (`SLICE-HIG4-A09`).
// ============================================================================

import {
  WORK_REGISTRY,
  normalizeStudioTab,
  resolvePublicOrPreviewWork,
  resolveWorkSurfaceContract,
} from "./projection_contract.js";
import { getWorkPlugin, listWorkPlugins } from "./work_plugins.js";

/**
 * Resolves work descriptor safely from WorkPlugin registry without branching across modules.
 */
export function resolveWorkShellDescriptor(workId = "biblia", state = {}) {
  const safeWork = resolvePublicOrPreviewWork(workId, state);
  const base = WORK_REGISTRY[safeWork] || WORK_REGISTRY.biblia;
  const plugin = getWorkPlugin(safeWork);
  return plugin ? { ...base, plugin } : base;
}

function listRegisteredWorks() {
  const pluginWorks = listWorkPlugins();
  return pluginWorks.length > 0 ? pluginWorks : Object.values(WORK_REGISTRY);
}

/**
 * Projects unified header toolbar & work tab states into the DOM.
 */
export function projectUnifiedHeaderActions(state = {}, targetDoc = null, getEl = null) {
  const rootDoc = targetDoc || globalThis.document || null;
  if (!rootDoc && typeof getEl !== "function") return "biblia";
  const resolve = typeof getEl === "function" ? getEl : (id) => rootDoc?.getElementById?.(id) || null;
  const descriptor = resolveWorkShellDescriptor(state.activeWork, state);
  const workId = descriptor.workId;
  const contract = descriptor.surface || resolveWorkSurfaceContract(workId);
  const workTabsEl = resolve("sovereignWorkTabs");
  workTabsEl?.setAttribute?.("data-works-count", String(listRegisteredWorks().length));

  for (const [idKey, entry] of Object.entries(WORK_REGISTRY)) {
    const tabBtn = resolve(entry.tabButtonId);
    const secEl = resolve(entry.sectionId);
    const isActive = idKey === workId;
    if (tabBtn) {
      tabBtn.setAttribute?.("aria-selected", isActive ? "true" : "false");
    }
    if (secEl) {
      secEl.hidden = !isActive;
      secEl.setAttribute?.("data-active-work", isActive ? "true" : "false");
    }
  }

  const workActionsBar = resolve("sovereignWorkActions") || resolve("bibleProgressiveSheetDoors");
  if (workActionsBar) {
    const allowedDoors = new Set(contract.availableDoors || []);
    workActionsBar.hidden = allowedDoors.size === 0;
    workActionsBar.setAttribute?.("data-active-work", workId);
  }
  return workId;
}

/**
 * Handles work switching, unified Print routing (without cross-work Bible leaks),
 * and lazy Studio L2 modal invocation across all 3 works.
 */
export function resolveWorkShellRoute({
  state = {},
  targetDoc = null,
  getEl = null,
  switchWork = null,
  transitionSheet = null,
  openStudioLayer = null,
} = {}) {
  const rootDoc = targetDoc || globalThis.document;
  const resolve = typeof getEl === "function"
    ? getEl
    : (id) => rootDoc?.getElementById?.(id) || null;

  const dispatchWorkTab = async (rawWork) => {
    const desc = resolveWorkShellDescriptor(rawWork, state);
    if (typeof switchWork === "function") {
      await switchWork(desc.workId, rootDoc);
    }
    projectUnifiedHeaderActions({ ...state, activeWork: desc.workId }, rootDoc, resolve);
    const secEl = resolve(desc.sectionId);
    if (secEl && typeof secEl.scrollIntoView === "function") {
      try { secEl.scrollIntoView({ behavior: "auto", block: "start" }); } catch { }
    }
    try { resolve(desc.tabButtonId)?.focus?.({ preventScroll: true }); } catch { }
    return desc.workId;
  };

  const dispatchPrimaryPrint = async () => {
    const desc = resolveWorkShellDescriptor(state.activeWork, state);
    if (typeof transitionSheet === "function") {
      await transitionSheet("print", rootDoc);
      return `${desc.workId}-print-sheet`;
    }
    return "noop";
  };

  const dispatchStudioOpen = async (tab = "exegesis") => {
    if (typeof openStudioLayer === "function") {
      return openStudioLayer({ activeTab: tab });
    }
    if (typeof transitionSheet === "function") {
      await transitionSheet("study", rootDoc);
      return "fallback-study-sheet";
    }
    return null;
  };

  return Object.freeze({
    resolveWorkShellDescriptor: (workId) => resolveWorkShellDescriptor(workId, state),
    dispatchWorkTab,
    dispatchPrimaryPrint,
    dispatchStudioOpen,
    projectHeader: () => projectUnifiedHeaderActions(state, rootDoc, resolve),
  });
}

export function createLazyStudioOpener({ state, store, dataLayer: _dataLayer, doc, transitionSheet }) {
  return async ({ activeTab = state?.activeStudioTab || "observatory", redirect = false } = {}) => {
    const normTab = normalizeStudioTab(activeTab);
    if (state) {
      state.activeStudioTab = normTab;
      state.surfacePlane = "technical";
    }
    const lang = encodeURIComponent(state?.lang || "es");
    const work = encodeURIComponent(state?.activeWork || "biblia");
    const book = state?.book ? `&book=${encodeURIComponent(state.book)}` : "";
    const chapter = state?.chapter ? `&chapter=${encodeURIComponent(state.chapter)}` : "";
    const anchor =
      normTab === "workshop"
        ? "#validador"
        : normTab === "observatory"
          ? "#censo"
          : "#calibracion";
    const targetUrl = `datos/?work=${work}&lang=${lang}${book}${chapter}${anchor}`;
    if (redirect && doc?.defaultView?.location?.assign) {
      doc.defaultView.location.assign(targetUrl);
    }
    return {
      nonOcclusive: true,
      activeTab: normTab,
      activeSheet: null,
      redirectedTo: targetUrl,
      datosHref: targetUrl,
    };
  };
}

export function bindUnifiedHeaderSheetButtons({ targetDoc, getEl, sheetMap, transitionSheet, shellRouter }) {
  for (const [sheetKey, cfg] of Object.entries(sheetMap)) {
    const btn = getEl(cfg.buttonId, targetDoc);
    if (!btn || typeof btn.addEventListener !== "function") continue;
    btn.addEventListener("click", () => (sheetKey === "print" ? shellRouter.dispatchPrimaryPrint() : transitionSheet(sheetKey, targetDoc, { fromUser: true })));
  }
}
