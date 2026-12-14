// ============================================================================
// web/mostrador/register_control_view.js — Control de Registro + Modo Confusión
// Insignia persistente fuera de `Aa` + Recomendación Se-Bridge (`Bolton 2014`).
// Extraído de stage_dom_bindings.js / chrome_and_plane_bindings.js (`SLICE-OPT-B08`).
// ============================================================================

import { formatSeBridgeRecommendationChipHtml } from "./bridge_and_chapter.js";
import { resolveSeBridgeRecommendation } from "./language_capability_core.js";

/**
 * Calcula estado y etiqueta humana para la insignia persistente de registro/puente.
 * Oculta en lectura normal (`intergeneracional` sin puente) para mantener cromo limpio.
 */
export function formatRegisterModeBadgeState({
  register = "intergeneracional",
  lang = "es",
  bridgeLang = "",
  uiLocale = "es",
} = {}) {
  const normReg = String(register || "intergeneracional").trim().toLowerCase();
  const cleanBridge = String(bridgeLang || "").trim();
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const isClassic = normReg === "clasica" || String(lang || "").toLowerCase() === "es-1909";
  const isBilingual = normReg === "bilingue" || Boolean(cleanBridge);
  if (!isClassic && !isBilingual) {
    const text = isEn ? "Clear reading" : "Lectura clara";
    const ariaLabel = isEn
      ? "Active reading mode: Clear reading"
      : "Modo de lectura activo: Lectura clara";
    return { hidden: false, mode: "intergeneracional", text, ariaLabel };
  }
  if (isBilingual) {
    const srcIso = String(lang || "es").split("-")[0].toUpperCase();
    const brIso = cleanBridge ? cleanBridge.toUpperCase() : "";
    const pair = brIso ? `${srcIso}+${brIso}` : srcIso;
    const text = isEn ? `Bilingual (${pair})` : `Bilingüe (${pair})`;
    const ariaLabel = isEn
      ? `Active reading mode: Bilingual (${pair})`
      : `Modo de lectura activo: Bilingüe (${pair})`;
    return { hidden: false, mode: "bilingue", text, ariaLabel };
  }
  const text = isEn ? "Classic 1909" : "Clásica 1909";
  const ariaLabel = isEn
    ? "Active reading mode: Classic 1909"
    : "Modo de lectura activo: Clásica 1909";
  return { hidden: false, mode: "clasica", text, ariaLabel };
}

/**
 * Sincroniza `#activeRegisterModeBadge` y `#registerBridgeChipSlot` desde `state`.
 */
export function syncRegisterModeBadgeDom(targetDoc, getEl, state = {}, { dataLayer = null } = {}) {
  if (!targetDoc || typeof getEl !== "function") return null;
  const uiLocale = state.uiLocale || "es";
  const badgeState = formatRegisterModeBadgeState({
    register: state.register,
    lang: state.lang,
    bridgeLang: state.bridgeLang,
    uiLocale,
  });
  const badgeEl = getEl("activeRegisterModeBadge", targetDoc);
  if (badgeEl) {
    badgeEl.hidden = badgeState.hidden;
    badgeEl.textContent = badgeState.text;
    badgeEl.setAttribute?.("data-register-mode", badgeState.mode);
    badgeEl.setAttribute?.("aria-label", badgeState.ariaLabel || "");
  }
  for (const [id, mode] of [["btnRegIntergeneracional", "intergeneracional"], ["btnRegClasica", "clasica"], ["btnRegBilingue", "bilingue"]]) {
    const b = getEl(id, targetDoc);
    if (!b) continue;
    b.setAttribute?.("aria-pressed", badgeState.mode === mode ? "true" : "false");
    b.classList?.toggle?.("is-selected", badgeState.mode === mode);
  }

  const availableBooks =
    Number(state.availableBooksCount) ||
    Number(dataLayer?.getPackBooksCount?.(state.lang)) ||
    Number(state.hydratedPacks24?.find?.((p) => p?.lang === state.lang)?.booksCount) ||
    66;
  const rec = resolveSeBridgeRecommendation({
    iso: state.lang || "es",
    seBridgeIndex: state.seBridgeIndex || dataLayer?.seBridgeIndex || null,
    availableBooksCount: availableBooks,
    ssotEntry: state.ssotEntry || null,
    sources: { packs24: state.availablePackLangs24 || [], fullPacks24: state.hydratedPacks24 || [] },
  });
  const showChip = Boolean(
    (rec.partialCorpus || rec.hasSeBridge) &&
    rec.recommendedBridgeCode &&
    rec.recommendedBridgeCode !== String(state.bridgeLang || "").trim().toLowerCase(),
  );
  const slotEl = getEl("registerBridgeChipSlot", targetDoc);
  if (slotEl) {
    slotEl.innerHTML = showChip
      ? formatSeBridgeRecommendationChipHtml({ recommendedBridgeCode: rec.recommendedBridgeCode, uiLocale })
      : "";
    slotEl.hidden = !showChip;
  }
  return badgeState;
}

/** Enlaza controles de registro, idioma puente, badge anti-error de modo y chip Se-Bridge. */
function bindRegisterAndBridgeControls({
  state = {}, targetDoc = null, getEl = null, navigate = null, dataLayer = null,
  renderViewportFromState = null, syncUrlFromState = null, hydratePrintDrawerPanels = null, openAppearancePopover = null,
} = {}) {
  if (!targetDoc || typeof getEl !== "function") return () => { };
  const syncDom = () => syncRegisterModeBadgeDom(targetDoc, getEl, state, { dataLayer });
  const regConfigs = [
    ["btnRegIntergeneracional", () => ({ lang: state.lang === "es-1909" ? "es" : state.lang, register: "intergeneracional" })],
    ["btnRegClasica", () => ({ lang: state.lang === "es-1909" ? "es" : state.lang, register: "clasica" })],
    ["btnRegBilingue", () => ({ register: "bilingue" })],
  ];
  for (const [id, buildNav] of regConfigs) {
    const btn = getEl(id, targetDoc);
    if (btn && typeof btn.addEventListener === "function" && !btn._registerBound) {
      btn._registerBound = true;
      btn.addEventListener("click", async () => {
        if (typeof navigate === "function") await navigate(buildNav(), targetDoc);
        syncDom();
      });
    }
  }

  const bridgeSelect = getEl("bibleBridgeLangSelect", targetDoc);
  if (bridgeSelect && typeof bridgeSelect.addEventListener === "function") {
    if (state.bridgeLang) bridgeSelect.value = state.bridgeLang;
    if (!bridgeSelect._bridgeBound) {
      bridgeSelect._bridgeBound = true;
      bridgeSelect.addEventListener("change", async (e) => {
        const chosenBridge = String(e?.target?.value || bridgeSelect.value || "").trim();
        state.bridgeLang = chosenBridge;
        state.lastBridgeLang = chosenBridge;
        if (typeof navigate === "function") {
          await navigate({ lang: state.lang, register: state.register || "bilingue" }, targetDoc);
        }
        renderViewportFromState?.(targetDoc);
        syncUrlFromState?.(targetDoc, { push: false });
        await hydratePrintDrawerPanels?.(targetDoc);
        syncDom();
      });
    }
  }

  const badgeEl = getEl("activeRegisterModeBadge", targetDoc);
  if (badgeEl && typeof badgeEl.addEventListener === "function" && !badgeEl._registerBadgeBound) {
    badgeEl._registerBadgeBound = true;
    badgeEl.addEventListener("click", () => {
      if (typeof openAppearancePopover === "function") openAppearancePopover({ focusRegister: true });
    });
  }
  const slotEl = getEl("registerBridgeChipSlot", targetDoc);
  if (slotEl && typeof slotEl.addEventListener === "function" && !slotEl._bridgeChipBound) {
    slotEl._bridgeChipBound = true;
    slotEl.addEventListener("click", async (ev) => {
      const chip = ev?.target?.closest?.("[data-bridge-recommend]");
      const bridgeCode = String(chip?.getAttribute?.("data-bridge-recommend") || "").trim();
      if (!bridgeCode) return;
      state.bridgeLang = bridgeCode;
      state.lastBridgeLang = bridgeCode;
      if (bridgeSelect) bridgeSelect.value = bridgeCode;
      if (typeof navigate === "function") await navigate({ lang: state.lang, register: "bilingue" }, targetDoc);
      syncDom();
    });
  }
  syncDom();
  return syncDom;
}
export function mountReadingRegisterControlsInAppearance(opts = {}) {
  opts?.getEl?.("bibleRegisterSelector", opts?.targetDoc)?.setAttribute?.("data-register-host", "appearance");
  opts?.getEl?.("bibleOrthographyPills", opts?.targetDoc)?.setAttribute?.("data-ortho-host", "appearance");
  return bindRegisterAndBridgeControls(opts);
}
