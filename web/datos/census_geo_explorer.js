import { escapeHtml } from "../shared/primitives.js";
import {
  GEOGRAPHIC_MACRO_REGIONS,
  buildZeroTyping3LayerFunnel,
  hydrateOoniStateFromSnapshot,
  indexRegionShards,
  listCountriesInRegion,
  listLanguagesInCountry,
  listLanguagesWindow,
  resolveMacroRegionId,
} from "../shared/lang_geo_core.js";

// ============================================================================
// web/datos/census_geo_explorer.js — Explorador Geográfico SIL (7,164 Lenguas)
// Extraído de web/mostrador/polyglot_picker_view.js por costura LCOM4 (`D05-HIG18`).
// Reside exclusivamente en Capa 2 (`/datos/#censo`, 0 B en arranque L1 `/`).
// ============================================================================

const MACRO_REGION_LABELS_ES = Object.freeze({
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
});

const MACRO_REGION_LABELS_EN = Object.freeze({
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
});

const normCountryText = (val = "") =>
  String(val || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").trim().toLowerCase();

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
  const ISO_HUMAN_LABELS = { PNB: "Punjabi occidental (pnb)", URD: "اردو / Urdu (urd)", ARB: "العربية (arb)", PES: "فارسی (pes)", HIN: "हिन्दी (hin)", BEN: "বাংলা (ben)", NPI: "नेपाली (npi)", SPA: "Español (spa)", ENG: "English (eng)" };
  const l1Text = l1List.length > 0 ? ` · ${isEn ? "Primary language" : "Idioma principal"}: ${escapeHtml(l1List.slice(0, 3).map((x) => { const k = String(x).toUpperCase(); return ISO_HUMAN_LABELS[k] || k; }).join(", "))}` : "";
  const inDatosPortal = String(globalThis.location?.pathname || "").includes("/datos");
  const datosBase = inDatosPortal ? "?" : "datos/?";
  const datosHref = `${datosBase}${new URLSearchParams({ ...(iso2 ? { territory: iso2 } : {}), ui: cleanUi })}#cobertura`;
  return (
    `<div class="ek-stack-xs" data-country-context-iso2="${escapeHtml(iso2)}">` +
    `<div class="ek-row-between"><strong>${escapeHtml(cName)} (${escapeHtml(iso2 || "--")})</strong><span class="uls-badge">${popM}M</span></div>` +
    `<p class="ek-meta ek-m-0">${escapeHtml(stLabel)}${bridgeText}${l1Text}</p>` +
    (ooniBadge || ndBadge ? `<div class="ek-row-wrap">${ooniBadge ? `<span class="uls-badge" data-ooni-status="${escapeHtml(ooniSeStatus)}">${escapeHtml(ooniBadge)}</span>` : ""}${ndBadge}</div>` : "") +
    `<p class="ek-meta ek-m-0"><a href="${escapeHtml(datosHref)}">${isEn ? "Inspect country licensing gap in Open Data →" : "Ver brecha de licenciamiento en Datos Abiertos →"}</a></p>` +
    `</div>`
  );
}

/**
 * Monta los selectores de macro-región, país y tarjetas de contexto L2 (`/datos/#censo`).
 */
export function mountCensusGeoExplorer({
  state = {},
  dataLayer = null,
  targetDoc = null,
  getEl = null,
  onSelectWindow = null,
} = {}) {
  if (!targetDoc || typeof getEl !== "function") return null;
  const regionSelect = getEl("bibleSelectRegion", targetDoc);
  const countrySelect = getEl("bibleSelectCountry", targetDoc);
  if (regionSelect && !regionSelect.getAttribute?.("data-i18n-group")) {
    regionSelect.setAttribute?.("data-i18n-group", "corpus.geo_selector");
  }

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
        state.ooniReachabilitySnapshot
          ? Promise.resolve(state.ooniReachabilitySnapshot)
          : (typeof dataLayer?.loadOoniReachability === "function"
              ? dataLayer.loadOoniReachability()
              : loadJsonSafe("data/ooni_reachability_snapshot.json")
            ).catch(() => null),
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
    const hostEl = getEl("countryContextCardHost", targetDoc) || getEl("corpusCountryContextCard", targetDoc);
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

  if (regionSelect && typeof regionSelect.addEventListener === "function") {
    regionSelect.addEventListener("change", async (e) => {
      state.regionCode = e?.target?.value || regionSelect.value || "americas-mesoamerica";
      const idx = await ensureRegionIndexLoaded();
      populateCountrySelectForRegion(idx, state.regionCode);
      onSelectWindow?.(listLanguagesWindow(idx, { macroRegionId: state.regionCode, limit: 12 }));
    });
  }

  if (countrySelect && typeof countrySelect.addEventListener === "function") {
    countrySelect.addEventListener("change", async (e) => {
      const subName = String(e?.target?.value || countrySelect.value || "MX");
      state.countryIso2 = subName.toUpperCase().slice(0, 2);
      const idx = await ensureRegionIndexLoaded();
      const byCountry = listLanguagesInCountry(idx, state.regionCode || 1, subName);
      onSelectWindow?.(
        byCountry.length > 0
          ? byCountry.slice(0, 12)
          : listLanguagesWindow(idx, { macroRegionId: state.regionCode || 1, subregionName: subName, limit: 12 }),
      );
      await projectCountryContextCard(subName).catch(() => { });
    });
  }

  return {
    ensureRegionIndexLoaded,
    hydrate: async () => {
      populateGeoRegionSelect();
      if (!dataLayer || (!regionSelect && !countrySelect)) return null;
      const idx = await ensureRegionIndexLoaded().catch(() => null);
      if (idx) populateCountrySelectForRegion(idx, state.regionCode || regionSelect?.value || 1);
      return idx;
    },
  };
}
