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
  const appearancePopover = getEl("appearancePopover", targetDoc);
  const regSelector = getEl("bibleRegisterSelector", targetDoc);
  const orthoPills = getEl("bibleOrthographyPills", targetDoc);
  if (regSelector) regSelector.setAttribute?.("data-register-host", "appearance");
  if (orthoPills) orthoPills.setAttribute?.("data-ortho-host", "appearance");
  if (appearancePopover && regSelector && regSelector.parentNode !== appearancePopover) {
    appearancePopover.appendChild?.(regSelector);
  }
  if (appearancePopover && orthoPills && orthoPills.parentNode !== appearancePopover) {
    appearancePopover.appendChild?.(orthoPills);
  }
  const badgeEl = getEl("activeRegisterModeBadge", targetDoc);
  badgeEl?.setAttribute?.("aria-controls", "appearancePopover");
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
