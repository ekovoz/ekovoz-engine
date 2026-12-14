// ============================================================================
// web/mostrador/dialog_a11y_manager.js — Gestor Único de Modales Nativo <dialog>
// Unifica `Escape`, clic en backdrop, restauración de foco e `inert` sobre el fondo
// reutilizando `createNativeDialogController` (GOLD-746 / SLICE-HIG18A-07).
// ============================================================================

import { acquireInertRegion, releaseAllTrackedRegions } from "./mobile_dock_and_overlay_guard.js";
import { createNativeDialogController } from "./state_store.js";

/**
 * Registra un manejador unificado de Escape + backdrop + close buttons + `inert` para los
 * `<dialog>` del mostrador (`languagePickerDialog`, `bibleCoordinateCompassModal`,
 * `previewModal`, `plateModal`, `authenticityAuditDialog`, `supportContactDialog`).
 */
export function createDialogA11yManager({
  targetDoc = typeof document !== "undefined" ? document : null,
  getEl = null,
  store = null,
  backgroundRegionIds = ["workspaceSplitContainer", "sovereignTopBar", "sovereignWorkActions"],
} = {}) {
  if (!targetDoc || typeof getEl !== "function") return null;
  const controllers = new Map();
  const heldRegions = new Set();

  const syncInertForActiveDialogs = () => {
    const anyOpen = Array.from(controllers.values()).some((entry) => Boolean(entry.dialogEl?.open));
    if (!anyOpen) {
      releaseAllTrackedRegions(heldRegions);
      return false;
    }
    for (const rid of backgroundRegionIds) {
      const el = getEl(rid, targetDoc);
      if (el && !heldRegions.has(el)) {
        heldRegions.add(el);
        acquireInertRegion(el);
      }
    }
    return true;
  };

  const registerDialog = (dialogId, { modalId = dialogId, openerFallback = null, closeButtonIds = [], onOpen = null, onClose = null } = {}) => {
    const dialogEl = getEl(dialogId, targetDoc);
    if (!dialogEl) return null;
    const ctrl = createNativeDialogController(dialogEl, {
      modalId,
      openerFallback,
      targetDoc,
      store,
      onOpen: () => {
        syncInertForActiveDialogs();
        onOpen?.(dialogEl);
      },
      onClose: () => {
        syncInertForActiveDialogs();
        onClose?.(dialogEl);
      },
    });
    controllers.set(dialogId, { dialogEl, ctrl });
    if (typeof dialogEl.addEventListener === "function" && !dialogEl._a11yCloseHooked) {
      dialogEl._a11yCloseHooked = true;
      dialogEl.addEventListener("close", () => {
        syncInertForActiveDialogs();
        onClose?.(dialogEl);
      });
    }
    for (const btnId of closeButtonIds) {
      const closeBtn = getEl(btnId, targetDoc);
      if (closeBtn && typeof closeBtn.addEventListener === "function" && !closeBtn._dialogCloseBound) {
        closeBtn._dialogCloseBound = true;
        closeBtn.addEventListener("click", () => ctrl.close());
      }
    }
    return ctrl;
  };

  if (typeof targetDoc.addEventListener === "function" && !targetDoc._unifiedDialogEscBound) {
    targetDoc._unifiedDialogEscBound = true;
    targetDoc.addEventListener("keydown", (ev) => {
      if (ev?.key !== "Escape") return;
      let closedAny = false;
      for (const { dialogEl, ctrl } of controllers.values()) {
        if (dialogEl?.open) {
          ctrl.close();
          closedAny = true;
        }
      }
      if (!closedAny) {
        for (const fallbackId of ["plateModal", "previewModal", "languagePickerDialog", "bibleCoordinateCompassModal", "authenticityAuditDialog", "supportContactDialog"]) {
          const el = getEl(fallbackId, targetDoc);
          if (el?.open) {
            try { el.close?.(); } catch { }
            el.open = false;
            el.removeAttribute?.("open");
            closedAny = true;
          }
        }
      }
      if (closedAny) {
        ev.preventDefault?.();
        ev.stopPropagation?.();
        syncInertForActiveDialogs();
      }
    });
  }

  return {
    registerDialog,
    getController: (dialogId) => controllers.get(dialogId)?.ctrl || null,
    hasOpenDialog: () => Array.from(controllers.values()).some((entry) => Boolean(entry.dialogEl?.open)),
    syncInert: syncInertForActiveDialogs,
  };
}
