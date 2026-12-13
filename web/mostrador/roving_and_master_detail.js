// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D5-HIG15 (5B+) · D8-HIG15 (8B+) | roving_and_master_detail.js]
// web/mostrador/roving_and_master_detail.js — Roving Tabindex WAI-ARIA + Maestro-Detalle
// LCOM4=1: componente único cohesivo para navegación con flechas (Home/End, salto de
// deshabilitados, 0 MutationObserver) y proyección Maestro-Detalle de ficha única.
// ============================================================================

const ROVING_CONTROLLERS = new WeakMap();
const DEFAULT_ROVING_SELECTOR = '[role="tab"], button, [data-roving-item]';

function escapeMdHtml(raw = "") {
  return String(raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function isItemEnabled(el) {
  if (!el) return false;
  if (el.disabled === true || el.hidden === true) return false;
  if (el.getAttribute?.("aria-disabled") === "true") return false;
  if (el.hasAttribute?.("disabled") || el.hasAttribute?.("hidden")) return false;
  return true;
}

function getAllItems(containerEl, selector = DEFAULT_ROVING_SELECTOR) {
  if (!containerEl || typeof containerEl.querySelectorAll !== "function") return [];
  return Array.from(containerEl.querySelectorAll(selector) || []);
}

function resolveInitialFocusIdx(items) {
  const activeIdx = items.findIndex(
    (el) =>
      isItemEnabled(el) &&
      (el.getAttribute?.("aria-selected") === "true" ||
        el.getAttribute?.("aria-pressed") === "true" ||
        el.getAttribute?.("aria-current") === "true" ||
        el.getAttribute?.("data-roving-active") === "true" ||
        el.getAttribute?.("tabindex") === "0"),
  );
  if (activeIdx >= 0) return activeIdx;
  return items.findIndex((el) => isItemEnabled(el));
}

function applyTabindex(items, activeIdx) {
  items.forEach((el, idx) => {
    const val = idx === activeIdx ? "0" : "-1";
    if (typeof el.setAttribute === "function") el.setAttribute("tabindex", val);
    else el.tabIndex = idx === activeIdx ? 0 : -1;
  });
}

/**
 * Enlaza roving tabindex WAI-ARIA sobre `containerEl` sin usar `MutationObserver`.
 * Soporta `ArrowLeft`/`ArrowRight` (y `ArrowUp`/`ArrowDown` si vertical/both), `Home` y `End`,
 * saltando automáticamente elementos `disabled`, `hidden` o `aria-disabled="true"`.
 */
export function attachRovingTabindex(containerEl, selector = DEFAULT_ROVING_SELECTOR, options = {}) {
  if (!containerEl || typeof containerEl.addEventListener !== "function") return null;
  const prev = ROVING_CONTROLLERS.get(containerEl);
  if (prev && typeof prev.destroy === "function") prev.destroy();

  const orientation = options.orientation || "horizontal";
  const wrap = options.wrap !== false;

  const refresh = (preferredIdx = null) => {
    const items = getAllItems(containerEl, selector);
    if (!items.length) return -1;
    const idx =
      Number.isInteger(preferredIdx) && preferredIdx >= 0 && preferredIdx < items.length && isItemEnabled(items[preferredIdx])
        ? preferredIdx
        : resolveInitialFocusIdx(items);
    applyTabindex(items, idx);
    return idx;
  };

  const focusItemAt = (items, targetIdx, event = null) => {
    if (!items.length || targetIdx < 0 || targetIdx >= items.length) return false;
    const target = items[targetIdx];
    if (!isItemEnabled(target)) return false;
    applyTabindex(items, targetIdx);
    target.focus?.();
    if (typeof options.onFocus === "function") options.onFocus(target, targetIdx, event);
    if (options.activateOnArrow) {
      if (typeof options.onSelect === "function") options.onSelect(target, targetIdx, event);
      else target.click?.();
    }
    return true;
  };

  const moveStep = (items, currentIdx, delta, event) => {
    const len = items.length;
    if (!len) return false;
    for (let step = 1; step <= len; step += 1) {
      let nextIdx = currentIdx + delta * step;
      if (wrap) nextIdx = ((nextIdx % len) + len) % len;
      if (nextIdx < 0 || nextIdx >= len) return false;
      if (isItemEnabled(items[nextIdx])) {
        return focusItemAt(items, nextIdx, event);
      }
    }
    return false;
  };

  const onKeyDown = (event) => {
    const key = event?.key;
    const allowH = orientation === "horizontal" || orientation === "both";
    const allowV = orientation === "vertical" || orientation === "both";
    const isNext = (allowH && key === "ArrowRight") || (allowV && key === "ArrowDown");
    const isPrev = (allowH && key === "ArrowLeft") || (allowV && key === "ArrowUp");
    const isHome = key === "Home";
    const isEnd = key === "End";
    if (!isNext && !isPrev && !isHome && !isEnd) return;

    const items = getAllItems(containerEl, selector);
    if (!items.length) return;
    const activeEl = event.target?.closest?.(selector) || containerEl.ownerDocument?.activeElement;
    let currentIdx = items.indexOf(activeEl);
    if (currentIdx < 0) currentIdx = resolveInitialFocusIdx(items);

    let handled = false;
    if (isNext) handled = moveStep(items, Math.max(0, currentIdx), 1, event);
    else if (isPrev) handled = moveStep(items, Math.max(0, currentIdx), -1, event);
    else if (isHome) handled = focusItemAt(items, items.findIndex((el) => isItemEnabled(el)), event);
    else if (isEnd) {
      let lastIdx = -1;
      for (let i = items.length - 1; i >= 0; i -= 1) {
        if (isItemEnabled(items[i])) { lastIdx = i; break; }
      }
      handled = focusItemAt(items, lastIdx, event);
    }
    if (handled) event.preventDefault?.();
  };

  const syncFromTarget = (event) => {
    const items = getAllItems(containerEl, selector);
    const target = event?.target?.closest?.(selector);
    const idx = target ? items.indexOf(target) : -1;
    if (idx >= 0 && isItemEnabled(target)) applyTabindex(items, idx);
  };

  containerEl.addEventListener("keydown", onKeyDown);
  containerEl.addEventListener("focusin", syncFromTarget);
  containerEl.addEventListener("click", syncFromTarget);
  refresh();

  const controller = {
    refresh,
    focusIndex: (idx) => focusItemAt(getAllItems(containerEl, selector), idx, null),
    destroy: () => {
      if (typeof containerEl.removeEventListener === "function") {
        containerEl.removeEventListener("keydown", onKeyDown);
        containerEl.removeEventListener("focusin", syncFromTarget);
        containerEl.removeEventListener("click", syncFromTarget);
      }
      if (ROVING_CONTROLLERS.get(containerEl) === controller) ROVING_CONTROLLERS.delete(containerEl);
    },
  };
  ROVING_CONTROLLERS.set(containerEl, controller);
  return controller;
}

/**
 * Renderiza el componente Maestro-Detalle para la tira de palabras y 1 ficha enfocada de 15 columnas (`D8-HIG15`).
 */
export function renderWordMasterDetailHtml(words = [], activeIndex = 0, options = {}) {
  const list = Array.isArray(words) ? words : [];
  const isEn = Boolean(options.isEn);
  if (!list.length) {
    return `<p class="ek-meta ek-m-0" data-master-detail-empty="true">${isEn ? "Tap any word in the verse to inspect its 15 lexical descriptors." : "Toca una palabra del versículo para ver sus 15 descriptores léxicos."}</p>`;
  }
  const safeIdx = Math.max(0, Math.min(list.length - 1, Number(activeIndex) || 0));
  const tabsHtml = list
    .map((word, idx) => {
      const label = word?.chipLabel || word?.surface || word?.form || word?.lemma || `#${idx + 1}`;
      const sub = word?.strongId || word?.strong || "";
      const selected = idx === safeIdx;
      return (
        `<button type="button" role="tab" class="uls-chip md-master-chip${selected ? " is-active" : ""}" ` +
        `data-master-idx="${idx}" aria-selected="${selected ? "true" : "false"}" tabindex="${selected ? "0" : "-1"}"` +
        `${sub ? ` title="${escapeMdHtml(sub)}"` : ""}>` +
        `<span>${escapeMdHtml(label)}</span>` +
        `</button>`
      );
    })
    .join("");

  const activeWord = list[safeIdx];
  const detailInner =
    typeof options.renderDetailHtml === "function"
      ? options.renderDetailHtml(activeWord, safeIdx, list)
      : renderDefaultWordCardHtml(activeWord, safeIdx, list.length, isEn);

  return (
    `<div class="md-master-detail" data-master-detail="true" data-active-index="${safeIdx}">` +
    `<div class="md-master-strip" role="tablist" aria-label="${isEn ? "Words in verse" : "Palabras del versículo"}">${tabsHtml}</div>` +
    `<div class="md-detail-card" role="tabpanel" data-master-detail-card="true">${detailInner}</div>` +
    `</div>`
  );
}

function renderMasterDetailNavControlsHtml({ activeIdx = 0, total = 1, isEn = false, barClass = "md-detail-nav", showCounter = false } = {}) {
  const prevDisabled = activeIdx <= 0 ? " disabled" : "";
  const nextDisabled = activeIdx >= total - 1 ? " disabled" : "";
  const btns =
    `<button type="button" class="uls-chip" data-md-nav="prev" aria-label="${isEn ? "Previous word" : "Palabra anterior"}"${prevDisabled}>←</button>` +
    `<button type="button" class="uls-chip" data-md-nav="next" aria-label="${isEn ? "Next word" : "Siguiente palabra"}"${nextDisabled}>→</button>`;
  if (showCounter) {
    return `<div class="ek-row-between ${barClass}"><span class="ek-meta md-detail-counter">${activeIdx + 1}/${total}</span><div class="ek-row-wrap">${btns}</div></div>`;
  }
  return `<div class="${barClass}">${btns}</div>`;
}

function renderDefaultWordCardHtml(word = {}, idx = 0, total = 1, isEn = false) {
  const rows = Array.isArray(word.descriptors) ? word.descriptors : [];
  const gridHtml = rows
    .slice(0, 15)
    .map(
      (entry) =>
        `<div class="md-15col-cell"><dt>${escapeMdHtml(entry.label || entry.key || "")}</dt><dd>${escapeMdHtml(entry.value || "—")}</dd></div>`,
    )
    .join("");
  return (
    `<div class="md-detail-head">` +
    `<strong>${escapeMdHtml(word.surface || word.form || "")}</strong> ` +
    `<span class="ek-meta">${idx + 1}/${total}</span>` +
    renderMasterDetailNavControlsHtml({ activeIdx: idx, total, isEn, barClass: "md-detail-nav", showCounter: false }) +
    `</div>` +
    `<dl class="md-15col-grid">${gridHtml}</dl>`
  );
}

/**
 * Renderiza la tira horizontal de chips y barra `←/→` para las tarjetas 15-col de Estudio (`SLICE-EKO-HIG15-13`).
 */
export function renderStudyMasterStripHtml(rows = [], options = {}, activeStrongTarget = "", isEn = false) {
  if (!Array.isArray(rows) || !rows.length) return { activeCardIdx: 0, html: "" };
  let activeCardIdx = 0;
  if (Number.isInteger(options.activeWordIdx) && options.activeWordIdx >= 0 && options.activeWordIdx < rows.length) {
    activeCardIdx = options.activeWordIdx;
  } else if (activeStrongTarget) {
    const hit = rows.findIndex((r) => String(r.c07_strong_id || "").trim().toUpperCase() === activeStrongTarget);
    if (hit >= 0) activeCardIdx = hit;
  }
  const windowSize = 4;
  const winStart = Math.max(0, Math.min(Math.max(0, rows.length - windowSize), activeCardIdx - Math.floor(windowSize / 2)));
  const winEnd = winStart + windowSize;
  const chips = rows
    .map((r, idx) => {
      const isSel = idx === activeCardIdx;
      const inWindow = idx >= winStart && idx < winEnd;
      const surf = String(r.c05_orig_text || r.c04_lemma || `#${idx + 1}`).trim();
      const gloss = String(r.c12_gloss_es || "").trim();
      return (
        `<button type="button" role="tab" class="uls-chip md-master-chip${isSel ? " is-active" : ""}" ` +
        `data-study-word-idx="${idx}" data-strong-id="${escapeMdHtml(r.c07_strong_id)}" ` +
        `aria-selected="${isSel ? "true" : "false"}" tabindex="${isSel ? "0" : "-1"}"${inWindow ? "" : " hidden"}>` +
        `${idx + 1}. ${escapeMdHtml(surf)}${gloss && gloss !== "∅" ? ` <small>${escapeMdHtml(gloss)}</small>` : ""}` +
        `</button>`
      );
    })
    .join("");
  return {
    activeCardIdx,
    html: (
      `<div class="subtabs-bar md-master-strip" role="tablist" data-window-start="${winStart}" data-window-size="${windowSize}" aria-label="${isEn ? "Words in active verse" : "Palabras del versículo"}">${chips}</div>` +
      renderMasterDetailNavControlsHtml({ activeIdx: activeCardIdx, total: rows.length, isEn, barClass: "md-detail-nav-bar", showCounter: true })
    ),
  };
}

/**
 * Conmuta la tarjeta enfocada en Estudio (`1. Palabras`) sincronizando chips, visibilidad y navegación `←/→`.
 */
export function selectStudyMasterWordIndex(containerEl, targetIdx) {
  if (!containerEl || typeof containerEl.querySelectorAll !== "function") return null;
  const cards = Array.from(containerEl.querySelectorAll(".leipzig-14col-card") || []);
  const strip = containerEl.querySelector?.(".md-master-strip");
  if (!strip || !cards.length) return null;
  const safeIdx = Math.max(0, Math.min(cards.length - 1, Number(targetIdx) || 0));
  const windowSize = 4;
  const winStart = Math.max(0, Math.min(Math.max(0, cards.length - windowSize), safeIdx - Math.floor(windowSize / 2)));
  const winEnd = winStart + windowSize;
  strip.setAttribute?.("data-window-start", String(winStart));
  cards.forEach((card, i) => {
    const isHit = i === safeIdx;
    card.hidden = !isHit;
    card.classList?.toggle?.("is-active-strong", isHit);
    card.setAttribute?.("aria-selected", isHit ? "true" : "false");
  });
  Array.from(strip.querySelectorAll?.("[data-study-word-idx]") || []).forEach((chip, i) => {
    const isSel = i === safeIdx;
    chip.hidden = !(i >= winStart && i < winEnd);
    chip.classList?.toggle?.("is-active", isSel);
    chip.setAttribute?.("aria-selected", isSel ? "true" : "false");
    chip.setAttribute?.("tabindex", isSel ? "0" : "-1");
  });
  const counterEl = containerEl.querySelector?.(".md-detail-counter");
  if (counterEl) counterEl.textContent = `${safeIdx + 1}/${cards.length}`;
  const prevBtn = containerEl.querySelector?.('[data-md-nav="prev"]');
  const nextBtn = containerEl.querySelector?.('[data-md-nav="next"]');
  if (prevBtn) prevBtn.disabled = safeIdx <= 0;
  if (nextBtn) nextBtn.disabled = safeIdx >= cards.length - 1;
  return cards[safeIdx] || null;
}

/**
 * Monta un widget Maestro-Detalle completo y enlaza roving tabindex + clic en chips y botones `←/→`.
 */
function mountMasterDetailController(hostEl, words = [], initialIndex = 0, options = {}) {
  if (!hostEl) return null;
  let currentIndex = Math.max(0, Math.min(Math.max(0, words.length - 1), Number(initialIndex) || 0));
  const paint = (nextIdx, restoreFocusSelector = null) => {
    currentIndex = Math.max(0, Math.min(Math.max(0, words.length - 1), Number(nextIdx) || 0));
    hostEl.innerHTML = renderWordMasterDetailHtml(words, currentIndex, options);
    const strip = hostEl.querySelector?.(".md-master-strip");
    if (strip) {
      attachRovingTabindex(strip, '[role="tab"]', {
        activateOnArrow: true,
        onSelect: (_el, idx) => {
          if (idx !== currentIndex) {
            paint(idx, `[data-master-idx="${idx}"]`);
            options.onIndexChange?.(idx, words[idx]);
          }
        },
      });
    }
    if (restoreFocusSelector) {
      hostEl.querySelector?.(restoreFocusSelector)?.focus?.();
    }
  };
  const onClick = (event) => {
    const tab = event?.target?.closest?.("[data-master-idx]");
    if (tab) {
      const idx = Number(tab.getAttribute("data-master-idx"));
      if (Number.isInteger(idx) && idx !== currentIndex) {
        paint(idx, `[data-master-idx="${idx}"]`);
        options.onIndexChange?.(idx, words[idx]);
      }
      return;
    }
    const nav = event?.target?.closest?.("[data-md-nav]");
    if (nav && !nav.disabled) {
      const dir = nav.getAttribute("data-md-nav") === "prev" ? -1 : 1;
      const next = Math.max(0, Math.min(words.length - 1, currentIndex + dir));
      if (next !== currentIndex) {
        paint(next);
        options.onIndexChange?.(next, words[next]);
      }
    }
  };
  hostEl.addEventListener?.("click", onClick);
  paint(currentIndex);
  return {
    getIndex: () => currentIndex,
    setIndex: (idx) => paint(idx),
    destroy: () => hostEl.removeEventListener?.("click", onClick),
  };
}

/**
 * Limita el número de `<details open>` simultáneos dentro de una vista inspectora (`<= 8` por defecto).
 */
export function enforceAccordionDisclosureBudget(containerEl, maxOpen = 8) {
  if (!containerEl || typeof containerEl.querySelectorAll !== "function") return 0;
  const budget = Math.max(1, Number(maxOpen) || 8);
  const details = Array.from(containerEl.querySelectorAll("details") || []).filter(
    (el) => el && el.tagName === "DETAILS" && !el.hidden,
  );
  let openCount = 0;
  for (const det of details) {
    if (det.open) {
      openCount += 1;
      if (openCount > budget) det.open = false;
    }
  }
  return Math.min(openCount, budget);
}

/**
 * Enlaza un inspector modal unificado sobre `<dialog>` nativo con cierre Escape/backdrop y tope de `<details>`.
 */
export function bindTopLayerDialogInspector(
  dialogEl,
  { triggerEl = null, maxOpenDetails = 8, onToggle = null, controller = null } = {},
) {
  if (!dialogEl) return null;
  let lastFocused = triggerEl || null;
  const open = (opener = triggerEl) => {
    lastFocused = opener || lastFocused;
    enforceAccordionDisclosureBudget(dialogEl, maxOpenDetails);
    if (controller && typeof controller.open === "function") {
      controller.open(lastFocused);
    } else if (typeof dialogEl.showModal === "function" && !dialogEl.open) {
      dialogEl.showModal();
    } else {
      dialogEl.open = true;
    }
    dialogEl.setAttribute?.("data-top-layer-inspector", "open");
    onToggle?.(true);
  };
  const close = () => {
    if (controller && typeof controller.close === "function") {
      controller.close();
    } else if (typeof dialogEl.close === "function" && dialogEl.open) {
      dialogEl.close();
    } else {
      dialogEl.open = false;
    }
    dialogEl.removeAttribute?.("data-top-layer-inspector");
    onToggle?.(false);
    if (!controller) lastFocused?.focus?.();
  };
  const onCancel = (ev) => {
    ev?.preventDefault?.();
    close();
  };
  const onBackdropClick = (ev) => {
    if (ev?.target === dialogEl) close();
  };
  if (!controller) {
    dialogEl.addEventListener?.("cancel", onCancel);
    dialogEl.addEventListener?.("click", onBackdropClick);
  }
  return {
    isOpen: () => Boolean(dialogEl.open),
    open,
    close,
    destroy: () => {
      if (!controller) {
        dialogEl.removeEventListener?.("cancel", onCancel);
        dialogEl.removeEventListener?.("click", onBackdropClick);
      }
    },
  };
}
