// ============================================================================
// web/mostrador/mobile_dock_and_overlay_guard.js — Dock Móvil, Menú ⋯ Más y
// Guard Top-Layer (y14e/portal: AbortController + saveAttributes/restoreAttributes)
// ============================================================================

const DEFAULT_INERT_REGIONS = Object.freeze([
  "bibleSovereignSection",
  "felicesSovereignSection",
  "evangeliosSovereignSection",
  "siteGlobalFooter",
]);

const INERT_REGION_LOCKS = new WeakMap();

export function acquireInertRegion(el) {
  if (!el) return 0;
  const entry = INERT_REGION_LOCKS.get(el);
  if (entry) {
    entry.count += 1;
    el.inert = true;
    el.setAttribute?.("aria-hidden", "true");
    return entry.count;
  }
  INERT_REGION_LOCKS.set(el, {
    count: 1,
    inert: Boolean(el.inert),
    ariaHidden: typeof el.getAttribute === "function" ? el.getAttribute("aria-hidden") : null,
  });
  el.inert = true;
  el.setAttribute?.("aria-hidden", "true");
  return 1;
}

export function releaseInertRegion(el) {
  if (!el) return 0;
  const entry = INERT_REGION_LOCKS.get(el);
  if (!entry) return 0;
  entry.count -= 1;
  if (entry.count > 0) return entry.count;
  INERT_REGION_LOCKS.delete(el);
  el.inert = Boolean(entry.inert);
  if (entry.ariaHidden === null || entry.ariaHidden === undefined) {
    el.removeAttribute?.("aria-hidden");
  } else {
    el.setAttribute?.("aria-hidden", entry.ariaHidden);
  }
  return 0;
}

export function getInertRegionRefCount(el) {
  return el ? INERT_REGION_LOCKS.get(el)?.count || 0 : 0;
}

export function releaseAllTrackedRegions(heldSet) {
  for (const el of heldSet) {
    releaseInertRegion(el);
  }
  heldSet.clear();
}

export function bindMobileDockAndOverlayGuard({
  targetDoc = null,
  getEl = null,
  state = {},
  closeAppearancePopover = null,
  syncBodyWorkAndOverlayAttrs = null,
  regionIds = DEFAULT_INERT_REGIONS,
} = {}) {
  const doc = targetDoc || globalThis.document;
  if (!doc || typeof getEl !== "function") return () => { };
  doc._mobileDockOverlayAc?.abort?.();
  const ac = new AbortController();
  doc._mobileDockOverlayAc = ac;
  const heldRegions = new Set();

  const moreBtn = getEl("btnMoreWorkActions", doc);
  const morePop = getEl("moreWorkActionsPopover", doc);
  const syncMoreLabel = () => {
    if (!moreBtn) return;
    const isEn = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
    const label = isEn ? "More" : "Más";
    const spanText = moreBtn.querySelector?.("[data-more-label]");
    if (spanText) spanText.textContent = label;
    else if (!moreBtn.innerHTML?.includes?.("<svg")) moreBtn.textContent = `⋯ ${label}`;
    moreBtn.setAttribute?.("aria-label", isEn ? "More tools and portals" : "Más herramientas y portales");
  };
  syncMoreLabel();
  state.closeMoreWorkActionsPopover = () => closeMorePopover({ restoreFocus: false });

  const applyBackgroundInert = (active) => {
    if (!active) {
      releaseAllTrackedRegions(heldRegions);
      return;
    }
    for (const id of regionIds) {
      const el = getEl(id, doc);
      if (el && el.hidden !== true && !heldRegions.has(el)) {
        heldRegions.add(el);
        acquireInertRegion(el);
      }
    }
  };

  const closeMorePopover = ({ restoreFocus = false } = {}) => {
    if (!morePop || morePop.hidden) return;
    morePop.hidden = true;
    morePop.setAttribute?.("hidden", "");
    moreBtn?.setAttribute?.("aria-expanded", "false");
    if (state.activeModal === "more") state.activeModal = null;
    doc?.body?.setAttribute?.("data-more-actions-open", "false");
    applyBackgroundInert(false);
    syncBodyWorkAndOverlayAttrs?.(doc);
    if (restoreFocus && typeof moreBtn?.focus === "function") {
      try { moreBtn.focus(); } catch { }
    }
  };

  const openMorePopover = () => {
    if (!morePop) return;
    closeAppearancePopover?.();
    const langDlg = getEl("languagePickerDialog", doc);
    if (langDlg?.open) langDlg.close?.();
    const corpusDrawer = getEl("bibleLanguageAndRegisterDrawer", doc);
    if (corpusDrawer) corpusDrawer.open = false;
    morePop.hidden = false;
    morePop.removeAttribute?.("hidden");
    if (morePop.style) {
      morePop.style.zIndex = "110";
    }
    moreBtn?.setAttribute?.("aria-expanded", "true");
    state.activeModal = "more";
    doc?.body?.setAttribute?.("data-more-actions-open", "true");
    applyBackgroundInert(true);
    syncBodyWorkAndOverlayAttrs?.(doc);
  };

  if (moreBtn && typeof moreBtn.addEventListener === "function") {
    moreBtn.addEventListener("click", (ev) => {
      ev?.preventDefault?.();
      ev?.stopPropagation?.();
      if (!morePop) return;
      if (morePop.hidden) openMorePopover();
      else closeMorePopover({ restoreFocus: false });
    }, { signal: ac.signal });
  }

  if (morePop && typeof morePop.addEventListener === "function") {
    morePop.addEventListener("click", (ev) => {
      if (ev?.target?.closest?.("button, a")) {
        closeMorePopover({ restoreFocus: false });
      }
    }, { signal: ac.signal });
  }

  if (typeof doc.addEventListener === "function") {
    doc.addEventListener("keydown", (ev) => {
      if (ev?.key === "Escape" && morePop && !morePop.hidden) {
        closeMorePopover({ restoreFocus: true });
      }
    }, { signal: ac.signal });
    doc.addEventListener("click", (ev) => {
      const tgt = ev?.target;
      const isMoreBtn = tgt === moreBtn || Boolean(moreBtn?.contains?.(tgt)) || Boolean(tgt?.closest?.("#btnMoreWorkActions"));
      if (
        morePop &&
        !morePop.hidden &&
        !isMoreBtn &&
        !morePop.contains?.(tgt)
      ) {
        closeMorePopover({ restoreFocus: false });
      }
    }, { signal: ac.signal });
  }

  return () => {
    closeMorePopover({ restoreFocus: false });
    releaseAllTrackedRegions(heldRegions);
    if (state.closeMoreWorkActionsPopover) state.closeMoreWorkActionsPopover = null;
    ac.abort();
  };
}
