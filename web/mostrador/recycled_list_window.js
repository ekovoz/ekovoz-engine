// ============================================================================
// web/mostrador/recycled_list_window.js — Ventana Reciclada Acotada (<= 36)
// Evita inflado DOM y sobrecarga Cowan en Bóveda Offline (262 .ekpack),
// Selector Políglota (7,164 SIL) y Escalera CELF-250 (`SLICE-APA-13`).
// ============================================================================

export const DEFAULT_RECYCLED_WINDOW_CAP = 36;

export function sliceRecycledWindow(
  items = [],
  { page = 1, pageSize = 12, cap = DEFAULT_RECYCLED_WINDOW_CAP } = {},
) {
  const safeItems = Array.isArray(items) ? items : [];
  const totalItems = safeItems.length;
  const maxCap = Math.max(1, Number(cap) || DEFAULT_RECYCLED_WINDOW_CAP);
  const limit = Math.max(1, Math.min(maxCap, Number(pageSize) || 12));
  const totalPages = Math.max(1, Math.ceil(totalItems / limit));
  const safePage = Math.max(1, Math.min(totalPages, Number(page) || 1));
  const startIndex = (safePage - 1) * limit;
  const endIndex = Math.min(totalItems, startIndex + limit);
  return {
    items: safeItems.slice(startIndex, endIndex),
    page: safePage,
    pageSize: limit,
    totalPages,
    totalItems,
    startIndex,
    endIndex,
  };
}

export function renderRecycledPagerHtml({
  page = 1,
  totalPages = 1,
  totalItems = 0,
  startIndex = 0,
  endIndex = 0,
  uiLocale = "es",
  attrName = "data-recycled-page",
  pagerId = "",
} = {}) {
  if (totalPages <= 1 || totalItems <= 0) return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const prevDisabled = page <= 1 ? " disabled" : "";
  const nextDisabled = page >= totalPages ? " disabled" : "";
  const idAttr = pagerId ? ` id="${pagerId}"` : "";
  return (
    `<nav${idAttr} class="ek-row-between ek-mt-xs recycled-window-pager" aria-label="${isEn ? "List pagination" : "Paginación de lista"}">` +
    `<button type="button" class="uls-chip" ${attrName}="${Math.max(1, page - 1)}"${prevDisabled}>← ${isEn ? "Previous" : "Anterior"}</button>` +
    `<span class="ek-meta">${startIndex + 1}–${endIndex} / ${totalItems}</span>` +
    `<button type="button" class="uls-chip" ${attrName}="${Math.min(totalPages, page + 1)}"${nextDisabled}>${isEn ? "Next" : "Siguiente"} →</button>` +
    `</nav>`
  );
}
