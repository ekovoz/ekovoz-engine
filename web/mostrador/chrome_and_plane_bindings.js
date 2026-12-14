// ============================================================================
// web/mostrador/chrome_and_plane_bindings.js — Enlaces de cromo foveal,
// popover Aa·ES sin solapamiento, plano dual anti-error de modo y filtrado por obra.
// Extraído de stage_dom_bindings.js (`D1'`, `D3`, `D4'`, `D13`).
// ============================================================================

import { getInertRegionRefCount } from "./mobile_dock_and_overlay_guard.js";
import { resolveWorkSurfaceContract } from "./projection_contract.js";
import { bindTopLayerDialogInspector } from "./roving_and_master_detail.js";
import { createNativeDialogController } from "./state_store.js";
import { getWorkPlugin, listWorkPlugins } from "./work_plugins.js";
import { mountReadingRegisterControlsInAppearance } from "./reading_register_controls.js";

/**
 * Formatea la insignia compacta del botón `Aa · <ISO>` indicando el idioma de menú activo (`D2-HIG15`).
 */
export function formatAppearanceTriggerBadge(uiLocale = "es") {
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
    if (appearancePopover.style) {
      appearancePopover.style.maxHeight = "calc(100dvh - 64px)";
      appearancePopover.style.overflowY = "auto";
    }
  };

  mountReadingRegisterControlsInAppearance({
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
      if (!nextHidden && appearancePopover.style) {
        appearancePopover.style.maxHeight = "calc(100dvh - 64px)";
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
      }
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
      if (state.activeIntent) targetDoc.documentElement.setAttribute("data-intent", state.activeIntent);
      if (state.appearanceTheme) targetDoc.documentElement.setAttribute("data-theme", state.appearanceTheme);
      if (state.fontFamily) targetDoc.documentElement.setAttribute("data-font-family", state.fontFamily);
      targetDoc.documentElement.style?.setProperty?.("--bible-font-scale", String(state.fontScale || 1.0));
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
  const statusSealBtn = getEl("epistemicStatusSeal", targetDoc);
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
      openerFallback: aboutBtn || statusSealBtn,
      targetDoc,
      store,
    });
    const authAuditInspector = bindTopLayerDialogInspector(authAuditDialog, {
      triggerEl: aboutBtn || statusSealBtn,
      maxOpenDetails: 8,
      controller: authAuditCtrl,
    });
    const closeUnifiedAudit = () => {
      setMainInert(false);
      authAuditInspector.close();
    };
    authAuditDialog.addEventListener?.("close", () => setMainInert(false));
    targetDoc.addEventListener?.("keydown", (ev) => {
      if (ev?.key === "Escape" && authAuditDialog.open) {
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
    statusSealBtn?.addEventListener?.("click", () => openAuditModal(statusSealBtn));
    authAuditCloseBtn?.addEventListener?.("click", closeUnifiedAudit);
  }

  return closeAppearancePopover;
}
