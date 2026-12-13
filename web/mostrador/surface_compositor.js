// ============================================================================
// web/mostrador/surface_compositor.js — Declarative Single-Source Surface Compositor
// Decisions D1-R2, D2-R2, D3-R2: zero inline style mutations, synchronous boot
// subtab delegation (eliminating Delta Hamming = 0), and ?mode=studio fold startup.
// ============================================================================

import { HAREL_SHEET_MAP } from "./bridge_and_chapter.js";
import { verifyArtifactProjectionClosure } from "./dom_projection_contracts.js";
import { acquireInertRegion, releaseInertRegion } from "./mobile_dock_and_overlay_guard.js";
import { resolvePluginSurfaceContract } from "./work_plugins.js";
import {
  EXCLUSIVE_VISIBILITY_SLOTS,
  SURFACE_SLOT_MANIFEST,
  isWorkVisible,
  projectStoreAttributesToDom,
  resolveActiveWorkDrawerContext,
  resolveDrawerChromePriority,
  resolvePublicOrPreviewWork,
  resolveWorkDrawerAdapter,
  syncStickyDrawerContextHeader
} from "./projection_contract.js";
import {
  DEFAULT_SUBTABS_BY_SHEET,
  closeSheet,
  isMobileSheetViewport,
  resolvePrimaryIntentGroup,
  setActiveIntent,
  setSheetSubtab,
  setSurfacePlane,
} from "./state_store.js";

/**
 * Monta de forma atomica una vista dentro de su contenedor asignado (`D1-R10`),
 * garantizando un unico dueno por ranura, orden determinista y cero inserciones paralelas huerfanas.
 */
export function mountSlotView(containerEl, { html = "", ownerId = "", orderIndex = null } = {}) {
  if (!containerEl) return false;
  if (typeof containerEl.setAttribute === "function") {
    if (ownerId) containerEl.setAttribute("data-slot-owner", String(ownerId));
    if (Number.isFinite(Number(orderIndex))) {
      containerEl.setAttribute("data-slot-order", String(Number(orderIndex)));
    }
  }
  if (typeof html === "string") {
    containerEl.innerHTML = html;
  }
  return true;
}

/**
 * Proyecta de forma sustractiva el manifiesto `(activeWork, activeSheet, activeSubtab)`
 * gobernando orden, dueno de ranura y adaptador de obra sin acumular duplicados (`D1-R10`, `D11-R10`).
 */
export function enforceSubtractiveSlotOwnership(state = {}, resolveEl) {
  const normalizedSheet =
    state.activeSheet === "improve"
      ? "field"
      : state.activeSheet === "vault" || state.activeSheet === "offline"
        ? "offline"
        : state.activeSheet || null;
  const activeSubtabs = state.activeSubtabBySheet || DEFAULT_SUBTABS_BY_SHEET;
  const activeSubtab = normalizedSheet
    ? activeSubtabs[normalizedSheet] || DEFAULT_SUBTABS_BY_SHEET[normalizedSheet] || (normalizedSheet === "share" || normalizedSheet === "offline" ? "main" : "")
    : "";
  const slotKey =
    normalizedSheet === "share"
      ? "share:main"
      : normalizedSheet === "offline"
        ? "offline:main"
        : normalizedSheet && activeSubtab
          ? `${normalizedSheet}:${activeSubtab}`
          : "";
  const spec = slotKey ? SURFACE_SLOT_MANIFEST[slotKey] || null : null;
  const workCtx = resolveActiveWorkDrawerContext(state);
  const workAdapter = resolveWorkDrawerAdapter(state);
  if (typeof resolveEl === "function") {
    const drawersHost = resolveEl("sovereignGlobalDrawersHost");
    if (drawersHost && typeof drawersHost.setAttribute === "function") {
      drawersHost.setAttribute("data-active-work", workCtx.activeWork);
      drawersHost.setAttribute("data-primary-slot", spec ? spec.primary : "");
      drawersHost.setAttribute("data-work-print-mode", workAdapter.printMode);
      drawersHost.setAttribute("data-work-share-target", workAdapter.shareTarget);
      drawersHost.setAttribute("data-visibility-slots", String(Object.keys(EXCLUSIVE_VISIBILITY_SLOTS).length));
    }
    if (spec && spec.primary) {
      const primaryEl = resolveEl(spec.primary);
      primaryEl?.setAttribute?.("data-slot-role", "primary");
      primaryEl?.setAttribute?.("data-slot-order", "0");
    }
    if (spec && Array.isArray(spec.slotOrder)) {
      spec.slotOrder.forEach((slotId, idx) => {
        const slotEl = resolveEl(slotId);
        if (slotEl && typeof slotEl.setAttribute === "function") {
          slotEl.setAttribute("data-slot-order", String(idx));
        }
      });
    }
  }
  return {
    activeWork: workCtx.activeWork,
    workAdapter,
    slotKey,
    primarySlot: spec ? spec.primary : null,
    collapsibleCount: spec ? spec.collapsibles.length : 0,
    slotOrder: spec?.slotOrder || [],
  };
}

const SUBTAB_GROUP_TO_SHEET = Object.freeze({
  study: "study",
  print: "print",
  workshop: "field",
  share: "share",
});

const SHEET_TO_SUBTAB_GROUP = Object.freeze({
  study: "study",
  print: "print",
  field: "workshop",
  share: "share",
});

/**
 * Pure projection of one Harel subtab group (`study`, `print`, `workshop`, `dosis`)
 * toggling `hidden`, `aria-selected`, `aria-pressed`, and `.is-active` without inline `style`.
 */
function resolveSubtabPanelVisibility(groupName, panel, activeSubtab) {
  const val = panel.getAttribute?.(`data-${groupName}-subtab-panel`);
  const hasPinnedStatus = panel.getAttribute?.("data-status-visible") === "true";
  const isIdleProgress =
    panel.id === "tandaWorkerProgressWrap" && panel.getAttribute?.("data-worker-active") !== "true";
  if (isIdleProgress) return false;
  return val === activeSubtab || hasPinnedStatus;
}

export function projectSubtabGroupToDom(rootDoc, groupName, activeSubtab) {
  if (!rootDoc || typeof rootDoc.querySelectorAll !== "function") {
    return { groupName, activeSubtab, toggledPanels: 0 };
  }
  const btnAttr = `data-${groupName}-subtab-btn`;
  const panelAttr = `data-${groupName}-subtab-panel`;

  for (const btn of Array.from(rootDoc.querySelectorAll(`[${btnAttr}]`))) {
    const val = btn.getAttribute?.(btnAttr);
    const isSelected = val === activeSubtab;
    btn.setAttribute?.("aria-selected", isSelected ? "true" : "false");
    btn.setAttribute?.("aria-pressed", isSelected ? "true" : "false");
    btn.classList?.toggle?.("is-active", isSelected);
  }

  let toggledPanels = 0;
  for (const panel of Array.from(rootDoc.querySelectorAll(`[${panelAttr}]`))) {
    const isVisible = resolveSubtabPanelVisibility(groupName, panel, activeSubtab);
    panel.hidden = !isVisible;
    toggledPanels += 1;
  }
  return { groupName, activeSubtab, toggledPanels };
}

/**
 * Synchronizes all 4 sheet subtab groups from `state.activeSubtabBySheet`.
 */
function projectAllSubtabsFromState(state = {}, rootDoc) {
  const bySheet = state.activeSubtabBySheet || DEFAULT_SUBTABS_BY_SHEET;
  const results = [];
  for (const [groupName, sheetId] of Object.entries(SUBTAB_GROUP_TO_SHEET)) {
    const subtab = bySheet[sheetId] || DEFAULT_SUBTABS_BY_SHEET[sheetId];
    results.push(projectSubtabGroupToDom(rootDoc, groupName, subtab));
  }
  return results;
}

/**
 * Projects active work, inspector openness, topbar pressed states, and sheet panels
 * strictly from `state` without inline `style.display` overrides or binary `techPlaneOn` dead zones.
 */
export function projectSurfaceLayoutFromState(state = {}, rootDoc, getEl) {
  if (!rootDoc) return false;
  const resolveEl =
    typeof getEl === "function"
      ? (id) => getEl(id, rootDoc)
      : (id) => (typeof rootDoc.getElementById === "function" ? rootDoc.getElementById(id) : null);

  projectStoreAttributesToDom(state, rootDoc);
  projectAllSubtabsFromState(state, rootDoc);
  const directTechControls = resolveEl("direct14Plus2TechControls");
  if (directTechControls) {
    directTechControls.hidden = false;
  }
  if (typeof rootDoc.querySelectorAll === "function") {
    for (const el of Array.from(rootDoc.querySelectorAll(".imposition-tech-prepress"))) {
      el.hidden = false;
    }
  }
  const rawSearch = String(rootDoc?.location?.search || "");
  const autoOpenDetails =
    Boolean(state?.autoOpenDetailsFromUrl) ||
    /[?&](?:layer=(?:study|workshop|studio)|mode=studio|plane=technical|debug=1|mode=lab)\b/i.test(rawSearch);
  const syncDetailsPlane = (selector) => {
    for (const det of Array.from(rootDoc.querySelectorAll(selector))) {
      if (det.tagName !== "DETAILS") continue;
      if (autoOpenDetails && !det.open) {
        det.open = true;
        det.setAttribute?.("data-auto-opened-by-tech", "1");
      } else if (!autoOpenDetails && det.getAttribute?.("data-auto-opened-by-tech") === "1") {
        det.open = false;
        det.removeAttribute?.("data-auto-opened-by-tech");
      }
    }
  };
  if (typeof rootDoc.querySelectorAll === "function") {
    syncDetailsPlane('[data-technical-plane="true"]');
    syncDetailsPlane('details[data-contextual-details="true"]');
  }

  const showEvangelios = isWorkVisible("evangelios", state);
  const activeWork = resolvePublicOrPreviewWork(state.activeWork, state);
  const workSections = {
    biblia: "bibleSovereignSection",
    felices: "felicesSovereignSection",
    evangelios: "evangeliosSovereignSection",
  };
  for (const [wKey, secId] of Object.entries(workSections)) {
    const el = resolveEl(secId);
    if (el) {
      el.hidden = wKey !== activeWork;
      el.setAttribute?.("data-active-work", wKey === activeWork ? "true" : "false");
    }
  }
  const tabEvEl = resolveEl("tabWorkEvangelios");
  if (tabEvEl) {
    tabEvEl.hidden = !showEvangelios;
    tabEvEl.setAttribute?.("aria-hidden", showEvangelios ? "false" : "true");
  }

  const normalizedSheet =
    state.activeSheet === "improve"
      ? "field"
      : state.activeSheet === "vault" || state.activeSheet === "offline"
        ? "offline"
        : state.activeSheet || null;
  const hasOpenSheet = Boolean(normalizedSheet && HAREL_SHEET_MAP[normalizedSheet]);
  const vp = resolveEl("bibleVerseViewport");
  if (vp) {
    vp.setAttribute?.("data-inspector-open", hasOpenSheet ? "true" : "false");
  }

  const viewWin = rootDoc?.defaultView;
  const isMobileEnv = viewWin ? isMobileSheetViewport(viewWin) : true;
  const isMobileModalOpen = Boolean(hasOpenSheet && state.mobileSheetOpen === true && isMobileEnv);

  const surfaceContract = resolvePluginSurfaceContract(activeWork);
  const allowedDoors = new Set(surfaceContract.availableDoors || surfaceContract.allowedSheets || []);
  const allowAnySheet = allowedDoors.size > 0;
  const effectiveOpenSheet = hasOpenSheet && allowedDoors.has(normalizedSheet);

  const drawersHost = resolveEl("sovereignGlobalDrawersHost");
  if (drawersHost) {
    const showDrawersHost = allowAnySheet || effectiveOpenSheet;
    drawersHost.hidden = !showDrawersHost;
    drawersHost.setAttribute?.("data-inspector-open", effectiveOpenSheet ? "true" : "false");
    drawersHost.setAttribute?.("data-intent-group", resolvePrimaryIntentGroup(state.activeIntent));
    drawersHost.setAttribute?.("data-chrome-audience", "orthogonal");
    if (isMobileModalOpen && effectiveOpenSheet) {
      drawersHost.setAttribute?.("role", "dialog");
      drawersHost.setAttribute?.("aria-modal", "true");
    } else {
      drawersHost.removeAttribute?.("role");
      drawersHost.removeAttribute?.("aria-modal");
    }
  }

  for (const bgId of [
    "sovereignTopBar",
    "sovereignWorkActions",
    "bibleProgressiveSheetDoors",
    "bibleSovereignSection",
    "felicesSovereignSection",
    "evangeliosSovereignSection",
    "siteGlobalFooter",
  ]) {
    const bgEl = resolveEl(bgId);
    if (!bgEl) continue;
    const isHeldBySheet = bgEl.getAttribute?.("data-inert-by-sheet") === "true";
    if (isMobileModalOpen && effectiveOpenSheet) {
      if (!isHeldBySheet) {
        acquireInertRegion(bgEl);
        bgEl.setAttribute?.("data-inert-by-sheet", "true");
      }
    } else if (isHeldBySheet) {
      releaseInertRegion(bgEl);
      bgEl.removeAttribute?.("data-inert-by-sheet");
    }
  }
  if (rootDoc?.body?.setAttribute) {
    rootDoc.body.setAttribute("data-inspector-open", effectiveOpenSheet ? "true" : "false");
    rootDoc.body.setAttribute("data-mobile-sheet-open", isMobileModalOpen && effectiveOpenSheet ? "true" : "false");
    const appPopOpen = Boolean(resolveEl("appearancePopover") && resolveEl("appearancePopover").hidden === false);
    const hasBlockingModal = Boolean(state.activeModal && state.activeModal !== "more");
    if ((isMobileModalOpen && effectiveOpenSheet) || hasBlockingModal || appPopOpen) {
      rootDoc.body.setAttribute("data-overlay-open", "true");
    } else if (!state.activeModal) {
      rootDoc.body.setAttribute("data-overlay-open", "false");
    }
  }

  const doorsBar = resolveEl("sovereignWorkActions") || resolveEl("bibleProgressiveSheetDoors");
  if (doorsBar) {
    doorsBar.hidden = allowedDoors.size === 0;
  }

  const activeSubtabs = state.activeSubtabBySheet || DEFAULT_SUBTABS_BY_SHEET;
  for (const [sheetKey, cfg] of Object.entries(HAREL_SHEET_MAP)) {
    const isDirect = effectiveOpenSheet && sheetKey === normalizedSheet;
    const isOpen = isDirect;
    const panel = resolveEl(cfg.panelId);
    const btn = resolveEl(cfg.buttonId);
    const priority = resolveDrawerChromePriority(sheetKey);
    if (panel) {
      panel.hidden = !isOpen;
    }
    if (btn) {
      btn.hidden = !allowedDoors.has(sheetKey);
      btn.setAttribute?.("data-open", isDirect ? "true" : "false");
      btn.setAttribute?.("aria-expanded", isDirect ? "true" : "false");
      btn.setAttribute?.("aria-pressed", isDirect ? "true" : "false");
      btn.setAttribute?.("data-chrome-priority", priority);
      btn.setAttribute?.("data-chrome-salience", isDirect ? "active" : "idle");
    }
  }

  const appBtn = resolveEl("btnAppearanceMenu");
  if (appBtn && typeof appBtn.textContent === "string") {
    appBtn.textContent = "Aa";
  }

  const appPop = resolveEl("appearancePopover");
  if (appPop && !appPop.hidden && (effectiveOpenSheet || (state.activeModal && state.activeModal !== "appearance"))) {
    appPop.hidden = true;
    resolveEl("btnAppearanceMenu")?.setAttribute?.("aria-expanded", "false");
    if (state.activeModal === "appearance") state.activeModal = null;
  }

  const lexHost = resolveEl("stpLexiconExplorerHost");
  if (lexHost) {
    const activeFieldSubtab = activeSubtabs.field || "patch";
    lexHost.hidden = !(
      String(state.lang || "").toLowerCase() === "stp" &&
      normalizedSheet === "field" &&
      activeFieldSubtab === "patch"
    );
  }

  const backdrop = resolveEl("mobileSheetBackdrop");
  if (backdrop) {
    backdrop.hidden = !isMobileModalOpen;
  }

  const closeSheetBtn = resolveEl("btnCloseMobileSheet");
  if (closeSheetBtn) {
    const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
    closeSheetBtn.setAttribute?.("aria-label", isEn ? "Close panel" : "Cerrar panel");
  }

  const resolvedState = hasOpenSheet ? { ...state, activeSheet: normalizedSheet } : { ...state, activeSheet: null };
  syncStickyDrawerContextHeader(resolvedState, resolveEl, rootDoc);
  enforceSubtractiveSlotOwnership(resolvedState, resolveEl);
  assertSlotVisibilityOwnership(rootDoc, resolvedState);
  return true;
}

/**
 * Registers synchronous root click delegation for all `[data-*-subtab-btn]` controls
 * during bootstrap (before any lazy sheet module import settles).
 */
function bindEarlySubtabDelegation({ store, state, doc, onSubtabChange } = {}) {
  if (!doc || typeof doc.addEventListener !== "function") return () => { };
  if (doc._r2SubtabDelegationBound) return doc._r2SubtabUnbind || (() => { });

  let lastSheetOpenerEl = null;
  const restoreSheetFocus = () => {
    const opener = lastSheetOpenerEl;
    lastSheetOpenerEl = null;
    if (opener && typeof opener.focus === "function") {
      try { opener.focus(); } catch { }
    }
  };

  const handleClick = (evt) => {
    const target = evt?.target;
    if (!target) return;

    const triggerMatch = Object.values(HAREL_SHEET_MAP).find(
      (cfg) => target.id === cfg.buttonId || Boolean(target.closest?.(`#${cfg.buttonId}`)),
    );
    if (triggerMatch) {
      lastSheetOpenerEl = target.closest?.(`#${triggerMatch.buttonId}`) || target;
      if (state && typeof state === "object") {
        state.userTouchedSheet = true;
      }
    }

    if (
      target.id === "mobileSheetBackdrop" ||
      target.id === "btnCloseMobileSheet" ||
      Boolean(target.closest?.("#btnCloseMobileSheet"))
    ) {
      if (state && typeof state === "object") {
        state.userTouchedSheet = true;
      }
      if (store) {
        closeSheet(store);
      } else if (state && typeof state === "object") {
        state.activeSheet = null;
        state.mobileSheetOpen = false;
      }
      projectSurfaceLayoutFromState(store?.getState?.() || state || {}, doc);
      restoreSheetFocus();
      return;
    }

    for (const [groupName, sheetId] of Object.entries(SUBTAB_GROUP_TO_SHEET)) {
      const btnAttr = `data-${groupName}-subtab-btn`;
      const btn =
        typeof target.closest === "function"
          ? target.closest(`[${btnAttr}]`)
          : typeof target.getAttribute === "function" && target.getAttribute(btnAttr)
            ? target
            : null;
      if (!btn) continue;
      const subtabId = btn.getAttribute?.(btnAttr);
      if (!subtabId) continue;

      const activeState = store?.getState?.() || state || {};
      const bySheet = activeState.activeSubtabBySheet || DEFAULT_SUBTABS_BY_SHEET;
      const nextMap = Object.freeze({ ...bySheet, [sheetId]: subtabId });
      if (state && typeof state === "object") {
        state.activeSubtabBySheet = nextMap;
      }
      if (store) {
        setSheetSubtab(store, sheetId, subtabId);
      }
      projectSubtabGroupToDom(doc, groupName, subtabId);
      if (typeof onSubtabChange === "function") {
        onSubtabChange(sheetId, subtabId, groupName);
      }
      return;
    }
  };

  const handleKeyDown = (evt) => {
    if (evt?.key !== "Escape") return;
    const activeState = store?.getState?.() || state || {};
    if (!activeState.activeSheet) return;
    if (store) {
      closeSheet(store);
    } else if (state && typeof state === "object") {
      state.activeSheet = null;
      state.mobileSheetOpen = false;
    }
    projectSurfaceLayoutFromState(store?.getState?.() || state || {}, doc);
    restoreSheetFocus();
  };

  doc.addEventListener("click", handleClick);
  doc.addEventListener("keydown", handleKeyDown);
  doc._r2SubtabDelegationBound = true;
  doc._r2SubtabUnbind = () => {
    doc.removeEventListener?.("click", handleClick);
    doc.removeEventListener?.("keydown", handleKeyDown);
    doc._r2SubtabDelegationBound = false;
  };
  return doc._r2SubtabUnbind;
}

/**
 * Handles `?layer=` / `?intent=` and legacy `?mode=studio` alias startup synchronously (`L1+L2`).
 */
export function applyInitialSurfaceModeFromUrl({ store, state, search = "", doc, getEl } = {}) {
  const params = new URLSearchParams(String(search || "").replace(/^\?/, ""));
  const intentParam = params.get("intent");
  const modeParam = params.get("mode");
  const rawLayerParam = String(params.get("layer") || "").trim().toLowerCase();
  const rawTabParam = String(params.get("tab") || "").trim().toLowerCase();
  const layerParam = rawLayerParam;
  const sheetParam = params.get("sheet");
  const isStudio = modeParam === "studio" || modeParam === "lab" || rawLayerParam === "studio";
  const isAdditiveLayer = layerParam === "study" || layerParam === "workshop" || layerParam === "studio";
  if (!intentParam && !isStudio && !isAdditiveLayer && !sheetParam) return null;

  const normSheetParam =
    sheetParam === "improve" || sheetParam === "workshop"
      ? "field"
      : sheetParam === "vault" || sheetParam === "boveda" || sheetParam === "bóveda" || sheetParam === "offline"
        ? "offline"
        : sheetParam;
  const subtabParam = String(params.get("subtab") || "").trim().toLowerCase();
  const targetSheet =
    normSheetParam === "share" && subtabParam === "mesh"
      ? "offline"
      : normSheetParam && HAREL_SHEET_MAP[normSheetParam]
        ? normSheetParam
        : rawLayerParam === "studio"
          ? null
          : intentParam === "workshop" || intentParam === "field" || intentParam === "improve" || layerParam === "workshop"
            ? "field"
            : intentParam === "vault" || intentParam === "offline"
              ? "offline"
              : ["study", "print", "share", "offline"].includes(intentParam)
                ? intentParam
                : isStudio || layerParam === "study"
                  ? "study"
                  : null;
  const resolvedIntent =
    targetSheet === "field"
      ? "workshop"
      : ["study", "print", "share", "offline"].includes(targetSheet)
        ? targetSheet
        : intentParam === "read"
          ? "read"
          : rawLayerParam === "studio"
            ? rawTabParam === "observatory" || rawTabParam === "share"
              ? "share"
              : rawTabParam === "workshop"
                ? "workshop"
                : rawTabParam === "print"
                  ? "print"
                  : "study"
            : isStudio || layerParam === "study"
              ? "study"
              : "read";
  const resolvedLayer = isAdditiveLayer ? layerParam : isStudio ? "study" : null;

  const mobileOpen = isMobileSheetViewport(doc?.defaultView);
  const vaultRequested = intentParam === "vault" || intentParam === "offline" || targetSheet === "offline";
  if (store && typeof store.setState === "function") {
    if (resolvedLayer) {
      store.setState({ activeLayer: resolvedLayer, ...(rawTabParam ? { activeStudioTab: rawTabParam } : {}) }, "surface");
    }
    if (isStudio || isAdditiveLayer) {
      store.setState({ autoOpenDetailsFromUrl: true }, "url-studio");
      setSurfacePlane(store, "technical");
    }
    setActiveIntent(store, resolvedIntent, { sheetId: targetSheet, mobileSheetOpen: Boolean(targetSheet && mobileOpen) });
  } else if (state && typeof state === "object") {
    if (resolvedLayer) {
      state.activeLayer = resolvedLayer;
      if (rawTabParam) state.activeStudioTab = rawTabParam;
    }
    if (isStudio || isAdditiveLayer) {
      state.surfacePlane = "technical";
      if (isStudio) state.workspaceMode = "studio";
      state.autoOpenDetailsFromUrl = true;
    }
    if (vaultRequested) {
      state.vaultRequested = true;
    }
    state.activeIntent = resolvedIntent;
    state.activeSheet = targetSheet;
    state.mobileSheetOpen = Boolean(targetSheet && mobileOpen);
  }
  const snap = store?.getState?.() || state || {};
  projectSurfaceLayoutFromState(snap, doc, getEl);
  return {
    activeIntent: snap.activeIntent || resolvedIntent,
    activeSheet: snap.activeSheet,
    activeLayer: snap.activeLayer || resolvedLayer,
    vaultRequested,
  };
}

/**
 * Creates and wires the declarative compositor onto EkovozStore.
 */
export function createSurfaceCompositor({ store, state, doc, getEl, onSubtabChange } = {}) {
  const unbindSubtabs = bindEarlySubtabDelegation({ store, state, doc, onSubtabChange });
  let unsubscribe = () => { };
  if (store && typeof store.subscribe === "function") {
    unsubscribe = store.subscribe((snapshot) => {
      projectSurfaceLayoutFromState(snapshot, doc, getEl);
    });
  }
  projectSurfaceLayoutFromState(store?.getState?.() || state || {}, doc, getEl);
  if (doc?.documentElement?.outerHTML) {
    const audit = verifyArtifactProjectionClosure({
      htmlSource: doc.documentElement.outerHTML,
    });
    doc.documentElement.setAttribute?.("data-projection-ok", audit.ok ? "true" : "false");
  }

  return {
    project: (targetDoc = doc) =>
      projectSurfaceLayoutFromState(store?.getState?.() || state || {}, targetDoc, getEl),
    applyUrlStartup: (search) =>
      applyInitialSurfaceModeFromUrl({ store, state, search, doc, getEl }),
    destroy: () => {
      unsubscribe();
      unbindSubtabs();
    },
  };
}

/**
 * Audita que ninguna ranura bajo propiedad exclusiva del compositor viole su estado declarativo de visibilidad (`D1-HIG13`).
 */
export function assertSlotVisibilityOwnership(rootDoc, state = {}) {
  const violations = [];
  if (!rootDoc || typeof rootDoc.getElementById !== "function") {
    return { ok: true, checked: 0, violations };
  }
  let checked = 0;
  const showEvangelios = isWorkVisible("evangelios", state);
  const tabEvEl = rootDoc.getElementById("tabWorkEvangelios");
  if (tabEvEl) {
    checked += 1;
    if (Boolean(tabEvEl.hidden) !== !showEvangelios) {
      violations.push("tabWorkEvangelios");
    }
  }
  const activeWork = resolvePublicOrPreviewWork(state.activeWork, state);
  const allowedDoors = new Set(resolvePluginSurfaceContract(activeWork).availableDoors || []);
  const normalizedSheetRaw =
    state.activeSheet === "improve"
      ? "field"
      : state.activeSheet === "vault" || state.activeSheet === "offline"
        ? "offline"
        : state.activeSheet || null;
  const normalizedSheet = normalizedSheetRaw && allowedDoors.has(normalizedSheetRaw) ? normalizedSheetRaw : null;
  const activeSubtabs = state.activeSubtabBySheet || DEFAULT_SUBTABS_BY_SHEET;
  for (const [sheetKey, cfg] of Object.entries(HAREL_SHEET_MAP)) {
    const panel = rootDoc.getElementById(cfg.panelId);
    if (!panel) continue;
    checked += 1;
    const expectedOpen = Boolean(normalizedSheet && sheetKey === normalizedSheet);
    if (Boolean(panel.hidden) !== !expectedOpen) {
      violations.push(cfg.panelId);
    }
  }
  if (typeof rootDoc.querySelectorAll === "function") {
    for (const [groupName, sheetId] of Object.entries(SUBTAB_GROUP_TO_SHEET)) {
      const activeSubtab = activeSubtabs[sheetId] || DEFAULT_SUBTABS_BY_SHEET[sheetId];
      for (const panel of Array.from(rootDoc.querySelectorAll(`[data-${groupName}-subtab-panel]`))) {
        checked += 1;
        const val = panel.getAttribute?.(`data-${groupName}-subtab-panel`);
        const expectedVisible = resolveSubtabPanelVisibility(groupName, panel, activeSubtab);
        if (Boolean(panel.hidden) !== !expectedVisible) {
          violations.push(`${groupName}:${val}`);
        }
      }
    }
  }
  return { ok: violations.length === 0, checked, violations };
}
