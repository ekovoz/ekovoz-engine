// ============================================================================
// web/mostrador/share_card_panel.js — Subpanel de Tarjeta Social OpenGraph,
// Postal Imprimible A6, Enlace Directo y Banner de Obra (`SLICE-H17A-12`).
// ============================================================================

import { buildCssPagedMediaPrintHtml } from "./bimodal_tanda_print.js";
import { resolveCanonicalBlockCode } from "./dosis.js";
import { isRtlLocale } from "./i18n.js";
import { renderStationeryPostcardHtml } from "./print_work_and_photocopy.js";
import { ROSETTA_66_BOOKS } from "./reference.js";
import { mountShareOpenGraphSocialCardPanel } from "./social_and_photocopy_cards.js";
import { resolveSafeDownloadFilename } from "./stealth_filename.js";

function formatHumanPostcardRef(state, isEn) {
  const code = String(state?.book || "GEN").trim().toUpperCase();
  const ch = Number(state?.chapter) || 1;
  const v = Number(state?.verse) || 1;
  const meta = ROSETTA_66_BOOKS.find((b) => b.code === code) || null;
  const locEntry = state?.localizedBookNames?.[code];
  const locName = typeof locEntry === "string" ? locEntry : (locEntry?.name || locEntry?.long || "");
  const bookTitle = locName || (isEn ? meta?.en : meta?.es) || meta?.en || code;
  return `${bookTitle} ${ch}:${v}`;
}

export function renderShareCardAndPostcardSubpanel({
  ensureShareChildHost,
  state,
  targetDoc,
  getEl,
  activeVerseText,
  activeLang,
  isEn,
  hydrateShareAndAuditDrawer,
} = {}) {
  const ogHost = ensureShareChildHost("shareOpenGraphCardPanel", "graphics");
  if (ogHost) {
    const blk = resolveCanonicalBlockCode(state.book || "GEN", state.chapter || 1, state.verse || 1);
    const ogFilename = resolveSafeDownloadFilename(state, {
      kind: "opengraph_png",
      blockNumber: blk.blockNumber || 1,
    });
    mountShareOpenGraphSocialCardPanel({
      ogHost,
      state,
      activeVerseText,
      activeLang,
      targetDoc,
      getEl,
      ogFilename,
      rehydrateDrawer: hydrateShareAndAuditDrawer,
    });
  }

  const stationeryHost = getEl("stationeryCardPanel", targetDoc);
  if (stationeryHost) {
    const blk = resolveCanonicalBlockCode(state.book || "GEN", state.chapter || 1, state.verse || 1);
    const refLabel = formatHumanPostcardRef(state, isEn);
    const curLang = String(state.lang || "es").trim() || "es";
    const postalHtml = buildCssPagedMediaPrintHtml({
      lang: curLang,
      book: state.book || "GEN",
      chapter: state.chapter || 1,
      verse: state.verse || 1,
      verses: [{ ref: refLabel, text: activeVerseText }],
      columns: 1,
      fontPt: 11.5,
      paper: "a4",
      duplex: false,
      dir: isRtlLocale(curLang) ? "rtl" : "ltr",
    });
    stationeryHost.innerHTML = renderStationeryPostcardHtml({
      osis: `${state.book || "GEN"}.${state.chapter || 1}.${state.verse || 1}`,
      refLabel,
      verseText: activeVerseText,
      postalHref: `data:text/html;charset=utf-8,${encodeURIComponent(postalHtml)}`,
      postalDownload: resolveSafeDownloadFilename(state, {
        kind: "postal_a6",
        blockNumber: blk.blockNumber || 1,
      }),
      isEn,
    });
  }
}
