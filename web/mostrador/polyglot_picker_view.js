import { formatSeBridgeRecommendationChipHtml, escapeHtml } from "./bridge_and_chapter.js";
import { SEED_PACKS_FALLBACK_COUNT } from "./data_layer_catalog.js";
import { resolveEvangeliosRehydrateTarget } from "./evangelios.js";
import {
  resolveSeBridgeRecommendation,
  indexRegionShards,
  searchLanguages,
  localizeBridgeLangSelectLabels,
  partitionLanguagesTier1AndLongTail,
  renderDecoupledLanguageSelectorHtml,
  lookupSeBridgeForIso,
  getHostedCorpusCount,
  isHostedCorpusLanguage,
  loadSeBridgeIndexSingleFlight,
  resolveLanguageCapabilities,
} from "./lang_funnel.js";
import { hydratePackLanguagesFromManifest } from "./orthography_wfst.js";
import { syncAppearanceTriggerBadge } from "./surface_compositor.js";

// --- [recycled_list_window.js] ---
// ============================================================================
// web/mostrador/recycled_list_window.js — Ventana Reciclada Acotada (<= 36)
// Evita inflado DOM y sobrecarga Cowan en Bóveda Offline (262 .ekpack),
// Selector Políglota (7,164 SIL) y Escalera CELF-250 (`SLICE-APA-13`).
// ============================================================================

const DEFAULT_RECYCLED_WINDOW_CAP = 36;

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

// --- [register_control_view.js] ---
// ============================================================================
// web/mostrador/register_control_view.js — Control de Registro + Modo Confusión
// Insignia persistente fuera de `Aa` + Recomendación Se-Bridge (`Bolton 2014`).
// Extraído de stage_dom_bindings.js / chrome_and_plane_bindings.js (`SLICE-OPT-B08`).
// ============================================================================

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
    return { hidden: true, mode: "intergeneracional", text: "", ariaLabel: "" };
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
export function bindRegisterAndBridgeControls({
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
  const badgeBtn = getEl("activeRegisterModeBadge", targetDoc);
  if (badgeBtn && !badgeBtn._openPickerBound && typeof badgeBtn.addEventListener === "function") {
    badgeBtn._openPickerBound = true;
    badgeBtn.addEventListener("click", () => {
      const dlg = getEl("languagePickerDialog", targetDoc);
      const det = getEl("pickerScriptDetails", targetDoc);
      if (det) det.open = true;
      if (dlg && !dlg.open) {
        if (typeof dlg.showModal === "function") dlg.showModal();
        else dlg.setAttribute?.("open", "");
      }
    });
  }
  syncDom();
  return syncDom;
}

// --- [polyglot_picker_view.js] ---
// ============================================================================
// web/mostrador/polyglot_picker_view.js — Selector Políglota Limpio (<= 12 filas)
// Vive dentro de `<dialog id="languagePickerDialog">` fuera de `<header>` (`D05-HIG18`).
// Explorador geográfico 7,164 extraído a `web/datos/census_geo_explorer.js`.
// ============================================================================

export const POLYGLOT_RECYCLED_WINDOW_CAP = 12;

/**
 * Crea o reutiliza una ventana DOM acotada de máximo 36 nodos `[data-polyglot-row]`
 * sin inflar el DOM cuando se recorren las 7,164 lenguas SIL (`GOLD-684`).
 */
function ensurePolyglotRecycledWindowRows(hostEl, totalSlots = POLYGLOT_RECYCLED_WINDOW_CAP, targetDoc = null) {
  if (!hostEl) return [];
  const cap = Math.max(1, Math.min(POLYGLOT_RECYCLED_WINDOW_CAP, Number(totalSlots) || POLYGLOT_RECYCLED_WINDOW_CAP));
  if (Array.isArray(hostEl._recycledRows) && hostEl._recycledRows.length === cap) {
    return hostEl._recycledRows;
  }
  const createEl = typeof targetDoc?.createElement === "function"
    ? (tag) => targetDoc.createElement(tag)
    : null;
  const rows = [];
  if (createEl && typeof hostEl.appendChild === "function") {
    hostEl.innerHTML = "";
    for (let i = 0; i < cap; i += 1) {
      const btn = createEl("button");
      btn.type = "button";
      btn.className = "uls-chip polyglot-window-row";
      btn.setAttribute?.("role", "option");
      btn.setAttribute?.("data-polyglot-row", String(i));
      btn.hidden = true;
      hostEl.appendChild(btn);
      rows.push(btn);
    }
  }
  hostEl._recycledRows = rows;
  return rows;
}

/**
 * Proyecta hasta `<= 36` lenguas en la ventana reciclada y retorna el subconjunto renderizado.
 */
function cleanPolyglotLabel(rawLabel = "", code = "") {
  const clean = String(rawLabel || code || "").trim();
  const c = String(code || "").trim().toLowerCase();
  const stripped = clean.replace(/^[\u{1F1E6}-\u{1F1FF}]{2}\s*/u, "").trim();
  if (!c) return stripped;
  const rxDup = new RegExp(`\\(${c}\\)\\s*·\\s*${c}$`, "i");
  return stripped.replace(rxDup, `(${c})`).trim();
}

export function renderPolyglotRecycledWindow(hostEl, entries = [], { activeLang = "", targetDoc = null } = {}) {
  const sliced = sliceRecycledWindow(entries, { page: 1, pageSize: POLYGLOT_RECYCLED_WINDOW_CAP, cap: POLYGLOT_RECYCLED_WINDOW_CAP }).items;
  if (!hostEl) return sliced;
  hostEl.setAttribute?.("data-polyglot-window", "true");
  hostEl.setAttribute?.("data-polyglot-visible-count", String(sliced.length));
  const pool = ensurePolyglotRecycledWindowRows(hostEl, POLYGLOT_RECYCLED_WINDOW_CAP, targetDoc);
  if (pool.length === POLYGLOT_RECYCLED_WINDOW_CAP) {
    for (let i = 0; i < POLYGLOT_RECYCLED_WINDOW_CAP; i += 1) {
      const row = pool[i];
      const item = sliced[i];
      if (!item) {
        row.hidden = true;
        row.setAttribute?.("aria-selected", "false");
        row.removeAttribute?.("data-corpus-lang");
        continue;
      }
      const code = String(item.code || item.iso639_3 || "").trim();
      const label = cleanPolyglotLabel(item.displayLabel || item.name || code, code);
      const isSelected = Boolean(code && code === activeLang);
      row.hidden = false;
      row.innerHTML = code
        ? `[${escapeHtml(code.toUpperCase())}] <bdi dir="auto">${escapeHtml(label)}</bdi>`
        : `<bdi dir="auto">${escapeHtml(label)}</bdi>`;
      row.setAttribute?.("data-corpus-lang", code);
      row.setAttribute?.("data-iso", String(item.iso639_3 || code));
      row.setAttribute?.("aria-selected", isSelected ? "true" : "false");
    }
  } else {
    hostEl.innerHTML = sliced
      .map((item) => {
        const code = String(item.code || item.iso639_3 || "").trim();
        const label = cleanPolyglotLabel(item.displayLabel || item.name || code, code);
        const sel = code === activeLang ? "true" : "false";
        const isoTag = code ? `<span class="ek-iso-tag">${escapeHtml(code.toUpperCase())}</span>` : "";
        return `<button type="button" class="uls-chip polyglot-window-row" role="option" data-polyglot-row="pool" data-corpus-lang="${escapeHtml(code)}" aria-selected="${sel}">${isoTag}<bdi dir="auto">${escapeHtml(label)}</bdi></button>`;
      })
      .join("");
  }
  return sliced;
}

const VERIFIED_BIBLE_AUTONYMS = Object.freeze({
  es: "Español Siglo XXI",
  en: "English",
  pt: "Português",
  fr: "Français",
  de: "Deutsch",
  it: "Italiano",
  he: "עברית · Hebreo bíblico",
  grc: "Ἑλληνική · Griego bíblico",
  ar: "العربية",
  fa: "فارسی",
  ur: "اردو",
  hi: "हिन्दी",
  bn: "বাংলা",
  id: "Bahasa Indonesia",
  sw: "Kiswahili",
  tr: "Türkçe",
  ru: "Русский",
  "zh-Hans": "简体中文",
  "zh-hans": "简体中文",
  "zh-Hant": "繁體中文",
  "zh-hant": "繁體中文",
  ja: "日本語",
  ko: "한국어",
  ukr: "Українська",
  hau: "Hausa",
  stp: "O'dam Tepehuano",
  arp: "Hinónoʼeitíít · Arapaho",
  bre: "Brezhoneg",
  cha: "Finuʼ Chamorro",
  ceb: "Sinugboanon · Cebuano",
  tgl: "Wikang Tagalog",
  vie: "Tiếng Việt",
  ron: "Română",
  ces: "Čeština (Kralická)",
  yor: "Èdè Yorùbá",
});

function resolveVerifiedPackLabel(pack = {}) {
  const code = String(pack?.lang || "").trim();
  const explicitName =
    VERIFIED_BIBLE_AUTONYMS[code] ||
    VERIFIED_BIBLE_AUTONYMS[code.toLowerCase()] ||
    String(pack?.autonym || "").trim() ||
    String(pack?.name || "").trim();
  const fallbackTitle = String(pack?.translationName || "").split(/[:(]/)[0].trim();
  const label = explicitName || fallbackTitle || code.toUpperCase();
  const hasHumanName = Boolean(explicitName || fallbackTitle);
  return { code, label, hasHumanName };
}

function resolveCorpusPackTier(pack = {}) {
  const explicitTier = Number(pack?.tier ?? NaN);
  if (explicitTier === 0 || explicitTier === 1 || explicitTier === 2 || explicitTier === 3) {
    return explicitTier === 0 ? "1" : String(explicitTier);
  }
  const clean = String(pack?.lang || "").trim().toLowerCase();
  const sov = String(pack?.sovereignTier || "").toUpperCase();
  if (sov.includes("TIER_3")) return "3";
  if (sov.includes("TIER_2") || clean === "stp") return "2";
  const books = Number(pack?.booksCount || pack?.canonicalBooksPresent || 0);
  if (books >= 66 || books === 0) return "1";
  if (books >= 27) return "2";
  return "3";
}

export function renderVerifiedCorpusPillsHtml(
  packs = [],
  { activeLang = "es", activeTier = "all", query = "", uiLocale = "es", limit = 4, page = 1 } = {},
) {
  const isEnUi = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanTier = String(activeTier || "all").trim();
  const cleanQ = String(query || "").trim().toLowerCase();
  const cleanActive = String(activeLang || "es").trim().toLowerCase();
  const list = (Array.isArray(packs) ? packs : []).filter((p) => {
    const code = String(p?.lang || "").trim();
    if (!code || code.toLowerCase() === "es-1909" || code.toLowerCase() === "epo") return false;
    if (String(p?.readingRegister || "") === "archaic_hold" || String(p?.status || "") === "archaic_hold") return false;
    const tier = resolveCorpusPackTier(p);
    if (cleanTier !== "all" && tier !== cleanTier) return false;
    if (!cleanQ) return true;
    const autonym =
      p?.autonym || VERIFIED_BIBLE_AUTONYMS[code] || VERIFIED_BIBLE_AUTONYMS[code.toLowerCase()] || p?.name || "";
    const hay = `${code} ${autonym} ${String(p?.name || "")} ${String(p?.translationName || "")} ${String(p?.publicationYear || "")} ${String(p?.ebibleId || "")}`.toLowerCase();
    return hay.includes(cleanQ);
  });

  if (list.length === 0) {
    return `<span class="ek-meta">${isEnUi ? "No verified Bible matches that filter." : "Ninguna Biblia verificada coincide con ese filtro."}</span>`;
  }

  const FEATURED_LANGS = new Set([cleanActive, "es", "en", "pt", "fr", "ar", "hi", "zh-hans", "sw", "ru", "he", "grc", "stp"]);
  const maxItems = Number.isFinite(limit) && limit > 0 ? Math.trunc(limit) : list.length;
  const orderedList = (limit > 0 && !cleanQ && cleanTier === "all" && list.length > maxItems)
    ? [
        ...list.filter((p) => FEATURED_LANGS.has(String(p?.lang || "").trim().toLowerCase())),
        ...list.filter((p) => !FEATURED_LANGS.has(String(p?.lang || "").trim().toLowerCase())),
      ]
    : list;
  const totalPages = Math.max(1, Math.ceil(orderedList.length / Math.max(1, maxItems)));
  const safePage = Math.max(1, Math.min(totalPages, Number(page) || 1));
  const startIdx = (safePage - 1) * maxItems;
  const visiblePacks = orderedList.slice(startIdx, startIdx + maxItems);
  const pillsHtml = visiblePacks
    .map((p) => {
      const tier = resolveCorpusPackTier(p);
      const { code, label, hasHumanName } = resolveVerifiedPackLabel(p);
      const badge =
        tier === "1"
          ? "66"
          : tier === "2"
            ? (code.toLowerCase() === "stp"
              ? (isEnUi ? "27 NT + OT Workshop" : "27 NT + Taller AT")
              : "27 NT")
            : (isEnUi ? "Portion" : "Porción");
      const editionTitle = String(p.translationName || "").trim();
      const pubYear = Number(p.publicationYear || 0);
      const spdxLabel = String(p.spdxLicense || "").trim();
      const credit = String(p.copyrightNotice || "").trim();
      const tooltipParts = [editionTitle || label];
      if (pubYear > 0) tooltipParts.push(`(${pubYear})`);
      if (spdxLabel) tooltipParts.push(`· ${spdxLabel}`);
      if (credit) tooltipParts.push(`— ${credit}`);
      const titleAttr = ` title="${escapeHtml(tooltipParts.join(" "))}"`;
      const yearAttr = pubYear > 0 ? ` data-publication-year="${pubYear}"` : "";
      const pressed = code.toLowerCase() === cleanActive ? ' aria-pressed="true"' : "";
      const tag = code.toUpperCase().replace(/[^A-Z0-9-]/g, "");
      const quickId = `quickLang${code.replace(/(^|-)([a-zA-Z0-9])/g, (_, __, c) => c.toUpperCase()).replace(/[^a-zA-Z0-9]/g, "")}`;
      const humanText = hasHumanName || label.toUpperCase() !== tag ? label : `${label} (${tag})`;
      return (
        `<button type="button" id="${escapeHtml(quickId)}" class="uls-chip" data-i18n-autonym="true" ` +
        `data-corpus-lang="${escapeHtml(code)}" data-corpus-tier="${tier}"${yearAttr}${titleAttr}${pressed}>` +
        `<bdi dir="auto">${escapeHtml(humanText)}</bdi> (${escapeHtml(badge)})</button>`
      );
    })
    .join("\n");
  const overflowNote = totalPages > 1
    ? `<div class="ek-row-between ek-mt-xs" data-verified-pager="true">` +
      `<button type="button" class="uls-chip" data-verified-page="prev" data-target-page="${Math.max(1, safePage - 1)}"${safePage <= 1 ? " disabled" : ""}>←</button>` +
      `<span class="ek-meta">${isEnUi ? `Page ${safePage} / ${totalPages} (${list.length})` : `Pág. ${safePage} / ${totalPages} (${list.length})`}</span>` +
      `<button type="button" class="uls-chip" data-verified-page="next" data-target-page="${Math.min(totalPages, safePage + 1)}"${safePage >= totalPages ? " disabled" : ""}>→</button>` +
      `</div>`
    : "";
  return overflowNote ? `${pillsHtml}\n${overflowNote}` : pillsHtml;
}

/**
 * Conecta el navegador políglota de corpus (7,164 lenguas SIL + catálogo SSOT), el selector de lengua
 * puente libre (`62/38`) y el selector de idioma de interfaz (`uiLocale`) dentro de Preferencias `Aa`.
 */
export function renderScriptureEarthBridgeBannerHtml(
  seMatch,
  { uiLocale = "es", langLabel = "", ooniSeStatus = "ok", regime = "R1", hasVehicularBridges = true } = {},
) {
  if (!seMatch || !seMatch.url) return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const title = langLabel ? `${escapeHtml(langLabel)} · ` : "";
  const badges = Array.isArray(seMatch.badges) && seMatch.badges.length > 0
    ? ` (${escapeHtml(seMatch.badges.join(" · "))})`
    : "";
  const regimeUpper = String(regime || "R1").trim().toUpperCase();
  const connLabel = ooniSeStatus === "blocked"
    ? (isEn ? "Local mirror recommended" : "Espejo local recomendado")
    : ooniSeStatus === "uncertain_no_sample"
      ? (isEn ? "Local backup ready" : "Respaldo local listo")
      : (regimeUpper !== "R1" ? (isEn ? "Direct access available" : "Acceso directo disponible") : "");
  const bridgeTag = hasVehicularBridges
    ? (isEn ? "Regional bridges active (ES/EN/FR/AR)" : "Puentes regionales activos (ES/EN/FR/AR)")
    : (isEn ? "Regional bridges offline" : "Puentes regionales sin conexión");
  const lead = isEn
    ? "Partner catalog link (copyrighted by local partners):"
    : "Catálogo aliado con derechos de socios locales:";
  const cta = isEn ? "Open on ScriptureEarth.org" : "Abrir en ScriptureEarth.org";
  return (
    `<div class="ek-se-bridge-card" data-se-iso="${escapeHtml(seMatch.iso)}" data-ooni-status="${escapeHtml(ooniSeStatus)}" data-regime="${escapeHtml(regime)}" data-vehicular-bridges="${hasVehicularBridges ? "true" : "false"}">` +
    `${title}${lead} <a href="${escapeHtml(seMatch.url)}" target="_blank" rel="noopener noreferrer">${cta}</a>${badges} ` +
    `<div class="ek-row-wrap ek-mt-xs">${connLabel ? `<span class="uls-badge">${escapeHtml(connLabel)}</span>` : ""}<span class="uls-badge">${escapeHtml(bridgeTag)}</span></div>` +
    `</div>`
  );
}

export function bindCorpusPolyglotAndUiPreferences({
  state,
  dataLayer,
  targetDoc,
  getEl,
  navigate,
  setUiLocale,
  updateDoseLinks,
  hydrateEvangeliosSection,
  syncFelicesWithCorpusLang,
  renderViewportFromState,
  syncUrlFromState,
  hydratePrintDrawerPanels,
} = {}) {
  let hydratedPacksCache = [];
  const langPickerDlg = getEl("languagePickerDialog", targetDoc);
  const langFilterInput = getEl("quickLangFilterInput", targetDoc);
  const windowHost = getEl("polyglotRecycledListHost", targetDoc);
  const bridgeSelect = getEl("bibleBridgeLangSelect", targetDoc);
  const tabBiblesBtn = getEl("btnCorpusTabBibles", targetDoc);
  const tabExplorerBtn = getEl("btnCorpusTabExplorer", targetDoc);
  const panelBibles = getEl("corpusPanelBibles", targetDoc);
  const panelExplorer = getEl("corpusPanelExplorer", targetDoc);
  const setCorpusPickerTab = (tab = "bibles") => {
    const isExplorer = tab === "explorer";
    if (panelBibles) panelBibles.hidden = isExplorer;
    if (panelExplorer) panelExplorer.hidden = !isExplorer;
    tabBiblesBtn?.setAttribute?.("aria-selected", isExplorer ? "false" : "true");
    tabExplorerBtn?.setAttribute?.("aria-selected", isExplorer ? "true" : "false");
    state.activeCorpusTab = isExplorer ? "explorer" : "bibles";
  };
  if (state.activeCorpusTab === "explorer") {
    setCorpusPickerTab("explorer");
  }
  if (tabBiblesBtn && typeof tabBiblesBtn.addEventListener === "function") {
    tabBiblesBtn.addEventListener("click", () => setCorpusPickerTab("bibles"));
  }
  if (tabExplorerBtn && typeof tabExplorerBtn.addEventListener === "function") {
    tabExplorerBtn.addEventListener("click", () => {
      setCorpusPickerTab("explorer");
      setTimeout(() => { try { langFilterInput?.focus?.({ preventScroll: true }); } catch { } }, 0);
    });
  }
  if (bridgeSelect) {
    localizeBridgeLangSelectLabels(bridgeSelect, state.uiLocale || "es");
  }

  const ensureRegionIndexLoaded = async () => {
    if (state.regionIndex) return state.regionIndex;
    const catalog = dataLayer ? await dataLayer.loadCatalog() : { languages: [] };
    const shards =
      typeof dataLayer?.loadAllRegionShards === "function" ? await dataLayer.loadAllRegionShards() : [];
    state.regionIndex = indexRegionShards(shards, catalog || { languages: [] });
    return state.regionIndex;
  };

  const getCapSources = () => ({
    hydratedPacks: state.hydratedPacks24,
    availablePackLangs: state.availablePackLangs24,
    catalog: state.catalog,
    offlinePacksCatalog: state.offlinePacksCatalog,
  });

  const projectSeBridgeHint = async (candidateEntry) => {
    if (!windowHost || !candidateEntry) return;
    const rawCode = String(candidateEntry.iso639_3 || candidateEntry.code || "").trim().toLowerCase();
    if (!rawCode || isHostedCorpusLanguage(rawCode, getCapSources())) return;
    const seIdx = await loadSeBridgeIndexSingleFlight();
    state.seBridgeIndex = seIdx;
    const match = lookupSeBridgeForIso(seIdx, rawCode, {
      uiLocale: state.uiLocale || "es",
      regime: state.empiricalRegime || "R1",
      ooniSeStatus: state.ooniSeStatus || "ok",
    });
    let slot = targetDoc?.querySelector?.('[data-se-bridge-slot="true"]') || windowHost._seBridgeSlot || null;
    if (!slot && typeof targetDoc?.createElement === "function" && windowHost.parentNode?.insertBefore) {
      slot = targetDoc.createElement("div");
      slot.className = "ek-muted";
      slot.setAttribute?.("data-se-bridge-slot", "true");
      windowHost.parentNode.insertBefore(slot, windowHost.nextSibling || null);
    }
    if (!slot) return;
    windowHost._seBridgeSlot = slot;
    const isEnUi = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
    const bridgeHtml = renderScriptureEarthBridgeBannerHtml(match, {
      uiLocale: state.uiLocale || "es",
      langLabel: candidateEntry.displayLabel || rawCode,
      ooniSeStatus: state.ooniSeStatus || "ok",
      regime: state.empiricalRegime || "R1",
      hasVehicularBridges: true,
    });
    const covStatus = candidateEntry.openStatusReason || candidateEntry.coverageStatus || (match ? (isEnUi ? "External open bridge available" : "Puente abierto externo disponible") : (isEnUi ? "No open 0-ND pack yet (structural gap)" : "Sin pack abierto 0-ND aún (brecha estructural)"));
    slot.innerHTML = `${bridgeHtml}<div class="ek-mt-xs ek-meta"><span>${escapeHtml(covStatus)}</span></div>`;
    slot.hidden = false;
  };

  const windowCountBadge = getEl("polyglotWindowCountBadge", targetDoc);

  const projectLangChoices = (items = [], { filterQuery = "" } = {}) => {
    const cleanQ = String(filterQuery || "").trim();
    const seenIso = new Set();
    const dedupedItems = [];
    const capSources = getCapSources();
    for (const m of Array.isArray(items) ? items : []) {
      const c1 = String(m?.code || "").trim().toLowerCase();
      const c2 = String(m?.iso639_3 || "").trim().toLowerCase();
      const isoKey = c2 || c1;
      if (!isoKey || seenIso.has(isoKey)) continue;
      const isVerified =
        resolveLanguageCapabilities(c1, capSources).isHosted ||
        resolveLanguageCapabilities(c2, capSources).isHosted;
      if (!cleanQ && isVerified) continue;
      seenIso.add(isoKey);
      dedupedItems.push(
        isVerified
          ? { ...m, sovereignSeal: m.sovereignSeal || "verified" }
          : m,
      );
    }
    const partitioned = partitionLanguagesTier1AndLongTail(dedupedItems, {
      activeWork: state.activeWork || "biblia",
      previewEvangelios: Boolean(state.previewEvangelios),
    });
    const visibleItems = [...partitioned.tier1, ...partitioned.longTail];
    if (windowHost && typeof windowHost.setAttribute === "function") {
      windowHost.setAttribute("data-active-work", partitioned.activeWork);
      windowHost.setAttribute("data-tier1-count", String(partitioned.counts.tier1Count));
      windowHost.setAttribute("data-longtail-count", String(partitioned.counts.longTailCount));
    }
    if (windowHost && typeof targetDoc?.createElement !== "function") {
      windowHost.innerHTML = renderDecoupledLanguageSelectorHtml({
        entries: visibleItems,
        activeLang: state.lang,
        activeWork: state.activeWork || "biblia",
        uiLocale: state.uiLocale || "es",
      });
    }
    const capped = renderPolyglotRecycledWindow(windowHost, visibleItems, { activeLang: state.lang, targetDoc });
    if (windowCountBadge) {
      const isEnUi = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
      windowCountBadge.textContent = capped.length > 0
        ? (isEnUi ? `Showing 1–${capped.length} of 7,164 languages` : `Mostrando 1–${capped.length} de 7,164 lenguas`)
        : (isEnUi ? "0 matches in 7,164 languages" : "0 coincidencias en 7,164 lenguas");
    }
    const firstExternal = capped.find((x) => !isHostedCorpusLanguage(x?.iso639_3 || x?.code || "", capSources));
    if (cleanQ && firstExternal) {
      projectSeBridgeHint(firstExternal).catch(() => {});
    } else if (windowHost?._seBridgeSlot) {
      windowHost._seBridgeSlot.hidden = true;
      windowHost._seBridgeSlot.innerHTML = "";
    }
  };

  const applyCorpusLanguageSelection = async (nextLang, regOverride = null) => {
    const targetLang = String(nextLang || "es").trim() || "es";
    const reg = regOverride || (targetLang === "es-1909" ? "clasica" : state.register);
    await navigate({ lang: targetLang, register: reg }, targetDoc);
    if (state.activeWork === "evangelios" && typeof hydrateEvangeliosSection === "function") {
      const mounted = await hydrateEvangeliosSection(...resolveEvangeliosRehydrateTarget(state));
      const mountedEnc = mounted?.getState?.()?.activeEncounter?.id || "";
      if (state.evangeliosEncounterId && !mountedEnc) {
        state.evangeliosEncounterId = "";
        state.evangeliosWeekId = "";
        syncUrlFromState?.(targetDoc, { push: false });
      }
    } else if (state.activeWork === "felices") {
      await syncFelicesWithCorpusLang(targetLang, targetDoc);
    }
    if (corpusDrawer) {
      corpusDrawer.open = false;
      corpusDrawer.removeAttribute?.("open");
    }
    if (langPickerDlg) {
      try { langPickerDlg.close?.(); } catch { }
      langPickerDlg.open = false;
      langPickerDlg.removeAttribute?.("open");
    }
    if (state.activeModal === "language") state.activeModal = null;
    getEl("sovereignCorpusLangBtn", targetDoc)?.setAttribute?.("aria-expanded", "false");
  };

  const corpusDrawer = getEl("bibleLanguageAndRegisterDrawer", targetDoc);
  const projectOnDemandSilWindow = async (rawQuery = "") => {
    const q = String(rawQuery || "").trim();
    const isEnUi = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
    if (!q) {
      if (windowHost) windowHost.hidden = true;
      renderPolyglotRecycledWindow(windowHost, [], { activeLang: state.lang, targetDoc });
      if (windowCountBadge) {
        windowCountBadge.textContent = isEnUi
          ? "Search name or ISO to explore 7,164 languages (or filter by region)"
          : "Busca nombre o ISO para explorar 7,164 lenguas (o filtra por región)";
      }
      return;
    }
    if (windowHost) windowHost.hidden = false;
    const idx = await ensureRegionIndexLoaded();
    const matched = searchLanguages(idx, q, { limit: POLYGLOT_RECYCLED_WINDOW_CAP });
    projectLangChoices(Array.isArray(matched) ? matched : [], { filterQuery: q });
  };
  const syncWorkLanguagesBarScope = () => {
    const bar = getEl("corpusWorkLanguagesBar", targetDoc);
    if (!bar) return;
    const w = String(state.activeWork || "biblia").toLowerCase();
    const isSisterWork = w === "felices" || w === "evangelios";
    const tierBar = getEl("corpusTierFilterBar", targetDoc);
    const verifiedInput = getEl("verifiedBiblesFilterInput", targetDoc);
    if (tierBar) tierBar.hidden = isSisterWork;
    if (verifiedInput) verifiedInput.hidden = false;
    if (isSisterWork && typeof targetDoc?.createElement === "function") {
      const existing = new Set(
        Array.from(bar.querySelectorAll?.(`[data-work-scope="${w}"]`) || [])
          .map((el) => String(el.getAttribute?.("data-corpus-lang") || "").trim())
          .filter(Boolean),
      );
      if (existing.size === 0) {
        const dynamicLangs = Array.isArray(hydratedPacksCache) && hydratedPacksCache.length > 0
          ? hydratedPacksCache.slice(0, 12).map((p) => [p.lang, resolveVerifiedPackLabel(p).label])
          : [["es", "Español"], ["en", "English"], ["fr", "Français"], ["pt", "Português"]];
        for (const [code, label] of dynamicLangs) {
          if (!code || existing.has(code)) continue;
          existing.add(code);
          const btn = targetDoc.createElement("button");
          btn.type = "button";
          btn.className = "uls-chip";
          btn.setAttribute("data-corpus-lang", code);
          btn.setAttribute("data-work-scope", w);
          btn.setAttribute("data-i18n-autonym", "true");
          btn.innerHTML = `<span class="ek-iso-tag">${String(code).toUpperCase()}</span> ${label}`;
          bar.appendChild?.(btn);
        }
      }
    }
    let anyVisible = false;
    for (const pill of Array.from(bar.querySelectorAll?.("[data-work-scope]") || [])) {
      const sc = pill.getAttribute?.("data-work-scope");
      const show = (sc === "felices" && w === "felices") || (sc === "evangelios" && w === "evangelios");
      pill.hidden = !show;
      if (show) anyVisible = true;
    }
    bar.hidden = !anyVisible;
  };
  syncWorkLanguagesBarScope();
  const hydratePickerOnOpen = () => {
    syncWorkLanguagesBarScope();
    projectOnDemandSilWindow(langFilterInput?.value || "").catch(() => { });
    if (langFilterInput && typeof langFilterInput.focus === "function") {
      setTimeout(() => { try { langFilterInput.focus({ preventScroll: true }); } catch { } }, 0);
    }
  };
  if (corpusDrawer && typeof corpusDrawer.addEventListener === "function") {
    corpusDrawer.addEventListener("toggle", () => { if (corpusDrawer.open) hydratePickerOnOpen(); });
  }
  const corpusLangOpenBtn = getEl("sovereignCorpusLangBtn", targetDoc);
  if (corpusLangOpenBtn && typeof corpusLangOpenBtn.addEventListener === "function") {
    corpusLangOpenBtn.addEventListener("click", () => { hydratePickerOnOpen(); });
  }

  if (langFilterInput && typeof langFilterInput.addEventListener === "function") {
    langFilterInput.addEventListener("input", async (e) => {
      setCorpusPickerTab("explorer");
      await projectOnDemandSilWindow(e?.target?.value ?? langFilterInput.value ?? "");
    });
  }

  if (windowHost && typeof windowHost.addEventListener === "function") {
    windowHost.addEventListener("click", async (e) => {
      const btn = typeof e?.target?.closest === "function" ? e.target.closest("[data-corpus-lang]") : e?.target;
      const targetLang = btn?.getAttribute?.("data-corpus-lang");
      if (targetLang) await applyCorpusLanguageSelection(targetLang);
    });
  }

  if (bridgeSelect && typeof bridgeSelect.addEventListener === "function" && !bridgeSelect._bridgeBound) {
    bridgeSelect._bridgeBound = true;
    if (state.bridgeLang) bridgeSelect.value = state.bridgeLang;
    bridgeSelect.addEventListener("change", async (e) => {
      const chosenBridge = String(e?.target?.value || bridgeSelect.value || "").trim();
      state.bridgeLang = chosenBridge;
      state.lastBridgeLang = chosenBridge;
      await navigate({ lang: state.lang, register: state.register || "bilingue" }, targetDoc);
      renderViewportFromState?.(targetDoc);
      syncUrlFromState?.(targetDoc, { push: false });
      await hydratePrintDrawerPanels?.(targetDoc);
      syncRegisterModeBadgeDom(targetDoc, getEl, state, { dataLayer });
    });
  }

  const boundQuickIds = new Set();
  const quickLangButtons = [
    ["quickLangEs", "es"],
    ["quickLangEn", "en"],
    ["quickLangPt", "pt"],
    ["quickLangFr", "fr"],
    ["quickLangDe", "de"],
    ["quickLangIt", "it"],
    ["quickLangStp", "stp"],
    ["quickLangHe", "he"],
    ["quickLangGrc", "grc"],
    ["quickLangAr", "ar"],
    ["quickLangFa", "fa"],
    ["quickLangUr", "ur"],
    ["quickLangHi", "hi"],
    ["quickLangBn", "bn"],
    ["quickLangId", "id"],
    ["quickLangSw", "sw"],
    ["quickLangTr", "tr"],
    ["quickLangRu", "ru"],
    ["quickLangZhHans", "zh-Hans"],
    ["quickLangJa", "ja"],
    ["quickLangKo", "ko"],
    ["quickLangArp", "arp"],
    ["quickLangBre", "bre"],
    ["quickLangCha", "cha"],
  ];
  for (const [id, fallbackLang] of quickLangButtons) {
    const quickBtn = getEl(id, targetDoc);
    if (quickBtn && typeof quickBtn.addEventListener === "function") {
      boundQuickIds.add(id);
      quickBtn.addEventListener("click", async () => {
        const chosen = quickBtn.getAttribute?.("data-corpus-lang") || fallbackLang;
        await applyCorpusLanguageSelection(chosen);
      });
    }
  }

  const pillsHost = getEl("bibleVerifiedCorpusPills", targetDoc);
  const tierFilterBar = getEl("corpusTierFilterBar", targetDoc);
  const verifiedFilterInput = getEl("verifiedBiblesFilterInput", targetDoc);
  const verifiedHeading = getEl("corpusVerifiedSectionTitle", targetDoc);
  let activeVerifiedTier = "all";
  let verifiedFilterQuery = "";
  let verifiedPage = 1;

  const renderVerifiedPills = () => {
    if (!pillsHost || hydratedPacksCache.length === 0) return;
    boundQuickIds.clear();
    pillsHost.innerHTML = renderVerifiedCorpusPillsHtml(hydratedPacksCache, {
      activeLang: state.lang || "es",
      activeTier: activeVerifiedTier,
      query: verifiedFilterQuery,
      uiLocale: state.uiLocale || "es",
      page: verifiedPage,
    });
  };

  if (tierFilterBar && typeof tierFilterBar.addEventListener === "function") {
    tierFilterBar.addEventListener("click", (e) => {
      const btn = typeof e?.target?.closest === "function" ? e.target.closest("[data-corpus-tier]") : e?.target;
      const nextTier = btn?.getAttribute?.("data-corpus-tier");
      if (!nextTier) return;
      activeVerifiedTier = nextTier;
      verifiedPage = 1;
      for (const chip of Array.from(tierFilterBar.querySelectorAll?.("[data-corpus-tier]") || [])) {
        const isSel = chip.getAttribute?.("data-corpus-tier") === nextTier;
        chip.setAttribute?.("aria-pressed", isSel ? "true" : "false");
        chip.classList?.toggle?.("is-selected", isSel);
      }
      renderVerifiedPills();
    });
  }

  if (verifiedFilterInput && typeof verifiedFilterInput.addEventListener === "function") {
    verifiedFilterInput.addEventListener("input", (e) => {
      verifiedFilterQuery = String(e?.target?.value ?? verifiedFilterInput.value ?? "").trim();
      verifiedPage = 1;
      renderVerifiedPills();
    });
  }

  for (const hostId of ["bibleVerifiedCorpusPills", "corpusWorkLanguagesBar"]) {
    const pillsEl = getEl(hostId, targetDoc);
    if (pillsEl && typeof pillsEl.addEventListener === "function") {
      pillsEl.addEventListener("click", async (e) => {
        const pagerBtn = typeof e?.target?.closest === "function" ? e.target.closest("[data-verified-page]") : null;
        if (pagerBtn && !pagerBtn.disabled) {
          verifiedPage = Math.max(1, Number(pagerBtn.getAttribute?.("data-target-page")) || 1);
          renderVerifiedPills();
          return;
        }
        const btn = typeof e?.target?.closest === "function" ? e.target.closest("[data-corpus-lang]") : e?.target;
        if (btn?.id && boundQuickIds.has(btn.id)) return;
        const targetLang = btn?.getAttribute?.("data-corpus-lang");
        if (targetLang) await applyCorpusLanguageSelection(targetLang);
      });
    }
  }

  const uiLangSelect = getEl("langSelect", targetDoc);
  const ulsTrigger = getEl("ulsTriggerBtn", targetDoc);
  const closeUiLangPicker = () => {
    if (uiLangSelect) uiLangSelect.hidden = true;
    if (ulsTrigger) {
      ulsTrigger.hidden = false;
      ulsTrigger.setAttribute?.("aria-expanded", "false");
    }
  };
  if (uiLangSelect && typeof uiLangSelect.addEventListener === "function") {
    uiLangSelect.addEventListener("change", async (e) => {
      const nextUi = e?.target?.value || uiLangSelect.value || "en";
      await setUiLocale(nextUi, targetDoc);
      syncAppearanceTriggerBadge(targetDoc, getEl, nextUi);
      closeUiLangPicker();
    });
    uiLangSelect.addEventListener("blur", () => closeUiLangPicker());
    uiLangSelect.addEventListener("keydown", (ev) => {
      if (ev?.key === "Escape") {
        closeUiLangPicker();
        ulsTrigger?.focus?.();
      }
    });
  }
  if (ulsTrigger && typeof ulsTrigger.addEventListener === "function") {
    ulsTrigger.addEventListener("click", () => {
      if (!uiLangSelect) return;
      ulsTrigger.hidden = true;
      uiLangSelect.hidden = false;
      ulsTrigger.setAttribute?.("aria-expanded", "true");
      uiLangSelect.focus?.();
      try { uiLangSelect.showPicker?.(); } catch { }
    });
  }

  const syncCorpusCountLabels = (totalPacksCount) => {
    const count = Number(totalPacksCount) > 0
      ? Number(totalPacksCount)
      : (getHostedCorpusCount(getCapSources()) || SEED_PACKS_FALLBACK_COUNT);
    const isEnUi = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
    if (verifiedFilterInput) {
      verifiedFilterInput.placeholder = isEnUi
        ? `Filter ${count} Bibles (language, ISO, year…)`
        : `Filtrar ${count} Biblias (idioma, código ISO, año…)`;
    }
    if (tabBiblesBtn) {
      tabBiblesBtn.textContent = isEnUi ? `Ready Bibles (${count})` : `Biblias listas (${count})`;
    }
    if (verifiedHeading) {
      verifiedHeading.textContent = isEnUi ? `Verified Bibles (${count})` : `Biblias verificadas (${count})`;
    }
    getEl("corpusTabPanelBibles", targetDoc)?.setAttribute?.(
      "aria-label",
      `${count} Verified Bibles and 7,164 Languages`,
    );
    pillsHost?.setAttribute?.("aria-label", `${count} Verified Bibles and Portions`);
    getEl("sovereignCorpusLangBtn", targetDoc)?.setAttribute?.(
      "aria-label",
      isEnUi
        ? `Bible text language (${count} Bibles and 7,164 languages)`
        : `Idioma del texto bíblico (${count} Biblias y 7,164 lenguas)`,
    );
  };

  syncCorpusCountLabels(getHostedCorpusCount(getCapSources()) || SEED_PACKS_FALLBACK_COUNT);

  if (dataLayer && !state._packs24HydratedFromManifest) {
    state._packs24HydratedFromManifest = true;
    const loadPacksMeta =
      typeof dataLayer.loadOfflinePacksCatalog === "function"
        ? dataLayer.loadOfflinePacksCatalog()
        : typeof dataLayer.loadJson === "function"
          ? dataLayer.loadJson("data/offline_packs_catalog.json")
          : null;
    if (loadPacksMeta) {
      Promise.resolve(loadPacksMeta)
        .then((manifestData) => {
          if (!manifestData) return;
          state.offlinePacksCatalog = manifestData;
          const hydrated = hydratePackLanguagesFromManifest(manifestData);
          hydratedPacksCache = hydrated.packs;
          state.hydratedPacks24 = hydrated.packs;
          state.availablePackLangs24 = hydrated.langs;
          syncCorpusCountLabels(hydrated.totalPacks);
          renderVerifiedPills();
          langSelect?.setAttribute?.("data-hydrated-packs-count", String(hydrated.totalPacks));
          if (bridgeSelect && Array.isArray(hydrated.packs) && typeof targetDoc?.createElement === "function") {
            const seenBridge = new Set(Array.from(bridgeSelect.options || []).map((o) => String(o?.value || "").trim()));
            for (const p of hydrated.packs) {
              if (!p.lang || seenBridge.has(p.lang)) continue;
              const { label } = resolveVerifiedPackLabel(p);
              const isoTag = p.lang.toUpperCase();
              const opt = targetDoc.createElement("option");
              opt.value = p.lang;
              opt.textContent = label.toUpperCase() === isoTag ? label : `${label} (${isoTag})`;
              bridgeSelect.appendChild?.(opt);
            }
          }
          if (langSelect && Array.isArray(hydrated.packs) && typeof targetDoc?.createElement === "function") {
            const existingVals = new Set(Array.from(langSelect.options || []).map((o) => String(o?.value || "").trim()));
            for (const p of hydrated.packs) {
              if (!p.lang || existingVals.has(p.lang)) continue;
              const { label } = resolveVerifiedPackLabel(p);
              const isoTag = p.lang.toUpperCase();
              const opt = targetDoc.createElement("option");
              opt.value = p.lang;
              opt.textContent = label.toUpperCase() === isoTag ? label : `${label} (${isoTag})`;
              opt.setAttribute?.("data-pack-url", p.sameOriginPackUrl);
              langSelect.appendChild?.(opt);
            }
          }
        })
        .catch(() => { });
    }
  }
}

export function syncDraftCorpusOptionsDom(langSelectEl, targetDoc, allowDraft) {
  if (!langSelectEl?.options) return;
  const draftDefs = [["aud", "Au'dam (aud · Draft)"], ["kgv", "Kalamang (kgv · Draft)"]];
  if (allowDraft && typeof langSelectEl.appendChild === "function" && targetDoc?.createElement) {
    for (const [code, label] of draftDefs) {
      if (!Array.from(langSelectEl.options).some((o) => String(o?.value || "").trim().toLowerCase() === code)) {
        const opt = targetDoc.createElement("option");
        opt.value = code;
        opt.textContent = label;
        langSelectEl.appendChild(opt);
      }
    }
  }
  for (const opt of Array.from(langSelectEl.options)) {
    const v = String(opt?.value || "").trim().toLowerCase();
    if (v === "aud" || v === "kgv") { opt.hidden = !allowDraft; opt.disabled = !allowDraft; }
  }
}
