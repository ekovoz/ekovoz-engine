// ============================================================================
// web/mostrador/polyglot_picker_view.js — Navegador Políglota 7,164 Lenguas (`SLICE-V3HIG-10`)
// Separa `uiLocale` (Aa / Preferencias) del Idioma Bíblico (Tier 0-1 + explorador 7,164 con
// ventana DOM reciclada de <= 36 nodos, GOLD-684) y selector libre de lengua puente `62/38`.
// ============================================================================

import { escapeHtml } from "./bridge_and_chapter.js";
import { resolveEvangeliosRehydrateTarget } from "./evangelios_v2_route_tiny.js";
import { SEED_PACKS_FALLBACK_COUNT } from "./catalog_counts_ssot.js";
import { syncAppearanceTriggerBadge } from "./chrome_and_plane_bindings.js";
import { syncRegisterModeBadgeDom } from "./register_control_view.js";
import { DEFAULT_RECYCLED_WINDOW_CAP, sliceRecycledWindow } from "./recycled_list_window.js";
import {
  GEOGRAPHIC_MACRO_REGIONS,
  buildZeroTyping3LayerFunnel,
  indexRegionShards,
  listCountriesInRegion,
  listLanguagesInCountry,
  listLanguagesWindow,
  resolveMacroRegionId,
  searchLanguages,
} from "./lang_funnel.js";
import {
  localizeBridgeLangSelectLabels,
  partitionLanguagesTier1AndLongTail,
  renderDecoupledLanguageSelectorHtml,
} from "./language_selector_view.js";
import { hydratePackLanguagesFromManifest } from "./reference.js";
import { lookupSeBridgeForIso } from "./se_bridge_core.js";
import { hydrateOoniStateFromSnapshot, loadOoniReachabilitySnapshot } from "./distribution_and_ooni_client.js";
import {
  getHostedCorpusCount,
  isHostedCorpusLanguage,
  loadSeBridgeIndexSingleFlight,
  resolveLanguageCapabilities,
} from "./language_capability_core.js";

export const POLYGLOT_RECYCLED_WINDOW_CAP = DEFAULT_RECYCLED_WINDOW_CAP;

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
  he: "עברית WLC+Delitzsch",
  grc: "Ἑλληνική LXX+SRGNT",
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
    String(pack?.autonym || "").trim() ||
    VERIFIED_BIBLE_AUTONYMS[code] ||
    VERIFIED_BIBLE_AUTONYMS[code.toLowerCase()] ||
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
  { activeLang = "es", activeTier = "all", query = "", uiLocale = "es" } = {},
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

  return list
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
      const tooltipParts = [editionTitle || label];
      if (pubYear > 0) tooltipParts.push(`(${pubYear})`);
      if (spdxLabel) tooltipParts.push(`· ${spdxLabel}`);
      const titleAttr = ` title="${escapeHtml(tooltipParts.join(" "))}"`;
      const yearAttr = pubYear > 0 ? ` data-publication-year="${pubYear}"` : "";
      const pressed = code.toLowerCase() === cleanActive ? ' aria-pressed="true"' : "";
      const tag = code.toUpperCase().replace(/[^A-Z0-9-]/g, "");
      const quickId = `quickLang${code.replace(/(^|-)([a-zA-Z0-9])/g, (_, __, c) => c.toUpperCase()).replace(/[^a-zA-Z0-9]/g, "")}`;
      const labelHtml =
        hasHumanName || label.toUpperCase() !== tag ? ` <bdi dir="auto">${escapeHtml(label)}</bdi>` : "";
      return (
        `<button type="button" id="${escapeHtml(quickId)}" class="uls-chip" data-i18n-autonym="true" ` +
        `data-corpus-lang="${escapeHtml(code)}" data-corpus-tier="${tier}"${yearAttr}${titleAttr}${pressed}>` +
        `<span class="ek-iso-tag">${escapeHtml(tag)}</span>${labelHtml} (${escapeHtml(badge)})</button>`
      );
    })
    .join("\n");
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

/**
 * Renderiza tarjeta contextual de cobertura (Arca de Noé + barrera -ND + estado OONI) al elegir país (`SLICE-V3HIG-10B`).
 */
export function renderCountryContextCardHtml({
  countryEntry = null,
  licensingTargets = [],
  ooniSeStatus = "ok",
  uiLocale = "es",
} = {}) {
  if (!countryEntry || typeof countryEntry !== "object") return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanUi = isEn ? "en" : "es";
  const iso2 = String(countryEntry.iso2 || "").trim().toUpperCase();
  const cName = isEn ? (countryEntry.name_en || countryEntry.name_es || iso2) : (countryEntry.name_es || countryEntry.name_en || iso2);
  const popM = (Number(countryEntry.population || 0) / 1e6).toFixed(1);
  const st = String(countryEntry.status || "");
  const stLabel = st === "t1_majority"
    ? (isEn ? "Primary open Bible active" : "Biblia principal abierta activa")
    : st === "t1_co_national"
      ? (isEn ? "Co-national open edition" : "Edición abierta co-nacional")
      : st === "t2_t3_native"
        ? (isEn ? "Partial native edition" : "Edición parcial en lengua materna")
        : st === "vehicular_only"
          ? (isEn ? "Regional bridge edition only" : "Solo puente vehicular regional")
          : (isEn ? "Uncovered zero (priority gap)" : "Sin pack abierto ni puente");
  const bridgeIso = countryEntry.matched_pack_iso3 || countryEntry.matched_bridge_iso3 || countryEntry.official_vehicular_iso3 || "";
  const l1List = Array.isArray(countryEntry.primary_l1_iso3) ? countryEntry.primary_l1_iso3 : [];
  const l1Set = new Set(l1List.map((x) => String(x || "").toLowerCase()));
  const ndMatch = (Array.isArray(licensingTargets) ? licensingTargets : []).find((t) => l1Set.has(String(t?.iso639_3 || "").toLowerCase()));
  const ooniBadge = ooniSeStatus === "blocked"
    ? (isEn ? "Local mirror recommended" : "Espejo local recomendado")
    : ooniSeStatus === "uncertain_no_sample"
      ? (isEn ? "Local backup ready" : "Respaldo local listo")
      : "";
  const ndBadge = ndMatch
    ? `<span class="uls-badge">${isEn ? "Restricted license" : "Licencia restrictiva"}: ${escapeHtml(String(ndMatch.iso639_3).toUpperCase())} (${(Number(ndMatch.l1_speakers || 0) / 1e6).toFixed(1)}M)</span>`
    : "";
  const bridgeText = bridgeIso
    ? ` · ${isEn ? "Bridge/Pack" : "Pack/Puente"}: ${escapeHtml(String(bridgeIso).toUpperCase())}`
    : "";
  const l1Text = l1List.length > 0 ? ` · L1: ${escapeHtml(l1List.slice(0, 3).map((x) => String(x).toUpperCase()).join(", "))}` : "";
  const datosHref = `datos/?${new URLSearchParams({ ...(iso2 ? { territory: iso2 } : {}), ui: cleanUi })}#cobertura`;
  return (
    `<div class="ek-stack-xs" data-country-context-iso2="${escapeHtml(iso2)}">` +
    `<div class="ek-row-between"><strong>${escapeHtml(cName)} (${escapeHtml(iso2 || "--")})</strong><span class="uls-badge">${popM}M</span></div>` +
    `<p class="ek-meta ek-m-0">${escapeHtml(stLabel)}${bridgeText}${l1Text}</p>` +
    (ooniBadge || ndBadge ? `<div class="ek-row-wrap">${ooniBadge ? `<span class="uls-badge" data-ooni-status="${escapeHtml(ooniSeStatus)}">${escapeHtml(ooniBadge)}</span>` : ""}${ndBadge}</div>` : "") +
    `<p class="ek-meta ek-m-0"><a href="${escapeHtml(datosHref)}">${isEn ? "Inspect country licensing gap in Open Data →" : "Ver brecha de licenciamiento en Datos Abiertos →"}</a></p>` +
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
  const regionSelect = getEl("bibleSelectRegion", targetDoc);
  const countrySelect = getEl("bibleSelectCountry", targetDoc);
  const langSelect = getEl("bibleSelectLang", targetDoc);
  if (langSelect && langSelect.options) {
    const allowDraftLangs =
      Boolean(state?.previewEvangelios) ||
      (Array.isArray(state?.previewWorks) && state.previewWorks.length > 0) ||
      /[?&]preview=(?:1|true|all|aud|kgv)\b/i.test(String(targetDoc?.defaultView?.location?.search || state?.search || ""));
    for (const opt of Array.from(langSelect.options)) {
      const val = String(opt?.value || "").trim().toLowerCase();
      if (val === "aud" || val === "kgv") {
        opt.hidden = !allowDraftLangs;
        opt.disabled = !allowDraftLangs;
      }
    }
  }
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
      hydrateRegionAndCountrySelectors().catch(() => { });
      setTimeout(() => { try { langFilterInput?.focus?.({ preventScroll: true }); } catch { } }, 0);
    });
  }
  if (bridgeSelect) {
    localizeBridgeLangSelectLabels(bridgeSelect, state.uiLocale || "es");
  }

  const MACRO_REGION_LABELS_ES = {
    1: "Américas · Mesoamérica y Andes",
    2: "América del Norte y Caribe",
    3: "Europa Occidental y Atlántica",
    4: "Europa Oriental y Balcanes",
    5: "Anatolia, Cáucaso y Asia Central",
    6: "Oriente Medio y Norte de África",
    7: "África del Norte, Sahel y Cuerno",
    8: "África Subsahariana",
    9: "Asia del Sur (Subcontinente Indio)",
    10: "Asia Oriental",
    11: "Sudeste Asiático",
    12: "Oceanía y Pacífico",
  };
  const MACRO_REGION_LABELS_EN = {
    1: "Americas · Mesoamerica & Andes",
    2: "North America & Caribbean",
    3: "Western & Atlantic Europe",
    4: "Eastern Europe & Balkans",
    5: "Anatolia, Caucasus & Central Asia",
    6: "Middle East & North Africa",
    7: "North Africa, Sahel & Horn",
    8: "Sub-Saharan Africa",
    9: "South Asia",
    10: "East Asia",
    11: "Southeast Asia",
    12: "Oceania & Pacific",
  };

  const ensureRegionIndexLoaded = async () => {
    if (state.regionIndex) return state.regionIndex;
    const catalog = dataLayer ? await dataLayer.loadCatalog() : { languages: [] };
    const shards =
      typeof dataLayer?.loadAllRegionShards === "function" ? await dataLayer.loadAllRegionShards() : [];
    state.regionIndex = indexRegionShards(shards, catalog || { languages: [] });
    void buildZeroTyping3LayerFunnel(state.regionIndex, {
      activeWork: state.activeWork || "biblia",
      selectedMacroRegionId: state.regionCode,
      i18n: state.i18n,
    });
    return state.regionIndex;
  };

  const populateGeoRegionSelect = () => {
    if (!regionSelect || (regionSelect.options && regionSelect.options.length > 0)) return;
    const isEnUi = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
    const labels = isEnUi ? MACRO_REGION_LABELS_EN : MACRO_REGION_LABELS_ES;
    const activeReg = resolveMacroRegionId(state.regionCode) || 1;
    const html = GEOGRAPHIC_MACRO_REGIONS.map((reg) => {
      const sel = reg.id === activeReg ? " selected" : "";
      return `<option value="${reg.id}"${sel}>${escapeHtml(labels[reg.id] || reg.key)}</option>`;
    }).join("");
    if (typeof regionSelect.innerHTML === "string" || typeof targetDoc?.createElement !== "function") {
      regionSelect.innerHTML = html;
    } else if (typeof regionSelect.appendChild === "function") {
      for (const reg of GEOGRAPHIC_MACRO_REGIONS) {
        const opt = targetDoc.createElement("option");
        opt.value = String(reg.id);
        opt.textContent = labels[reg.id] || reg.key;
        opt.selected = reg.id === activeReg;
        regionSelect.appendChild(opt);
      }
    }
    regionSelect.value = String(activeReg);
  };

  const populateCountrySelectForRegion = (idx, regCode) => {
    if (!countrySelect || !idx) return;
    const subregions = listCountriesInRegion(idx, regCode);
    if (!Array.isArray(subregions) || subregions.length === 0) return;
    if (typeof countrySelect.innerHTML === "string" || typeof targetDoc?.createElement !== "function") {
      countrySelect.innerHTML = subregions
        .map((c) => `<option value="${escapeHtml(c.code || c.name)}">${escapeHtml(c.label || c.name)}</option>`)
        .join("");
    }
    if (!countrySelect.value && subregions[0]) {
      countrySelect.value = subregions[0].code || subregions[0].name || "";
    }
  };

  const hydrateRegionAndCountrySelectors = async () => {
    populateGeoRegionSelect();
    if (!dataLayer || (!regionSelect && !countrySelect)) return null;
    const idx = await ensureRegionIndexLoaded().catch(() => null);
    if (idx) {
      populateCountrySelectForRegion(idx, state.regionCode || regionSelect?.value || 1);
    }
    return idx;
  };
  if (regionSelect || countrySelect) {
    populateGeoRegionSelect();
    if (dataLayer && (regionSelect?.options?.length === 0 || countrySelect?.options?.length === 0)) {
      Promise.resolve().then(() => hydrateRegionAndCountrySelectors()).catch(() => { });
    }
  }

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
    const [seIdx, ooniSnap] = await Promise.all([
      loadSeBridgeIndexSingleFlight(),
      state.ooniReachabilitySnapshot ? Promise.resolve(state.ooniReachabilitySnapshot) : loadOoniReachabilitySnapshot().catch(() => null),
    ]);
    state.seBridgeIndex = seIdx;
    if (ooniSnap) {
      hydrateOoniStateFromSnapshot(state, ooniSnap, state.countryIso2 || "");
    }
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
        previewEvangelios: Boolean(state.previewEvangelios),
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
    getEl("sovereignCorpusLangBtn", targetDoc)?.setAttribute?.("aria-expanded", "false");
  };

  if (regionSelect && typeof regionSelect.addEventListener === "function") {
    regionSelect.addEventListener("change", async (e) => {
      state.regionCode = e?.target?.value || regionSelect.value || "americas-mesoamerica";
      const idx = await ensureRegionIndexLoaded();
      const subregions = listCountriesInRegion(idx, state.regionCode);
      if (countrySelect && subregions.length > 0) {
        countrySelect.innerHTML = subregions
          .map((c) => `<option value="${escapeHtml(c.code || c.name)}">${escapeHtml(c.label || c.name)}</option>`)
          .join("");
      }
      projectLangChoices(listLanguagesWindow(idx, { macroRegionId: state.regionCode, limit: POLYGLOT_RECYCLED_WINDOW_CAP * 2 }));
    });
  }

  const normCountryText = (val = "") =>
    String(val || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").trim().toLowerCase();

  const loadCountryContextDatasets = async () => {
    if (state._countryContextCache) return state._countryContextCache;
    if (!state._countryContextPromise) {
      const loadJsonSafe = async (relPath) => {
        if (typeof dataLayer?.loadJson === "function") {
          const hit = await dataLayer.loadJson(relPath).catch(() => null);
          if (hit) return hit;
        }
        if (typeof globalThis.fetch === "function") {
          try {
            const r = await globalThis.fetch(relPath, { cache: "force-cache" });
            if (r.ok) return await r.json();
          } catch { /* Offline fallback */ }
        }
        return null;
      };
      state._countryContextPromise = Promise.all([
        loadJsonSafe("data/country_noahs_ark.json"),
        loadJsonSafe("data/open_licensing_targets.json"),
        state.ooniReachabilitySnapshot ? Promise.resolve(state.ooniReachabilitySnapshot) : loadOoniReachabilitySnapshot().catch(() => null),
      ]).then(([noahsDoc, ndDoc, ooniSnap]) => {
        state._countryContextCache = {
          countries: Array.isArray(noahsDoc?.countries) ? noahsDoc.countries : [],
          targets: Array.isArray(ndDoc?.targets) ? ndDoc.targets : [],
          ooniSnap: ooniSnap || null,
        };
        return state._countryContextCache;
      });
    }
    return state._countryContextPromise;
  };

  const projectCountryContextCard = async (rawCountryValue = "") => {
    const hostEl = getEl("corpusCountryContextCard", targetDoc);
    if (!hostEl) return;
    const rawQ = String(rawCountryValue || "").trim();
    if (!rawQ) {
      hostEl.hidden = true;
      hostEl.innerHTML = "";
      return;
    }
    const { countries, targets, ooniSnap } = await loadCountryContextDatasets();
    const upperIso = rawQ.toUpperCase();
    const normQ = normCountryText(rawQ);
    const activeRegNum = Number(resolveMacroRegionId(state.regionCode || regionSelect?.value || 1));
    const matched =
      (upperIso.length === 2 ? countries.find((c) => String(c.iso2 || "").toUpperCase() === upperIso) : null) ||
      countries.find((c) => normCountryText(c.name_es) === normQ || normCountryText(c.name_en) === normQ) ||
      countries.find((c) => c.macro_region_id === activeRegNum && (normCountryText(c.name_es).includes(normQ) || normCountryText(c.name_en).includes(normQ))) ||
      countries.find((c) => normQ.length >= 3 && (normCountryText(c.name_es).includes(normQ) || normCountryText(c.name_en).includes(normQ))) ||
      null;
    if (!matched) {
      hostEl.hidden = true;
      hostEl.innerHTML = "";
      return;
    }
    state.countryIso2 = String(matched.iso2 || upperIso.slice(0, 2)).toUpperCase();
    if (ooniSnap) hydrateOoniStateFromSnapshot(state, ooniSnap, state.countryIso2);
    const html = renderCountryContextCardHtml({
      countryEntry: matched,
      licensingTargets: targets,
      ooniSeStatus: state.ooniSeStatus || "ok",
      uiLocale: state.uiLocale || "es",
    });
    hostEl.innerHTML = html;
    hostEl.hidden = !html;
  };

  const geoToggleBtn = getEl("btnToggleCorpusGeoFunnel", targetDoc);
  const geoFunnelBox = getEl("bibleGeoFunnel", targetDoc);
  if (geoToggleBtn && geoFunnelBox && typeof geoToggleBtn.addEventListener === "function") {
    geoToggleBtn.addEventListener("click", () => {
      const nextOpen = Boolean(geoFunnelBox.hidden);
      geoFunnelBox.hidden = !nextOpen;
      geoToggleBtn.setAttribute?.("aria-expanded", nextOpen ? "true" : "false");
      if (nextOpen) {
        projectCountryContextCard(countrySelect?.value || state.countryIso2 || "MX").catch(() => { });
      }
    });
  }

  if (countrySelect && typeof countrySelect.addEventListener === "function") {
    countrySelect.addEventListener("change", async (e) => {
      const subName = String(e?.target?.value || countrySelect.value || "MX");
      state.countryIso2 = subName.toUpperCase().slice(0, 2);
      const idx = await ensureRegionIndexLoaded();
      const byCountry = listLanguagesInCountry(idx, state.regionCode || 1, subName);
      projectLangChoices(
        byCountry.length > 0
          ? byCountry.slice(0, POLYGLOT_RECYCLED_WINDOW_CAP * 2)
          : listLanguagesWindow(idx, {
            macroRegionId: state.regionCode || 1,
            subregionName: subName,
            limit: POLYGLOT_RECYCLED_WINDOW_CAP * 2,
          }),
      );
      await projectCountryContextCard(subName).catch(() => { });
      await updateDoseLinks?.(targetDoc);
    });
  }

  if (langSelect && typeof langSelect.addEventListener === "function") {
    langSelect.addEventListener("change", async (e) => {
      await applyCorpusLanguageSelection(e?.target?.value || langSelect.value || "es");
    });
  }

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
    if (verifiedInput) verifiedInput.hidden = isSisterWork;
    if (isSisterWork && typeof targetDoc?.createElement === "function") {
      const existing = new Set(
        Array.from(bar.querySelectorAll?.(`[data-work-scope="${w}"]`) || [])
          .map((el) => String(el.getAttribute?.("data-corpus-lang") || "").trim())
          .filter(Boolean),
      );
      if (existing.size === 0) {
        const dynamicLangs = Array.isArray(hydratedPacksCache) && hydratedPacksCache.length > 0
          ? hydratedPacksCache.slice(0, w === "evangelios" ? 24 : 18).map((p) => [p.lang, resolveVerifiedPackLabel(p).label])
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
  if (corpusDrawer && typeof corpusDrawer.addEventListener === "function") {
    corpusDrawer.addEventListener("toggle", () => {
      if (!corpusDrawer.open) return;
      syncWorkLanguagesBarScope();
      hydrateRegionAndCountrySelectors().catch(() => { });
      projectOnDemandSilWindow(langFilterInput?.value || "").catch(() => { });
      if (langFilterInput && typeof langFilterInput.focus === "function") {
        setTimeout(() => { try { langFilterInput.focus({ preventScroll: true }); } catch { } }, 0);
      }
    });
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

  const renderVerifiedPills = () => {
    if (!pillsHost || hydratedPacksCache.length === 0) return;
    boundQuickIds.clear();
    pillsHost.innerHTML = renderVerifiedCorpusPillsHtml(hydratedPacksCache, {
      activeLang: state.lang || "es",
      activeTier: activeVerifiedTier,
      query: verifiedFilterQuery,
      uiLocale: state.uiLocale || "es",
    });
  };

  if (tierFilterBar && typeof tierFilterBar.addEventListener === "function") {
    tierFilterBar.addEventListener("click", (e) => {
      const btn = typeof e?.target?.closest === "function" ? e.target.closest("[data-corpus-tier]") : e?.target;
      const nextTier = btn?.getAttribute?.("data-corpus-tier");
      if (!nextTier) return;
      activeVerifiedTier = nextTier;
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
      renderVerifiedPills();
    });
  }

  for (const hostId of ["bibleVerifiedCorpusPills", "corpusWorkLanguagesBar"]) {
    const pillsEl = getEl(hostId, targetDoc);
    if (pillsEl && typeof pillsEl.addEventListener === "function") {
      pillsEl.addEventListener("click", async (e) => {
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
