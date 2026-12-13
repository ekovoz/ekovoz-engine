// ============================================================================
// web/mostrador/study_word_pager.js — Paginador Foveal de 20 Palabras (Gaveta Estudio)
// Evita desbordamiento vertical >3.5x en capítulos largos (Salmo 119) y desacopla Study LOC.
// ============================================================================

export function resolveDefaultStudyPageSize(win = globalThis?.window) {
  const w = Number(win?.innerWidth || 0);
  return w > 0 && w < 768 ? 8 : 18;
}

export function sliceStudyWordsPage(rows = [], page = 1, pageSize = 20) {
  const safeRows = Array.isArray(rows) ? rows : [];
  const totalItems = safeRows.length;
  const limit = Math.max(1, Number(pageSize) || 20);
  const totalPages = Math.max(1, Math.ceil(totalItems / limit));
  const safePage = Math.max(1, Math.min(totalPages, Number(page) || 1));
  const startIndex = (safePage - 1) * limit;
  const endIndex = Math.min(totalItems, startIndex + limit);
  return {
    items: safeRows.slice(startIndex, endIndex),
    page: safePage,
    pageSize: limit,
    totalPages,
    totalItems,
    startIndex,
    endIndex,
  };
}

export function renderStudyWordPagerHtml({
  page = 1,
  totalPages = 1,
  totalItems = 0,
  startIndex = 0,
  endIndex = 0,
  pageSize = 18,
  uiLocale = "es",
} = {}) {
  if (totalItems < 5 && totalPages <= 1) return "";
  if (totalItems <= 0) return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const prevDisabled = page <= 1 ? " disabled" : "";
  const nextDisabled = page >= totalPages ? " disabled" : "";
  const stepN = Math.max(5, Math.min(18, Number(pageSize) || 18));
  const rangeText = `${startIndex + 1}–${endIndex} / ${totalItems} · 5–18`;
  return (
    `<nav id="studyWordPagerBar" class="ek-row-between ek-mt-xs" data-study-pager-window="5-18" aria-label="${isEn ? "Word list pagination" : "Paginación de palabras"}">` +
    `<button type="button" class="uls-chip" data-study-word-page="prev" data-target-page="${Math.max(1, page - 1)}"${prevDisabled}>← ${isEn ? `Prev ${stepN}` : `${stepN} anteriores`}</button>` +
    `<span class="ek-meta">${rangeText}</span>` +
    `<button type="button" class="uls-chip" data-study-word-page="next" data-target-page="${Math.min(totalPages, page + 1)}"${nextDisabled}>${isEn ? `Next ${stepN}` : `${stepN} siguientes`} →</button>` +
    `</nav>`
  );
}

export function bindStudyWordPagerEvents({ containerEl, state, onPageChange } = {}) {
  if (!containerEl || typeof containerEl.addEventListener !== "function") return false;
  if (containerEl._studyPagerBound) return true;
  containerEl._studyPagerBound = true;
  containerEl.addEventListener("click", (ev) => {
    const btn = ev?.target?.closest?.("[data-study-word-page]");
    if (!btn || btn.disabled) return;
    const targetPage = Math.max(1, Number(btn.getAttribute?.("data-target-page")) || 1);
    if (state && typeof state === "object") {
      state.studyWordPage = targetPage;
    }
    if (typeof onPageChange === "function") {
      onPageChange(targetPage);
    }
  });
  return true;
}
