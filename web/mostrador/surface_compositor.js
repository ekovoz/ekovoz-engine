import { resolveWorkSurfaceContract, resolveDrawerChromePriority } from "./boot.js";
import { HAREL_SHEET_MAP } from "./bridge_and_chapter.js";
import { bindRegisterAndBridgeControls } from "./polyglot_picker_view.js";
import { resolvePluginSurfaceContract, getWorkPlugin, listWorkPlugins } from "./stage_dom_bindings.js";
import {
  resolvePrimaryIntentGroup,
  DEFAULT_SUBTABS_BY_SHEET,
  createNativeDialogController,
  isMobileSheetViewport,
  closeSheet,
  setActiveIntent,
  setSheetSubtab,
  setSurfacePlane,
  isWorkVisible,
  resolvePublicOrPreviewWork,
  WORK_REGISTRY,
  resolveWorkDrawerAdapter,
  resolveActiveWorkDrawerContext,
  syncStickyDrawerContextHeader,
  projectStoreAttributesToDom,
  EXCLUSIVE_VISIBILITY_SLOTS,
  normalizeStudioTab,
  SURFACE_SLOT_MANIFEST,
} from "./state_store.js";
import {
  getInertRegionRefCount,
  bindTopLayerDialogInspector,
  verifyArtifactProjectionClosure,
  acquireInertRegion,
  releaseInertRegion,
} from "./surface_contracts.js";

// --- [chrome_and_plane_bindings.js] ---
// ============================================================================
// web/mostrador/chrome_and_plane_bindings.js — Enlaces de cromo foveal,
// popover Aa·ES sin solapamiento, plano dual anti-error de modo y filtrado por obra.
// Extraído de stage_dom_bindings.js (`D1'`, `D3`, `D4'`, `D13`).
// ============================================================================

/**
 * Formatea la insignia compacta del botón `Aa · <ISO>` indicando el idioma de menú activo (`D2-HIG15`).
 */
function formatAppearanceTriggerBadge(uiLocale = "es") {
  const iso = String(uiLocale || "es").trim().toUpperCase() || "ES";
  return `Aa · ${iso}`;
}

export function syncAppearanceTriggerBadge(targetDoc, getEl, uiLocale = "es") {
  if (!targetDoc || typeof getEl !== "function") return null;
  const badgeText = formatAppearanceTriggerBadge(uiLocale);
  const btn = getEl("btnAppearanceMenu", targetDoc);
  const codeEl = getEl("appearanceUiLocaleCode", targetDoc);
  if (codeEl) {
    codeEl.textContent = badgeText.replace(/^Aa\s*·\s*/, "");
  } else if (btn) {
    btn.textContent = "Aa";
  }
  const ulsBtn = getEl("ulsTriggerBtn", targetDoc);
  const iso = String(uiLocale || "es").trim().toUpperCase() || "ES";
  if (ulsBtn) {
    const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
    ulsBtn.setAttribute?.("aria-label", isEn ? `App interface language (${iso})` : `Idioma de menús (${iso})`);
  }
  if (btn) {
    const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
    btn.setAttribute?.(
      "aria-label",
      isEn ? "Appearance, typography & reading mode (Aa)" : "Apariencia, tipografía y lectura (Aa)",
    );
  }
  const moreBtn = getEl("btnMoreWorkActions", targetDoc);
  if (moreBtn) {
    const isEnMore = String(uiLocale || "es").toLowerCase().startsWith("en");
    const lblSpan = moreBtn.querySelector?.("[data-more-label]");
    if (lblSpan) lblSpan.textContent = isEnMore ? "More" : "Más";
    else if (!moreBtn.innerHTML?.includes?.("<svg")) moreBtn.textContent = isEnMore ? "⋯ More" : "⋯ Más";
  }
  return badgeText;
}

/**
 * Filtra los selectores del cajón de idioma de texto según el contrato declarativo por obra (`D9-HIG14`),
 * aislando Los Felices de pestañas, registros y exploradores exclusivos de La Biblia.
 */
export function filterCorpusLanguageDrawerByWork(activeWork = "biblia", targetDoc, getEl) {
  if (!targetDoc || typeof getEl !== "function") return "biblia";
  const plugin = getWorkPlugin(activeWork);
  const contract = resolveWorkSurfaceContract(activeWork);
  const work = plugin?.workId || contract.workId;
  const isBible = work === "biblia";
  const tabsNav = getEl("sovereignWorkTabs", targetDoc);
  if (tabsNav) {
    tabsNav.setAttribute?.("data-registered-works", listWorkPlugins().map((p) => p.workId).join(","));
  }
  const bibleRegisterEl = getEl("bibleRegisterSelector", targetDoc);
  if (bibleRegisterEl) bibleRegisterEl.hidden = !contract.showBibleRegisterSelector;
  const corpusModeTabsEl = getEl("corpusModeTabsBar", targetDoc);
  if (corpusModeTabsEl) corpusModeTabsEl.hidden = !contract.showBibleCorpusTabs;
  const bibleOnlyIds = [
    "bibleVerifiedCorpusPills",
    "corpusVerifiedSectionTitle",
    "corpusExplorerSectionTitle",
    "quickLangFilterInput",
    "polyglotWindowCountBadge",
    "polyglotRecycledListHost",
    "corpusGeoFilterDetails",
  ];
  for (const id of bibleOnlyIds) {
    const el = getEl(id, targetDoc);
    if (el) el.hidden = !isBible;
  }
  const corpusLangBtn = getEl("sovereignCorpusLangBtn", targetDoc);
  if (corpusLangBtn) corpusLangBtn.hidden = false;
  const sisterBar = getEl("corpusWorkLanguagesBar", targetDoc);
  if (sisterBar) {
    sisterBar.hidden = isBible;
    for (const pill of Array.from(sisterBar.querySelectorAll?.("[data-work-scope]") || [])) {
      const sc = pill.getAttribute?.("data-work-scope");
      pill.hidden = sc !== work;
    }
  }
  const drawer = getEl("bibleLanguageAndRegisterDrawer", targetDoc);
  if (drawer) drawer.setAttribute?.("data-active-work", work);
  return work;
}

/**
 * Enlaza `#appearancePopover`, idioma de menús en `Aa · <ISO>`, toggle `Modo Pro`,
 * píldora persistente `Modo Pro · Salir` (`D1'`), CTA foveal `Imprimir / PDF` (`D2'`)
 * y el diálogo del pie `Acerca de, Guías y Verificación` (`D9`).
 */
export function bindChromeAndPlaneEvents({
  state = {},
  store = null,
  targetDoc,
  getEl,
  isEnRole = false,
  navigate = null,
  dataLayer = null,
  renderViewportFromState = null,
  syncUrlFromState = null,
  hydratePrintDrawerPanels = null,
  syncActiveChromeProjection,
  syncBodyWorkAndOverlayAttrs,
  transitionSheet,
  hydrateShareAndAuditDrawer = null,
  appearances = {},
  onQuickPrintOpen = null,
} = {}) {
  if (!targetDoc || typeof getEl !== "function") return () => { };

  const themeBindings = appearances.themes || [
    ["btnThemeLight", "light"],
    ["btnThemeSepia", "sepia"],
    ["btnThemeDark", "dark"],
  ];
  const fontBindings = appearances.fonts || [
    ["btnFontSerif", "serif"],
    ["btnFontSans", "sans"],
  ];
  const scaleBindings = appearances.scales || [
    ["btnScaleDown", -0.1],
    ["btnScaleUp", 0.1],
  ];

  const appearanceBtn = getEl("btnAppearanceMenu", targetDoc);
  const appearancePopover = getEl("appearancePopover", targetDoc);

  syncAppearanceTriggerBadge(targetDoc, getEl, state.uiLocale || "es");
  filterCorpusLanguageDrawerByWork(state.activeWork || "biblia", targetDoc, getEl);

  const closeAppearancePopover = () => {
    if (!appearancePopover || appearancePopover.hidden) return;
    appearancePopover.hidden = true;
    appearanceBtn?.setAttribute?.("aria-expanded", "false");
    if (state.activeModal === "appearance") state.activeModal = null;
    syncBodyWorkAndOverlayAttrs?.(targetDoc);
  };

  const syncAppearancePopoverGeometry = () => {
    if (!appearancePopover || appearancePopover.hidden || !appearancePopover.style) return;
    const anchorRect =
      typeof appearanceBtn?.getBoundingClientRect === "function"
        ? appearanceBtn.getBoundingClientRect()
        : null;
    const topBarEl = getEl("sovereignTopBar", targetDoc);
    const barRect =
      typeof topBarEl?.getBoundingClientRect === "function"
        ? topBarEl.getBoundingClientRect()
        : null;
    const bottomY = Math.max(Number(anchorRect?.bottom) || 0, Number(barRect?.bottom) || 0);
    const topPx = bottomY > 0 ? Math.max(56, Math.ceil(bottomY + 6)) : 64;
    appearancePopover.style.setProperty?.("--appearance-popover-top", `${topPx}px`);
    appearancePopover.style.top = `${topPx}px`;
    appearancePopover.style.maxHeight = `calc(100dvh - ${topPx + 8}px)`;
    appearancePopover.style.overflowY = "auto";
    const winW = Number(targetDoc?.defaultView?.innerWidth || (typeof window !== "undefined" ? window.innerWidth : 0)) || 0;
    if (winW > 0 && typeof appearancePopover.getBoundingClientRect === "function") {
      const rect = appearancePopover.getBoundingClientRect();
      if (rect.left < 8) {
        appearancePopover.style.right = "auto";
        appearancePopover.style.left = "8px";
      } else if (rect.right > winW - 8) {
        appearancePopover.style.left = "auto";
        appearancePopover.style.right = "8px";
      }
    }
  };

  const openAppearancePopover = () => {
    const langDlg = getEl("languagePickerDialog", targetDoc);
    if (langDlg?.open) langDlg.close?.();
    const corpD = getEl("bibleLanguageAndRegisterDrawer", targetDoc);
    if (!appearancePopover) return;
    if (corpD) corpD.open = false;
    const morePop = getEl("moreWorkActionsPopover", targetDoc);
    if (morePop && !morePop.hidden) {
      morePop.hidden = true;
      getEl("btnMoreWorkActions", targetDoc)?.setAttribute?.("aria-expanded", "false");
      targetDoc?.body?.setAttribute?.("data-more-actions-open", "false");
    }
    appearancePopover.hidden = false;
    appearanceBtn?.setAttribute?.("aria-expanded", "true");
    state.activeModal = "appearance";
    syncBodyWorkAndOverlayAttrs?.(targetDoc);
    syncAppearancePopoverGeometry();
  };

  bindRegisterAndBridgeControls({
    state,
    targetDoc,
    getEl,
    navigate,
    dataLayer,
    renderViewportFromState,
    syncUrlFromState,
    hydratePrintDrawerPanels,
    openAppearancePopover,
  });

  if (appearanceBtn && typeof appearanceBtn.addEventListener === "function") {
    appearanceBtn.addEventListener("click", () => {
      if (!appearancePopover) return;
      const nextHidden = !appearancePopover.hidden;
      if (!nextHidden) {
        const langDlg = getEl("languagePickerDialog", targetDoc);
        if (langDlg?.open) {
          try { langDlg.close?.(); } catch { langDlg.open = false; }
          getEl("sovereignCorpusLangBtn", targetDoc)?.setAttribute?.("aria-expanded", "false");
        }
        const corpD = getEl("bibleLanguageAndRegisterDrawer", targetDoc);
        if (corpD) corpD.open = false;
        const morePop = getEl("moreWorkActionsPopover", targetDoc);
        if (morePop && !morePop.hidden) {
          morePop.hidden = true;
          getEl("btnMoreWorkActions", targetDoc)?.setAttribute?.("aria-expanded", "false");
          targetDoc?.body?.setAttribute?.("data-more-actions-open", "false");
        }
      }
      appearancePopover.hidden = nextHidden;
      appearanceBtn.setAttribute?.("aria-expanded", nextHidden ? "false" : "true");
      state.activeModal = nextHidden ? null : "appearance";
      syncBodyWorkAndOverlayAttrs?.(targetDoc);
      if (!nextHidden) syncAppearancePopoverGeometry();
    });
  }

  if (typeof targetDoc.addEventListener === "function" && !targetDoc._appearanceDismissBound) {
    targetDoc._appearanceDismissBound = true;
    targetDoc.addEventListener("keydown", (ev) => {
      if (ev?.key === "Escape") closeAppearancePopover();
    });
    targetDoc.addEventListener("click", (ev) => {
      const tgt = ev?.target;
      if (
        appearancePopover &&
        !appearancePopover.hidden &&
        tgt !== appearanceBtn &&
        !appearanceBtn?.contains?.(tgt) &&
        !appearancePopover.contains?.(tgt)
      ) {
        closeAppearancePopover();
      }
    });
  }

  const applyStorePatchAndProject = (patch = {}, domain = "appearance") => {
    const targetStore = store || state.store;
    if (targetStore && typeof targetStore.setState === "function") {
      targetStore.setState(patch, domain);
    } else {
      Object.assign(state, patch);
    }
    if (typeof syncActiveChromeProjection === "function") {
      syncActiveChromeProjection(targetDoc);
    } else if (targetDoc?.documentElement?.setAttribute) {
      const domTargets = [targetDoc.documentElement, targetDoc.body].filter(Boolean);
      for (const node of domTargets) {
        if (state.activeIntent) node.setAttribute("data-intent", state.activeIntent);
        if (state.appearanceTheme) node.setAttribute("data-theme", state.appearanceTheme);
        if (state.fontFamily) node.setAttribute("data-font-family", state.fontFamily);
        node.style?.setProperty?.("--bible-font-scale", String(state.fontScale || 1.0));
      }
    }
  };

  for (const [themeBtnId, themeKey] of themeBindings) {
    const tThemeBtn = getEl(themeBtnId, targetDoc);
    if (tThemeBtn && typeof tThemeBtn.addEventListener === "function") {
      tThemeBtn.addEventListener("click", () => {
        applyStorePatchAndProject({ appearanceTheme: themeKey }, "appearance");
        for (const [id, key] of themeBindings) {
          getEl(id, targetDoc)?.setAttribute?.("aria-pressed", key === themeKey ? "true" : "false");
        }
      });
    }
  }

  for (const [fontBtnId, fontKey] of fontBindings) {
    const fBtn = getEl(fontBtnId, targetDoc);
    if (fBtn && typeof fBtn.addEventListener === "function") {
      fBtn.addEventListener("click", () => {
        applyStorePatchAndProject({ fontFamily: fontKey }, "appearance");
        getEl("btnFontSerif", targetDoc)?.setAttribute?.("aria-pressed", fontKey === "serif" ? "true" : "false");
        getEl("btnFontSans", targetDoc)?.setAttribute?.("aria-pressed", fontKey === "sans" ? "true" : "false");
      });
    }
  }

  for (const [scaleBtnId, delta] of scaleBindings) {
    const sBtn = getEl(scaleBtnId, targetDoc);
    if (sBtn && typeof sBtn.addEventListener === "function") {
      sBtn.addEventListener("click", () => {
        const cur = Number(state.fontScale) || 1.0;
        const nextScale = Number(Math.max(0.85, Math.min(1.5, cur + delta)).toFixed(2));
        applyStorePatchAndProject({ fontScale: nextScale }, "appearance");
      });
    }
  }

  const corpusLangBtn = getEl("sovereignCorpusLangBtn", targetDoc);
  const langPickerDlg = getEl("languagePickerDialog", targetDoc);
  const corpusDrawer = getEl("bibleLanguageAndRegisterDrawer", targetDoc);
  if (corpusLangBtn && typeof corpusLangBtn.addEventListener === "function") {
    corpusLangBtn.addEventListener("click", () => {
      closeAppearancePopover();
      state.closeMoreWorkActionsPopover?.();
      filterCorpusLanguageDrawerByWork(state.activeWork || "biblia", targetDoc, getEl);
      if (langPickerDlg) {
        const nextOpen = !Boolean(langPickerDlg.open);
        if (nextOpen) {
          if (typeof langPickerDlg.showModal === "function") {
            try { langPickerDlg.showModal(); } catch { langPickerDlg.open = true; langPickerDlg.setAttribute?.("open", ""); }
          } else {
            langPickerDlg.open = true;
            langPickerDlg.setAttribute?.("open", "");
          }
          if (corpusDrawer) corpusDrawer.open = true;
          state.activeModal = "language";
          setTimeout(() => {
            try { (getEl("verifiedBiblesFilterInput", targetDoc) || getEl("quickLangFilterInput", targetDoc))?.focus?.({ preventScroll: true }); } catch { }
          }, 0);
        } else {
          if (typeof langPickerDlg.close === "function") {
            try { langPickerDlg.close(); } catch { langPickerDlg.open = false; }
          } else {
            langPickerDlg.open = false;
            langPickerDlg.removeAttribute?.("open");
          }
          if (corpusDrawer) corpusDrawer.open = false;
          if (state.activeModal === "language") state.activeModal = null;
        }
        corpusLangBtn.setAttribute("aria-expanded", nextOpen ? "true" : "false");
        syncBodyWorkAndOverlayAttrs?.(targetDoc);
        return;
      }
      if (!corpusDrawer) return;
      corpusDrawer.open = !corpusDrawer.open;
      corpusLangBtn.setAttribute("aria-expanded", corpusDrawer.open ? "true" : "false");
      if (corpusDrawer.open) {
        setTimeout(() => {
          try { getEl("quickLangFilterInput", targetDoc)?.focus({ preventScroll: true }); } catch { }
        }, 0);
      }
      syncBodyWorkAndOverlayAttrs?.(targetDoc);
    });
  }

  const aboutBtn = getEl("btnOpenAboutGuidesVerify", targetDoc);
  const authAuditDialog = getEl("authenticityAuditDialog", targetDoc);
  const authAuditCloseBtn = getEl("btnCloseAuthenticityAuditDialog", targetDoc);
  if (authAuditDialog) {
    const mainStageEl = getEl("bibleSovereignSection", targetDoc);
    const setMainInert = (locked) => {
      if (mainStageEl && "inert" in mainStageEl) {
        mainStageEl.inert = Boolean(locked);
      }
      targetDoc?.body?.setAttribute?.("data-inert-ref-count", String(getInertRegionRefCount(mainStageEl)));
    };
    const authAuditCtrl = createNativeDialogController(authAuditDialog, {
      modalId: "authenticity",
      openerFallback: aboutBtn,
      targetDoc,
      store,
    });
    const authAuditInspector = bindTopLayerDialogInspector(authAuditDialog, {
      triggerEl: aboutBtn,
      maxOpenDetails: 8,
      controller: authAuditCtrl,
    });
    const closeUnifiedAudit = () => {
      setMainInert(false);
      authAuditInspector.close();
    };
    authAuditDialog.addEventListener?.("close", () => setMainInert(false));
    targetDoc.addEventListener?.("keydown", (ev) => {
      if (ev?.key === "Escape" && (authAuditDialog.open || mainStageEl?.inert)) {
        ev.preventDefault?.();
        ev.stopPropagation?.();
        closeUnifiedAudit();
      }
    });
    const openAuditModal = (opener) => {
      closeAppearancePopover();
      const summaryEl = getEl("authenticityAuditSummaryNote", targetDoc);
      if (summaryEl) {
        const isEn = String(state.uiLocale || "es").toLowerCase().startsWith("en");
        const packCount = Number(state.offlinePacksCatalog?.total_packs || state.hydratedPacks24?.length || 262);
        const curLang = String(state.lang || "es").toUpperCase();
        summaryEl.innerHTML =
          `<p class="ek-meta"><strong>${isEn ? "Local Authenticity Verification Active" : "Verificación Local de Autenticidad Activa"}</strong> · ${curLang} (${packCount} ${isEn ? "editions" : "ediciones"})</p>` +
          `<p class="ek-meta">${isEn
            ? "Cryptographic verification runs 100% on your device with zero trackers."
            : "La verificación de integridad corre 100% en tu dispositivo sin rastreadores."}</p>`;
      }
      hydrateShareAndAuditDrawer?.(targetDoc);
      authAuditInspector.open(opener);
      setMainInert(true);
    };
    state.openAuthenticityAuditModal = openAuditModal;
    aboutBtn?.addEventListener?.("click", () => openAuditModal(aboutBtn));
    authAuditCloseBtn?.addEventListener?.("click", closeUnifiedAudit);
  }

  return closeAppearancePopover;
}

// --- [surface_compositor.js] ---
// ============================================================================
// web/mostrador/surface_compositor.js — Declarative Single-Source Surface Compositor
// Decisions D1-R2, D2-R2, D3-R2: zero inline style mutations, synchronous boot
// subtab delegation (eliminating Delta Hamming = 0), and ?mode=studio fold startup.
// ============================================================================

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
function enforceSubtractiveSlotOwnership(state = {}, resolveEl) {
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
    rootDoc.body.setAttribute("data-appearance-open", appPopOpen ? "true" : "false");
    const hasBlockingModal = Boolean(state.activeModal && state.activeModal !== "more");
    if ((isMobileModalOpen && effectiveOpenSheet) || hasBlockingModal || appPopOpen) {
      rootDoc.body.setAttribute("data-overlay-open", "true");
    } else if (!state.activeModal) {
      rootDoc.body.setAttribute("data-overlay-open", "false");
    }
  }

  const doorsBar = resolveEl("sovereignWorkActions");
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
  const intentParam = params.get("intent") || params.get("action");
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
function assertSlotVisibilityOwnership(rootDoc, state = {}) {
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

// --- [work_shell_router.js] ---
// ============================================================================
// web/mostrador/work_shell_router.js — Unified 3-Work Shell & Action Router
// Single declarative routing across biblia | felices | evangelios (`SLICE-HIG4-A09`).
// ============================================================================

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

  const workActionsBar = resolve("sovereignWorkActions");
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
