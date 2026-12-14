// ============================================================================
// web/mostrador/reading_register_controls.js — Alojamiento de Registro, Puente y
// Ortografía (WFST) dentro de Preferencias de Lectura (`Aa`) + insignia pasiva
// persistente junto al pasaje (`SLICE-HIG17B-06`, `D10-HIG17`, IJHCI 2021).
// ============================================================================

import {
  bindRegisterAndBridgeControls,
  formatRegisterModeBadgeState,
  syncRegisterModeBadgeDom,
} from "./register_control_view.js";

export {
  bindRegisterAndBridgeControls,
  formatRegisterModeBadgeState,
  syncRegisterModeBadgeDom,
};

/**
 * Sincroniza el bloque de registro (`intergeneracional` / `clasica` 1909 / `bilingue`),
 * lengua puente y ortografía dentro de `#appearancePopover` (`Aa`), manteniendo la
 * insignia pasiva persistente junto al pasaje para evitar confusión de modo.
 */
export function mountReadingRegisterControlsInAppearance({
  state = {},
  targetDoc = null,
  getEl = null,
  navigate = null,
  dataLayer = null,
  renderViewportFromState = null,
  syncUrlFromState = null,
  hydratePrintDrawerPanels = null,
  openAppearancePopover = null,
} = {}) {
  if (!targetDoc || typeof getEl !== "function") return () => {};
  const pickerContainer = getEl("bibleLanguageAndRegisterDrawer", targetDoc) || getEl("languagePickerDialog", targetDoc);
  const regSelector = getEl("bibleRegisterSelector", targetDoc);
  const orthoPills = getEl("bibleOrthographyPills", targetDoc);
  if (regSelector) regSelector.setAttribute?.("data-register-host", "dialog");
  if (orthoPills) orthoPills.setAttribute?.("data-ortho-host", "dialog");
  if (pickerContainer && regSelector && pickerContainer.children && regSelector.parentNode !== pickerContainer) {
    // Controls already reside cleanly inside languagePickerDialog
  }
  const badgeEl = getEl("activeRegisterModeBadge", targetDoc);
  if (badgeEl) badgeEl.removeAttribute?.("aria-controls");
  return bindRegisterAndBridgeControls({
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
}
