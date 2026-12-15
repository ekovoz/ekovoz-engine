import { escapeHtml } from "./bridge_and_chapter.js";
import { CORE_WEB_BOOK_NAMES_LANGS } from "./data_layer_packs.js";

// --- [language_capability_core.js] ---
// ============================================================================
// web/mostrador/language_capability_core.js — Núcleo L0 Puro de Capacidad (D2-LC..D6-LC)
// Sin dependencias DOM ni Node fs. Fuente única en memoria derivada de manifiestos reales.
// ============================================================================

export const SUPPORTED_I18N_LOCALES = Object.freeze(new Set([
  "ar", "bn", "bn-BD", "bn-IN", "en", "es", "fa", "fr", "hau", "hi", "id",
  "it", "ja", "ko", "lao", "mya", "npi", "pt", "ru", "sw", "tr", "ur", "vie", "zh-Hans",
]));

const SUPPORTED_FELICES_LOCALES = new Set([
  "ar", "bn", "bn-BD", "bn-IN", "en", "es", "fa", "fr", "hi", "id",
  "it", "ja", "ko", "pt", "ru", "tr", "ur", "zh-Hans",
]);

const SEED_HOSTED_ISO_SET = new Set([
  "es", "spa", "es-1909", "en", "eng", "pt", "por", "fr", "fra", "de", "deu",
  "it", "ita", "he", "heb", "hbo", "grc", "ell", "ar", "arb", "fa", "fas", "pes",
  "ur", "urd", "hi", "hin", "bn", "ben", "bn-bd", "bn-in", "id", "ind", "sw", "swh",
  "tr", "tur", "ru", "rus", "zh-hans", "zh", "cmn", "zho", "ja", "jpn", "ko", "kor",
  "stp", "arp", "bre", "cha", "hau", "lao", "mya", "npi", "vie",
]);

const HORN_OF_AFRICA_EN_ISOS = new Set(["amh", "tir", "orm", "som"]);

/**
 * Resuelve un código solicitado contra un conjunto finito de activos disponibles
 * (patrón `locale-matcher`) antes de emitir peticiones HTTP.
 */
export function pickSupportedAssetLocale(requestedLocale, supportedSet = SUPPORTED_I18N_LOCALES) {
  const raw = String(requestedLocale || "").trim();
  if (!raw || !supportedSet || typeof supportedSet.has !== "function") return null;
  if (supportedSet.has(raw)) return raw;
  const lower = raw.toLowerCase();
  for (const cand of supportedSet) {
    if (String(cand).toLowerCase() === lower) return cand;
  }
  const base = lower.includes("-") ? lower.split("-")[0] : "";
  if (base) {
    for (const cand of supportedSet) {
      if (String(cand).toLowerCase() === base) return cand;
    }
  }
  return null;
}

/**
 * Cargador single-flight determinista (patrón `mustard-mh/node-singleflight`):
 * fusiona llamadas concurrentes por identidad de promesa y evita congelar fallos de red.
 */
export function createSingleFlightLoader(fetcher) {
  const buckets = new WeakMap();
  const fallbackBucket = new Map();

  const getBucket = (scopeKey) => {
    if (scopeKey && (typeof scopeKey === "function" || typeof scopeKey === "object")) {
      let b = buckets.get(scopeKey);
      if (!b) {
        b = new Map();
        buckets.set(scopeKey, b);
      }
      return b;
    }
    return fallbackBucket;
  };

  return async function loadOnce(key = "default", scopeKey = null, ...args) {
    const bucket = getBucket(scopeKey);
    let rec = bucket.get(key);
    if (!rec) {
      rec = { cached: null, hasValue: false, inFlight: null };
      bucket.set(key, rec);
    }
    if (rec.hasValue) return rec.cached;
    if (rec.inFlight) return rec.inFlight;

    const flight = Promise.resolve()
      .then(() => fetcher(key, scopeKey, ...args))
      .then((value) => {
        if (value !== null && value !== undefined) {
          rec.cached = value;
          rec.hasValue = true;
        }
        return value;
      })
      .finally(() => {
        if (rec.inFlight === flight) rec.inFlight = null;
      });

    rec.inFlight = flight;
    return flight;
  };
}

const seBridgeSingleFlight = createSingleFlightLoader(async (url, fetchImpl) => {
  if (typeof fetchImpl !== "function") return null;
  try {
    const res = await fetchImpl(url);
    if (!res || !res.ok) return null;
    const doc = await res.json();
    return doc && typeof doc === "object" && doc.items ? doc : null;
  } catch {
    return null;
  }
});

/**
 * Descarga `data/se_bridge_index.json` una sola vez en vuelo por instancia de `fetch`.
 */
export async function loadSeBridgeIndexSingleFlight(
  fetchImpl = globalThis.fetch,
  url = "data/se_bridge_index.json",
) {
  const doc = await seBridgeSingleFlight(url, typeof fetchImpl === "function" ? fetchImpl : null);
  return doc || { schema: "se-bridge-v1", items: {} };
}

function collectHostedCodesFromSources({ catalog = null, offlinePacksCatalog = null, hydratedPacks = null, availablePackLangs = null } = {}) {
  const set = new Set();
  for (const c of Array.isArray(availablePackLangs) ? availablePackLangs : []) {
    if (c) set.add(String(c).trim().toLowerCase());
  }
  const addPacks = (list) => {
    for (const p of Array.isArray(list) ? list : []) {
      for (const k of [p?.lang, p?.code, p?.iso639_3, p?.slug]) {
        if (k) set.add(String(k).trim().toLowerCase());
      }
    }
  };
  addPacks(hydratedPacks);
  addPacks(offlinePacksCatalog?.packs);
  addPacks(catalog?.languages);
  if (Array.isArray(offlinePacksCatalog?.available_pack_langs)) {
    for (const c of offlinePacksCatalog.available_pack_langs) {
      if (c) set.add(String(c).trim().toLowerCase());
    }
  }
  return set;
}

export function isHostedCorpusLanguage(code, sources = {}) {
  const norm = String(code || "").trim().toLowerCase();
  if (!norm) return false;
  const dynamicSet = collectHostedCodesFromSources(sources || {});
  if (dynamicSet.size > 0) return dynamicSet.has(norm);
  return SEED_HOSTED_ISO_SET.has(norm);
}

export function getHostedCorpusCount(sources = {}, fallbackCount = 262) {
  const packsLen = Array.isArray(sources?.hydratedPacks) && sources.hydratedPacks.length > 0
    ? sources.hydratedPacks.length
    : Array.isArray(sources?.availablePackLangs) && sources.availablePackLangs.length > 0
      ? sources.availablePackLangs.length
      : Array.isArray(sources?.offlinePacksCatalog?.packs) && sources.offlinePacksCatalog.packs.length > 0
        ? sources.offlinePacksCatalog.packs.length
        : Array.isArray(sources?.catalog?.languages) && sources.catalog.languages.length > 0
          ? sources.catalog.languages.length
          : 0;
  return packsLen > 0 ? packsLen : fallbackCount;
}

export function resolveHornOfAfricaOrRegionalBridge(isoKey, ssotEntry = null) {
  const clean = String(isoKey || "").trim().toLowerCase();
  if (HORN_OF_AFRICA_EN_ISOS.has(clean)) {
    return { code: "en", label: "English 21st Century (Contemporary Bridge)" };
  }
  const ssotMacro = Number(ssotEntry?.macro_region_id || 0);
  if (ssotMacro >= 1 && ssotMacro <= 15) {
    return { macroRegionId: ssotMacro };
  }
  return null;
}

const localeAssetInFlight = new WeakMap();

async function fetchSupportedLocaleOnce(cache, key, assetPath, fetchImpl) {
  if (!key || !cache || cache.has(key)) return;
  let pending = localeAssetInFlight.get(cache);
  if (!pending) {
    pending = new Map();
    localeAssetInFlight.set(cache, pending);
  }
  if (pending.has(key)) {
    await pending.get(key);
    return;
  }
  const job = (async () => {
    try {
      const res = await fetchImpl(assetPath);
      if (res?.ok) cache.set(key, await res.json());
    } catch { /* Non-fatal; never cache failure */ } finally {
      if (pending.get(key) === job) pending.delete(key);
    }
  })();
  pending.set(key, job);
  await job;
}

export async function ensureSupportedLocaleAssetsLoaded({
  loc = "",
  uiCache = null,
  felicesCache = null,
  fetchImpl = typeof fetch === "function" ? fetch : null,
} = {}) {
  if (typeof fetchImpl !== "function") return;
  const raw = String(loc || "").trim();
  const base = raw.includes("-") ? raw.split("-")[0] : "";
  const tasks = [];
  for (const cand of new Set(["en", raw, base])) {
    if (!cand) continue;
    const uiKey = pickSupportedAssetLocale(cand, SUPPORTED_I18N_LOCALES);
    if (uiKey && uiCache) tasks.push(fetchSupportedLocaleOnce(uiCache, uiKey, `i18n/${uiKey}.json`, fetchImpl));
    const felKey = pickSupportedAssetLocale(cand, SUPPORTED_FELICES_LOCALES);
    if (felKey && felicesCache) tasks.push(fetchSupportedLocaleOnce(felicesCache, felKey, `data/felices/${felKey}.json`, fetchImpl));
  }
  await Promise.all(tasks);
}

export function resolveLanguageCapabilities(iso, sources = {}) {
  const norm = String(iso || "").trim().toLowerCase();
  const isHosted = isHostedCorpusLanguage(norm, sources);
  const i18nLocale = pickSupportedAssetLocale(iso, SUPPORTED_I18N_LOCALES);
  const felicesLocale = pickSupportedAssetLocale(iso, SUPPORTED_FELICES_LOCALES);
  const bookNamesLocale = pickSupportedAssetLocale(iso, CORE_WEB_BOOK_NAMES_LANGS);
  const packList = [
    ...(Array.isArray(sources.catalog?.packs) ? sources.catalog.packs : []),
    ...(Array.isArray(sources.offlinePacksCatalog?.packs) ? sources.offlinePacksCatalog.packs : []),
  ];
  const packEntry = packList.find((p) => String(p?.lang || p?.iso || "").trim().toLowerCase() === norm) || null;
  const evangelios = decodeEvangeliosCapabilitiesFromTiers(packEntry);
  return {
    iso: norm,
    isHosted,
    i18nLocale,
    felicesLocale,
    bookNamesLocale,
    hasI18n: Boolean(i18nLocale),
    hasFelices: Boolean(felicesLocale),
    hasDataBookNames: Boolean(bookNamesLocale),
    hostedCorpusCount: getHostedCorpusCount(sources),
    vehicularBridge: resolveVehicularBridge3Step(norm, packEntry, sources),
    evangelios,
  };
}

const EVA_GOSPEL_INDICES = Object.freeze([
  ["MAT", 39, 1071],
  ["MRK", 40, 678],
  ["LUK", 41, 1151],
  ["JHN", 42, 879],
]);

// Porciones reales < 85% confirmadas sobre los 263 packs publicados (D61).
const EVA_KNOWN_PORTION_BOOKS_BY_LANG = Object.freeze({
  thd: new Set(["JHN"]),
  dji: new Set(["LUK"]),
  kky: new Set(["MAT"]),
  yij: new Set(["LUK"]),
  nay: new Set(["MAT", "JHN"]),
});

function resolveBookIsPortion(packEntry, book, canonicalVerses, availableBooks, totalAvailableCanonical) {
  const perBook = packEntry?.bookVerseCounts || packEntry?.book_verse_counts || null;
  if (perBook && Number(perBook[book]) > 0) {
    return Number(perBook[book]) / canonicalVerses < 0.85;
  }
  const iso = String(packEntry?.lang || packEntry?.iso || packEntry?.code || "").trim().toLowerCase();
  if (EVA_KNOWN_PORTION_BOOKS_BY_LANG[iso]) {
    return EVA_KNOWN_PORTION_BOOKS_BY_LANG[iso].has(book);
  }
  const vCount = Number(packEntry?.versesCount || packEntry?.verses_count || 0);
  const bCount = Number(packEntry?.booksCount || packEntry?.books_count || 0);
  if (vCount > 0 && bCount > 0 && bCount === availableBooks.length && totalAvailableCanonical > 0) {
    return vCount / totalAvailableCanonical < 0.85;
  }
  return false;
}

function decodeEvangeliosCapabilitiesFromTiers(packEntry = null) {
  const vec = Array.isArray(packEntry?.bookEpistemicTiers)
    ? packEntry.bookEpistemicTiers
    : Array.isArray(packEntry?.book_epistemic_tiers)
      ? packEntry.book_epistemic_tiers
      : null;
  const availableBooks = [];
  const isPortionByBook = {};
  if (vec && vec.length >= 17) {
    for (const [book, idx] of EVA_GOSPEL_INDICES) {
      const bits = ((Number(vec[idx >>> 2]) || 0) >>> ((idx & 3) * 2)) & 0x03;
      if (bits === 0 || bits === 1) {
        availableBooks.push(book);
      }
    }
  } else if (Array.isArray(packEntry?.available_books) || Array.isArray(packEntry?.availableBooks)) {
    const rawBooks = packEntry.available_books || packEntry.availableBooks;
    const bookSet = new Set(rawBooks.map((b) => String(b).toUpperCase()));
    for (const [book] of EVA_GOSPEL_INDICES) {
      if (bookSet.has(book)) {
        availableBooks.push(book);
      }
    }
  }
  const canonicalByBook = Object.fromEntries(EVA_GOSPEL_INDICES.map(([b, , c]) => [b, c]));
  const totalAvailableCanonical = availableBooks.reduce((acc, b) => acc + (canonicalByBook[b] || 0), 0);
  for (const book of availableBooks) {
    isPortionByBook[book] = resolveBookIsPortion(
      packEntry,
      book,
      canonicalByBook[book] || 678,
      availableBooks,
      totalAvailableCanonical,
    );
  }
  const productMode = availableBooks.length === 4
    ? "full_series"
    : availableBooks.length > 0
      ? "individual_manuals"
      : "excluded";
  return {
    availableBooks,
    productMode,
    isPortionByBook,
    hasAnyEvangelio: availableBooks.length > 0,
  };
}

export function resolveVehicularBridge3Step(iso, ssotEntry = null, sources = {}) {
  const norm = String(iso || "").trim().toLowerCase();
  const paso1 = resolveHornOfAfricaOrRegionalBridge(norm, ssotEntry);
  if (paso1 && paso1 !== norm && isHostedCorpusLanguage(paso1, sources)) return paso1;
  const country = String(ssotEntry?.country || ssotEntry?.isoCountry || "").trim().toUpperCase();
  const region = String(ssotEntry?.macro_region_id || ssotEntry?.macroRegionId || ssotEntry?.region || "").trim().toLowerCase();
  const macroCandidate =
    ["MX", "GT", "HN", "SV", "NI", "CR", "PA", "CO", "PE", "EC", "BO", "VE", "AR", "CL", "PY", "UY"].includes(country) ||
    region.includes("latam") ||
    region.includes("amer")
      ? "es"
      : ["ID", "MY"].includes(country)
        ? "id"
        : ["IN", "NP"].includes(country)
          ? "hi"
          : ["SA", "EG", "IQ", "SY", "JO", "MA", "DZ", "TN"].includes(country) || region.includes("mena")
            ? "ar"
            : ["FR", "CD", "SN", "CI", "CM", "HT"].includes(country)
              ? "fr"
              : ["BR", "AO", "MZ"].includes(country)
                ? "pt"
                : ["RU", "BY", "KZ", "KG"].includes(country)
                  ? "ru"
                  : "en";
  if (macroCandidate !== norm && (isHostedCorpusLanguage(macroCandidate, sources) || macroCandidate === "es" || macroCandidate === "en")) {
    return macroCandidate;
  }
  return norm === "es" ? "en" : "es";
}

export function resolveSeBridgeRecommendation({
  iso = "es",
  seBridgeIndex = null,
  availableBooksCount = 66,
  ssotEntry = null,
  sources = {},
} = {}) {
  const norm = String(iso || "es").trim().toLowerCase();
  const seItems = seBridgeIndex?.items && typeof seBridgeIndex.items === "object" ? seBridgeIndex.items : {};
  const rawEntry = seItems[norm] || null;
  const recommendedBridgeCode = resolveVehicularBridge3Step(norm, ssotEntry, sources);
  const partialCorpus = Number(availableBooksCount) < 66 || Boolean(rawEntry);
  return {
    iso: norm,
    recommendedBridgeCode,
    partialCorpus,
    hasSeBridge: Boolean(rawEntry),
    seMask: Array.isArray(rawEntry) ? Number(rawEntry[1]) || 0 : 0,
  };
}

// --- [language_selector_view.js] ---
// ============================================================================
// web/mostrador/language_selector_view.js — Selector de Lenguas Desacoplado (SLICE-EKO-EXIT-06)
// Separa estrictamente Obra (Biblia / Felices / Evangelios) vs Lengua (Tier 1 vs Long-Tail SIL 7,164)
// vs Variante/Ortografia, evitando mezclar variantes bn-BD/bn-IN de Felices en modo Biblia.
// ============================================================================

const SISTER_WORK_ONLY_LANG_CODES = Object.freeze({
  felices: new Set(["bn-bd", "bn-in"]),
  evangelios: new Set(["gn", "quc"]),
});

const UNTESTED_SEED_BRIDGE_FALLBACK = new Set(["es", "en", "ar"]);
const dynamicVerifiedTier1Set = new Set();

export function registerDynamicVerifiedTier1Codes(codes = []) {
  for (const raw of Array.isArray(codes) ? codes : []) {
    const clean = String(raw || "").trim().toLowerCase();
    if (clean && clean !== "epo") {
      dynamicVerifiedTier1Set.add(clean);
    }
  }
}

/**
 * Particiona una lista de lenguas en Tier 1 (biblias completas / Tier 0-1) vs Long-Tail (Tier 2-4 / censo SIL),
 * aislando las lenguas exclusivas de obras hermanas (p. ej. `bn-BD`/`bn-IN` de Felices) cuando no corresponden a la obra activa.
 */
export function partitionLanguagesTier1AndLongTail(
  entries = [],
  { activeWork = "biblia", verifiedTier1Codes = null } = {},
) {
  const work = String(activeWork || "biblia").trim().toLowerCase();
  const seen = new Set();
  const tier1 = [];
  const longTail = [];
  const sisterWorkOnly = [];
  const injectedTier1 = new Set(dynamicVerifiedTier1Set);
  for (const c of Array.isArray(verifiedTier1Codes) ? verifiedTier1Codes : []) {
    const lc = String(c || "").trim().toLowerCase();
    if (lc && lc !== "epo") injectedTier1.add(lc);
  }

  for (const raw of Array.isArray(entries) ? entries : []) {
    if (!raw || typeof raw !== "object") continue;
    const code = String(raw.code || raw.iso639_3 || "").trim();
    const norm = code.toLowerCase();
    if (!norm || norm === "epo" || seen.has(norm)) continue;
    seen.add(norm);

    const isFelicesOnly = SISTER_WORK_ONLY_LANG_CODES.felices.has(norm);
    const isEvangOnly = SISTER_WORK_ONLY_LANG_CODES.evangelios.has(norm);
    if (isFelicesOnly && work !== "felices") {
      sisterWorkOnly.push({ ...raw, code, workScope: "felices" });
      continue;
    }
    if (isEvangOnly && work !== "evangelios") {
      sisterWorkOnly.push({ ...raw, code, workScope: "evangelios" });
      continue;
    }

    const seal = String(raw.sovereignSeal || raw.sovereign_tier || raw.tier || "").toUpperCase();
    const hasNumericTier = raw.tier !== undefined && raw.tier !== null && !Number.isNaN(Number(raw.tier));
    const numericTier = hasNumericTier ? Number(raw.tier) : -1;
    const books = Number(
      raw.booksCount || raw.books_count || raw.canonicalBooksPresent || raw.canonical_books_present || 0,
    );
    const hasExplicitTierMeta = hasNumericTier || Boolean(seal) || books > 0;
    const isTier1 =
      numericTier === 0 ||
      numericTier === 1 ||
      seal.includes("TIER_0") ||
      seal.includes("TIER_1") ||
      seal === "CANONICAL_HUMAN_COMPLETE" ||
      seal === "VERIFIED" ||
      books === 66 ||
      injectedTier1.has(norm) ||
      (!hasExplicitTierMeta && UNTESTED_SEED_BRIDGE_FALLBACK.has(norm));
    if (isTier1) {
      tier1.push({ ...raw, code });
    } else {
      longTail.push({ ...raw, code });
    }
  }

  return {
    activeWork: work,
    tier1,
    longTail,
    sisterWorkOnly,
    counts: {
      tier1Count: tier1.length,
      longTailCount: longTail.length,
      excludedSisterCount: sisterWorkOnly.length,
      totalCount: tier1.length + longTail.length,
    },
  };
}

/**
 * Localiza las opciones de lengua puente (`Bridge: Auto` -> `Puente: Automático`) respetando el idioma UI activo.
 */
export function localizeBridgeLangSelectLabels(bridgeSelect, uiLocale = "es") {
  if (!bridgeSelect || !bridgeSelect.options) return false;
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  for (const opt of Array.from(bridgeSelect.options)) {
    const val = String(opt?.value || "").trim();
    if (!val) {
      opt.textContent = isEn ? "Bridge: Auto" : "Puente: Automático";
    } else {
      opt.textContent = `${isEn ? "Bridge" : "Puente"}: ${val.toUpperCase()}`;
    }
  }
  return true;
}

/**
 * Renderiza el selector desacoplado Tier 1 vs Comunidades / Long-Tail sin mezcla de obras.
 */
export function renderDecoupledLanguageSelectorHtml({
  entries = [],
  activeLang = "es",
  activeWork = "biblia",
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const { tier1, longTail, counts } = partitionLanguagesTier1AndLongTail(entries, {
    activeWork,
  });
  const activeNorm = String(activeLang || "es").trim().toLowerCase();

  const renderBtn = (item) => {
    const code = String(item.code || item.iso639_3 || "").trim();
    const rawLabel = String(item.displayLabel || item.name || code).replace(/^[\u{1F1E6}-\u{1F1FF}]{2}\s*/u, "").trim();
    const sel = code.toLowerCase() === activeNorm ? "true" : "false";
    const isoTag = code ? `<span class="ek-iso-tag">${escapeHtml(code.toUpperCase())}</span>` : "";
    return `<button type="button" class="uls-chip polyglot-window-row" role="option" data-corpus-lang="${escapeHtml(code)}" aria-selected="${sel}">${isoTag}<bdi dir="auto">${escapeHtml(rawLabel)}</bdi></button>`;
  };

  return (
    `<div id="decoupledLanguageSelector" data-active-work="${escapeHtml(activeWork)}" data-tier1-count="${counts.tier1Count}" data-longtail-count="${counts.longTailCount}" data-total-visible="${counts.totalCount}">` +
    `<div class="ek-mb-sm" data-lang-tier-group="tier1">` +
    `<strong class="ek-title-sm">${isEn ? `Major Full Bibles (${counts.tier1Count})` : `Biblias Completas (${counts.tier1Count})`}</strong>` +
    `<div class="chip-wrap-row">${tier1.map(renderBtn).join("")}</div>` +
    `</div>` +
    `<div data-lang-tier-group="longtail">` +
    `<strong class="ek-title-sm">${isEn ? `Minority &amp; Community Languages (${counts.longTailCount})` : `Comunidades y Lenguas Minoritarias (${counts.longTailCount})`}</strong>` +
    `<div class="chip-wrap-row">${longTail.map(renderBtn).join("")}</div>` +
    `</div>` +
    `</div>`
  );
}

// --- [se_bridge_core.js] ---
// @ekovoz-spec[OLA-SE1 | D2-SE..D6-SE | S-SE1-02]
// Nucleo puro L0 para puente Ekovoz <-> ScriptureEarth (0 dependencias, Node + Navegador ESM).

const ISO_MACROLANG_MAP = Object.freeze({
  es: ["spa"], spa: ["es"], en: ["eng"], eng: ["en"], fr: ["fra"], fra: ["fr"],
  pt: ["por"], por: ["pt"], de: ["deu"], deu: ["de"], it: ["ita"], ita: ["it"],
  ru: ["rus"], rus: ["ru"], ja: ["jpn"], jpn: ["ja"], ko: ["kor"], kor: ["ko"],
  hi: ["hin"], hin: ["hi"], bn: ["ben"], ben: ["bn"], ur: ["urd"], urd: ["ur"],
  id: ["ind"], ind: ["id"], tr: ["tur"], tur: ["tr"], vi: ["vie"], vie: ["vi"],
  he: ["heb"], heb: ["he"],
  ar: ["arb"], arb: ["ara", "arz", "apc"],
  ara: ["arb", "arz", "apc", "ary", "arq", "acm", "aeb", "ayl", "apd", "shu", "mey"],
  fa: ["pes"], fas: ["pes", "prs"], pes: ["fas", "prs"],
  zh: ["cmn"], zho: ["cmn"], zht: ["cmn"], "zh-hans": ["cmn"], "zh-hant": ["cmn"], cmn: ["zh-hans", "zh-hant"],
  sw: ["swh", "swa"], swa: ["swh", "swc"], swh: ["swa"],
  pus: ["pbt", "pbu", "pst"], pbt: ["pus"], pbu: ["pus"], pst: ["pus"],
  ful: ["fuf", "fuh", "ffm", "fub", "fuc", "fue", "fui", "fuq", "fuv"],
  msa: ["zlm", "ind"], zlm: ["msa", "ind"],
});

export function resolveCanonicalIso3Candidates(rawCode = "") {
  const clean = String(rawCode || "").trim().toLowerCase();
  if (!clean) return [];
  const seen = new Set([clean]);
  const out = [clean];
  for (const mapped of ISO_MACROLANG_MAP[clean] || []) {
    if (mapped && !seen.has(mapped)) {
      seen.add(mapped);
      out.push(mapped);
    }
  }
  return out;
}

export const SE_CAP_BITS = Object.freeze({
  PDF_TEXT: 1,
  SAB_TEXT: 2,
  AUDIO: 4,
  APP: 8,
  VIDEO: 16,
  YOUVERSION: 32,
  GRN: 64,
  MULTI_ROD: 128,
});

export const SE_DIRECT_VALUE_MASK =
  SE_CAP_BITS.PDF_TEXT | SE_CAP_BITS.SAB_TEXT | SE_CAP_BITS.AUDIO | SE_CAP_BITS.APP;

export const SE_NAV_BY_LOCALE = Object.freeze({
  en: "00eng.php", es: "00spa.php", pt: "00por.php", fr: "00fra.php", nl: "00nld.php",
  de: "00deu.php", zh: "00cmn.php", "zh-hans": "00cmn.php", "zh-hant": "00cmn.php",
  ko: "00kor.php", ru: "00rus.php", ar: "00arb.php",
});

export function buildScriptureEarthUrl(idx, uiLocale = "en") {
  const numIdx = Number(idx);
  if (!Number.isInteger(numIdx) || numIdx <= 0) return "";
  const clean = String(uiLocale || "en").trim().toLowerCase();
  const base = clean.split(/[-_]/)[0];
  const nav = SE_NAV_BY_LOCALE[clean] || SE_NAV_BY_LOCALE[base] || "00eng.php";
  return `https://scriptureearth.org/${nav}?idx=${numIdx}`;
}

export function shouldSurfaceSeBridge({ mask = 0, regime = "R1", ooniSeStatus = "ok" } = {}) {
  const m = Number(mask) || 0;
  if (m === 0) return false;
  const reg = String(regime || "R1").trim().toUpperCase();
  const isRestricted = reg.startsWith("R3") || reg.startsWith("R4") || reg.startsWith("R5");
  if (!isRestricted) return true;
  if (String(ooniSeStatus || "").trim().toLowerCase() === "blocked") return false;
  return (m & SE_DIRECT_VALUE_MASK) !== 0;
}

export function formatSeCapabilityBadges(mask = 0, uiLocale = "es") {
  const m = Number(mask) || 0;
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const badges = [];
  if (m & SE_CAP_BITS.PDF_TEXT) badges.push("PDF");
  if (m & SE_CAP_BITS.SAB_TEXT) badges.push(isEn ? "Web Text" : "Texto web");
  if (m & SE_CAP_BITS.AUDIO) badges.push("Audio");
  if (m & SE_CAP_BITS.APP) badges.push("App");
  if (m & SE_CAP_BITS.VIDEO) badges.push(isEn ? "Video" : "Video");
  if (m & SE_CAP_BITS.YOUVERSION) badges.push("YouVersion");
  if (m & SE_CAP_BITS.GRN) badges.push("GRN");
  return badges;
}

export function resolveCountryOoniBridgePolicy(ooniSnapshot = null, countryCode = "") {
  const iso2 = String(countryCode || "").trim().toUpperCase().slice(0, 2);
  const entry = iso2 && ooniSnapshot?.countries ? ooniSnapshot.countries[iso2] || null : null;
  const blocked = Array.isArray(ooniSnapshot?.blocked_countries)
    ? ooniSnapshot.blocked_countries.some((c) => String(c || "").toUpperCase() === iso2)
    : false;
  return {
    regime: String(entry?.regime || ooniSnapshot?.default_regime || "R1"),
    ooniSeStatus: String(entry?.se_status || (blocked ? "blocked" : ooniSnapshot?.default_se_status || "ok")),
  };
}

export function lookupSeBridgeForIso(seIndex, isoOrCode, { uiLocale = "es", regime = "R1", ooniSeStatus = "ok", ooniSnapshot = null, countryCode = "" } = {}) {
  const items = seIndex?.items || seIndex || {};
  if (!items || typeof items !== "object") return null;
  const derived = ooniSnapshot ? resolveCountryOoniBridgePolicy(ooniSnapshot, countryCode) : null;
  const effectiveRegime = regime !== "R1" ? regime : derived?.regime || regime;
  const effectiveStatus = ooniSeStatus !== "ok" ? ooniSeStatus : derived?.ooniSeStatus || ooniSeStatus;
  for (const cand of resolveCanonicalIso3Candidates(isoOrCode)) {
    const raw = items[cand];
    if (!Array.isArray(raw) || raw.length < 2) continue;
    const idx = Number(raw[0] || 0);
    const mask = Number(raw[1] || 0);
    if (!shouldSurfaceSeBridge({ mask, regime: effectiveRegime, ooniSeStatus: effectiveStatus })) return null;
    const url = buildScriptureEarthUrl(idx, uiLocale);
    if (!url) return null;
    return {
      iso: cand,
      idx,
      mask,
      url,
      badges: formatSeCapabilityBadges(mask, uiLocale),
      hasDirectContent: (mask & SE_DIRECT_VALUE_MASK) !== 0,
    };
  }
  return null;
}

// --- [lang_funnel.js] ---
// @ekovoz-spec[REQ-BIB-011 | Decisiones 1C, 21C | test_geographic_3_tap_funnel_and_subregions]
// Embudo soberano de 7,164 idiomas (Glottolog 4.8 / ISO 639-3) — Ekovoz Mostrador Ronda 20.
// Cero dependencias de Node.js. Opera en navegador sobre shards/region_01..12.json y data/catalog.json.

const ISO1_TO_ISO3 = Object.freeze({
  es: "spa",
  en: "eng",
  stp: "stp",
  he: "heb",
  grc: "grc",
  ar: "arb",
  ja: "jpn",
  hi: "hin",
  pt: "por",
  fr: "fra",
  de: "deu",
  ru: "rus",
  zh: "cmn",
  "zh-hans": "cmn",
  "zh-hant": "cmn",
  ko: "kor",
  id: "ind",
  it: "ita",
  tr: "tur",
  vi: "vie",
  bn: "ben",
  ur: "urd",
  fa: "pes",
  sw: "swa",
});

const ISO3_TO_ISO1 = Object.freeze({
  ...Object.fromEntries(Object.entries(ISO1_TO_ISO3).map(([k, v]) => [v, k])),
  swh: "sw",
});

const MACRO_REGION_IDS = Object.freeze([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);

const REGION_SLUG_TO_ID = Object.freeze({
  "americas-mesoamerica": 1,
  "americas-andes-amazonia": 1,
  "americas-north": 2,
  "europe-west": 3,
  "europe-east": 4,
  "anatolia-caucasus-central-asia": 5,
  "europe-east-caucasus": 5,
  "mena": 6,
  "africa-north-sahel-horn": 7,
  "africa-subsaharan": 8,
  "africa-west": 8,
  "africa-east-horn": 7,
  "africa-central-south": 8,
  "asia-south": 9,
  "asia-east": 10,
  "asia-southeast": 11,
  "asia-east-se": 11,
  "oceania-pacific": 12,
});

// Tabla directa O(1) de nibbles (26^3 * 4 bits = 8,788 B exactos, ARB-EKOVOZ-104) sobre las 7,164 lenguas vivas ISO-639-3:
// nibbles 1..12 = R01..R12; nibbles 13..15 = subregiones lusófonas en R01/R08/R11 -> lengua puente 'pt' en 0 RTT.
const ISO639_3_NIBBLE_TABLE_8788_B64 =
  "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";

let _cachedIso639NibbleTable8788 = null;

function ensureIso639NibbleTable8788() {
  if (_cachedIso639NibbleTable8788) return _cachedIso639NibbleTable8788;
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  const rev = new Int8Array(128).fill(-1);
  for (let i = 0; i < 64; i += 1) rev[alphabet.charCodeAt(i)] = i;
  const out = new Uint8Array(8788);
  let outPos = 0;
  const n = ISO639_3_NIBBLE_TABLE_8788_B64.length;
  for (let i = 0; i < n && outPos < 8788; i += 4) {
    const v0 = rev[ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i) & 0x7f];
    const v1 = rev[ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i + 1) & 0x7f];
    const c2 = ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i + 2);
    const c3 = ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i + 3);
    const v2 = c2 === 61 ? 0 : rev[c2 & 0x7f];
    const v3 = c3 === 61 ? 0 : rev[c3 & 0x7f];
    const triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
    if (outPos < 8788) out[outPos++] = (triple >>> 16) & 0xff;
    if (c2 !== 61 && outPos < 8788) out[outPos++] = (triple >>> 8) & 0xff;
    if (c3 !== 61 && outPos < 8788) out[outPos++] = triple & 0xff;
  }
  _cachedIso639NibbleTable8788 = out;
  return out;
}

/**
 * Resuelve en O(1) (`3` operaciones enteras, `0` RTT de red, `8,788 B` exactos) la macro-región `1..12`
 * y condición lusófona (`pt`) para cualquiera de las `7,164` lenguas vivas `ISO-639-3` (`SLICE-EKO-V2I-21`).
 */
export function lookupIso639MacroRegionO1(isoOrLangCode) {
  const table = ensureIso639NibbleTable8788();
  const raw = String(isoOrLangCode || "").trim().toLowerCase();
  const iso3 = ISO1_TO_ISO3[raw] || (raw.includes("-") ? ISO1_TO_ISO3[raw.split("-")[0]] || raw.split("-")[0] : raw);
  if (iso3.length !== 3) {
    return { found: false, iso639_3: iso3, macroRegionId: 1, isLusophone: false, nibble: 0, tableByteLength: table.byteLength };
  }
  const c0 = iso3.charCodeAt(0) - 97;
  const c1 = iso3.charCodeAt(1) - 97;
  const c2 = iso3.charCodeAt(2) - 97;
  if (c0 < 0 || c0 >= 26 || c1 < 0 || c1 >= 26 || c2 < 0 || c2 >= 26) {
    return { found: false, iso639_3: iso3, macroRegionId: 1, isLusophone: false, nibble: 0, tableByteLength: table.byteLength };
  }
  const idx = c0 * 676 + c1 * 26 + c2;
  const nibble = (table[idx >>> 1] >>> ((idx & 1) << 2)) & 0x0f;
  if (nibble === 0) {
    return { found: false, iso639_3: iso3, macroRegionId: 1, isLusophone: false, nibble: 0, tableByteLength: table.byteLength };
  }
  const isLusophone = nibble >= 13;
  const macroRegionId = nibble === 13 ? 1 : nibble === 14 ? 8 : nibble === 15 ? 11 : nibble;
  return {
    found: true,
    iso639_3: iso3,
    macroRegionId,
    isLusophone,
    nibble,
    tableByteLength: table.byteLength,
  };
}

export function resolveMacroRegionId(regionCodeOrId) {
  if (typeof regionCodeOrId === "number" && Number.isInteger(regionCodeOrId) && regionCodeOrId >= 1 && regionCodeOrId <= 12) {
    return regionCodeOrId;
  }
  const str = String(regionCodeOrId || "").trim().toLowerCase();
  if (!str) return null;
  if (REGION_SLUG_TO_ID[str]) return REGION_SLUG_TO_ID[str];
  const m = str.match(/^(?:region[_-]?)?0?([1-9]|1[0-2])$/);
  if (m) return Number(m[1]);
  return null;
}

function normalizeLangSearchToken(input) {
  if (typeof input !== "string") {
    return "";
  }
  return input
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/['’ʼ`´]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9\u0080-\uffff]+/g, " ")
    .trim();
}

export function listMacroRegions(i18n) {
  return MACRO_REGION_IDS.map((id) => {
    const key = `region.${id}`;
    const label = i18n && typeof i18n.t === "function" ? i18n.t(key) : key;
    return {
      id,
      key,
      label,
      shardFile: `region_${String(id).padStart(2, "0")}.json`,
    };
  });
}

function buildCatalogLookup(catalog) {
  const byIso3 = new Map();
  const byCode = new Map();
  const mergeList = (items, defaults = {}) => {
    if (!Array.isArray(items)) return;
    for (const rawEntry of items) {
      if (!rawEntry || typeof rawEntry.code !== "string") continue;
      const code = rawEntry.code.toLowerCase();
      const iso3 = (rawEntry.iso639_3 || ISO1_TO_ISO3[code] || code).toLowerCase();
      const normalized = {
        ...defaults,
        ...rawEntry,
        code: rawEntry.code,
        iso639_3: iso3,
        direction: rawEntry.direction || rawEntry.dir || defaults.direction || "ltr",
        has_text: rawEntry.has_text ?? defaults.has_text ?? false,
        has_blocks: rawEntry.has_blocks ?? defaults.has_blocks ?? false,
        tier:
          rawEntry.tier ||
          defaults.tier ||
          (rawEntry.sovereign_tier === "TIER_3_PORTION_LADDER"
            ? "tier_3_portion_ladder"
            : rawEntry.draft_status === "seed_draft" ||
              rawEntry.sovereign_tier === "TIER_2_NT_PLUS_OT_SYNTH"
              ? "canonical_nt_human_ot_draft"
              : "canonical_human_complete"),
      };
      if (!byCode.has(code)) byCode.set(code, normalized);
      if (!byIso3.has(iso3)) byIso3.set(iso3, normalized);
    }
  };
  mergeList(catalog?.languages);
  mergeList(catalog?.ekpack_languages_21, { has_text: true, has_blocks: true });
  mergeList(catalog?.tier3_portion_languages, {
    has_text: true,
    has_blocks: false,
    tier: "tier_3_portion_ladder",
  });
  return { byIso3, byCode };
}

function formatBilingualLangLabel(record) {
  const iso = record.iso639_3;
  const cleanAutonym = String(record.autonym || "")
    .replace(new RegExp(`\\s*\\(${iso}\\)\\s*$`, "i"), "")
    .trim();
  const cleanExonym = String(record.exonym || "")
    .replace(new RegExp(`\\s*\\(${iso}\\)\\s*$`, "i"), "")
    .trim();

  if (cleanAutonym && cleanExonym && cleanAutonym.toLowerCase() !== cleanExonym.toLowerCase()) {
    return `${cleanAutonym} · ${cleanExonym} (${iso})`;
  }
  const primary = cleanAutonym || cleanExonym || iso;
  return `${primary} (${iso})`;
}

function enrichLanguageTuple(tuple, macroRegionId, catalogLookup, altNamesList = []) {
  if (!Array.isArray(tuple) || tuple.length < 3) {
    return null;
  }
  const iso639_3 = String(tuple[0] || "").trim().toLowerCase();
  if (!iso639_3) {
    return null;
  }
  const exonym = String(tuple[1] || iso639_3).trim();
  const autonym = String(tuple[2] || exonym).trim();
  const rawSubregions = String(tuple[3] || "");
  const subregions = rawSubregions
    .split(",")
    .map((s) => s.trim().replace(/_/g, " "))
    .filter(Boolean);

  const catEntry =
    catalogLookup.byIso3.get(iso639_3) ||
    catalogLookup.byCode.get(iso639_3) ||
    (ISO3_TO_ISO1[iso639_3] ? catalogLookup.byCode.get(ISO3_TO_ISO1[iso639_3]) : null) ||
    null;

  const code = catEntry?.code || ISO3_TO_ISO1[iso639_3] || iso639_3;
  const tier = catEntry?.tier || "glottolog_4_8_index_only";
  const hasText = Boolean(catEntry?.has_text);
  const hasBlocks = Boolean(catEntry?.has_blocks);
  const isDraft =
    tier === "seed_draft_field_review_l1_l5" || tier === "canonical_nt_human_ot_draft";
  const isTier3Portion =
    tier === "tier_3_portion_ladder" || catEntry?.sovereign_tier === "TIER_3_PORTION_LADDER";
  const sovereignSeal = !hasText
    ? "TIER_3_4_PIONEER"
    : isTier3Portion
      ? "TIER_3_PORTION_LADDER"
      : isDraft
        ? "TIER_2_FIELD_DRAFT"
        : "TIER_1_CANONICAL";

  const altNames = Array.isArray(altNamesList) ? altNamesList.filter(Boolean) : [];
  const record = {
    iso639_3,
    code,
    exonym: catEntry?.exonym && exonym === iso639_3 ? catEntry.exonym : exonym,
    autonym: catEntry?.autonym && autonym.startsWith(exonym) ? catEntry.autonym : autonym,
    subregions,
    altNames,
    macroRegionId: Number(macroRegionId) || 1,
    hasText,
    hasBlocks,
    tier,
    isDraft,
    sovereignSeal,
    direction: catEntry?.direction || "ltr",
  };
  record.displayLabel = formatBilingualLangLabel(record);
  record._searchText = normalizeLangSearchToken(
    `${record.iso639_3} ${record.code} ${record.autonym} ${record.exonym} ${record.subregions.join(" ")} ${altNames.join(" ")}`,
  );
  return record;
}

function enrichRegionShard(shard, catalog) {
  const lookup = buildCatalogLookup(catalog);
  const macroRegionId = Number(shard?.macro_region_id) || 1;
  const tuples = Array.isArray(shard?.featured_languages) ? shard.featured_languages : [];
  const altByIso = shard?.alt_names && typeof shard.alt_names === "object" ? shard.alt_names : {};
  const languages = [];
  const subregionMap = new Map();

  for (const tuple of tuples) {
    const rawIso = String(tuple?.[0] || "").trim().toLowerCase();
    const rec = enrichLanguageTuple(tuple, macroRegionId, lookup, altByIso[rawIso] || []);
    if (!rec) continue;
    languages.push(rec);
    const tags = rec.subregions.length > 0 ? rec.subregions : ["General"];
    for (const tag of tags) {
      let bucket = subregionMap.get(tag);
      if (!bucket) {
        bucket = [];
        subregionMap.set(tag, bucket);
      }
      bucket.push(rec);
    }
  }

  return {
    macroRegionId,
    totalLanguages: languages.length,
    languages,
    subregions: Array.from(subregionMap.entries()).map(([name, items]) => ({
      code: name,
      name,
      label: `${name} (${items.length})`,
      total: items.length,
      activeCount: items.filter((l) => l.hasText).length,
      languages: items,
    })),
  };
}

export function indexRegionShards(shards, catalog = { languages: [] }) {
  const lookup = buildCatalogLookup(catalog);
  const byIso = new Map();
  const byCode = new Map();
  const byRegion = new Map();

  for (const shard of Array.isArray(shards) ? shards : []) {
    const enriched = enrichRegionShard(shard, catalog);
    byRegion.set(enriched.macroRegionId, enriched);
    for (const rec of enriched.languages) {
      if (!byIso.has(rec.iso639_3)) {
        byIso.set(rec.iso639_3, rec);
      }
      byCode.set(rec.code, rec);
      byCode.set(rec.iso639_3, rec);
    }
  }

  // Ensure any catalog language not yet loaded from a region shard is also addressable by code/ISO.
  for (const entry of [
    ...(Array.isArray(catalog?.languages) ? catalog.languages : []),
    ...(Array.isArray(catalog?.ekpack_languages_21) ? catalog.ekpack_languages_21 : []),
    ...(Array.isArray(catalog?.tier3_portion_languages) ? catalog.tier3_portion_languages : []),
  ]) {
    const iso3 = (entry.iso639_3 || ISO1_TO_ISO3[entry.code] || entry.code || "").toLowerCase();
    if (!iso3 || byIso.has(iso3)) continue;
    const rec = enrichLanguageTuple(
      [iso3, entry.exonym || entry.code, entry.autonym || entry.code, ""],
      entry.macro_region_id || entry.macro_region || 1,
      lookup,
    );
    if (rec) {
      byIso.set(rec.iso639_3, rec);
      byCode.set(rec.code, rec);
      byCode.set(rec.iso639_3, rec);
    }
  }

  function search(query, options = {}) {
    const normOpts = typeof options === "number" ? { limit: options } : options || {};
    const limit = Number(normOpts.limit) > 0 ? Number(normOpts.limit) : 50;
    const regionFilter = normOpts.macroRegionId ? resolveMacroRegionId(normOpts.macroRegionId) : null;
    const normQuery = normalizeLangSearchToken(query);
    const pool = regionFilter && byRegion.has(regionFilter)
      ? byRegion.get(regionFilter).languages
      : Array.from(byIso.values());

    if (!normQuery) {
      return pool
        .slice()
        .sort((a, b) => Number(b.hasText) - Number(a.hasText) || a.displayLabel.localeCompare(b.displayLabel))
        .slice(0, limit);
    }

    const queryTokens = normQuery.split(/\s+/).filter(Boolean);
    const macroCandidates = resolveCanonicalIso3Candidates(normQuery);
    const aliasIso = ISO1_TO_ISO3[normQuery] || normQuery;
    const scored = [];

    for (const rec of pool) {
      const hay = rec._searchText;
      let matchesAll = true;
      for (const tok of queryTokens) {
        const tokCands = [tok, ISO1_TO_ISO3[tok] || tok, ...resolveCanonicalIso3Candidates(tok)];
        if (!tokCands.some((c) => hay.includes(c))) {
          matchesAll = false;
          break;
        }
      }
      if (!matchesAll) continue;

      let score = 0;
      if (rec.hasText) score += 1000;
      if (rec.iso639_3 === normQuery || rec.code === normQuery || rec.iso639_3 === aliasIso || macroCandidates.includes(rec.iso639_3)) {
        score += 500;
      } else if (
        normalizeLangSearchToken(rec.autonym).startsWith(normQuery) ||
        normalizeLangSearchToken(rec.exonym).startsWith(normQuery)
      ) {
        score += 200;
      } else {
        score += 50;
      }
      scored.push({ rec, score });
    }

    scored.sort(
      (a, b) => b.score - a.score || a.rec.displayLabel.localeCompare(b.rec.displayLabel),
    );
    return scored.slice(0, limit).map((item) => item.rec);
  }

  function listSubregions(macroRegionId) {
    const resolvedId = resolveMacroRegionId(macroRegionId);
    const region = resolvedId ? byRegion.get(resolvedId) : null;
    if (!region) return [];
    return region.subregions
      .slice()
      .sort((a, b) => b.activeCount - a.activeCount || b.total - a.total || a.name.localeCompare(b.name));
  }

  function listByRegion(macroRegionId, subregionName = "") {
    const resolvedId = resolveMacroRegionId(macroRegionId);
    const region = resolvedId ? byRegion.get(resolvedId) : null;
    if (!region) return [];
    if (!subregionName) {
      return region.languages
        .slice()
        .sort((a, b) => Number(b.hasText) - Number(a.hasText) || a.displayLabel.localeCompare(b.displayLabel));
    }
    const sub = region.subregions.find((s) => s.name === subregionName || s.code === subregionName);
    if (!sub) return [];
    return sub.languages
      .slice()
      .sort((a, b) => Number(b.hasText) - Number(a.hasText) || a.displayLabel.localeCompare(b.displayLabel));
  }

  function suggestLayer0({ navigatorLanguages = [], timeZone = "" } = {}) {
    const picked = [];
    const seen = new Set();
    const pushCode = (codeOrIso) => {
      const rec = byCode.get(String(codeOrIso || "").toLowerCase());
      if (rec && !seen.has(rec.iso639_3)) {
        seen.add(rec.iso639_3);
        picked.push(rec);
      }
    };

    for (const raw of navigatorLanguages) {
      const primary = String(raw || "").split(/[-_]/)[0].toLowerCase();
      if (primary) pushCode(primary);
    }
    if (/Mexico|Mazatlan|Monterrey|Chihuahua|Hermosillo|Merida/i.test(String(timeZone || ""))) {
      pushCode("es");
      pushCode("stp");
    }
    pushCode("en");
    pushCode("es");
    for (const rec of byIso.values()) {
      if (rec.hasText && !seen.has(rec.iso639_3)) {
        seen.add(rec.iso639_3);
        picked.push(rec);
      }
    }
    return picked;
  }

  return {
    totalUniqueIso: byIso.size,
    byIso,
    byCode,
    byRegion,
    search,
    listSubregions,
    listByRegion,
    suggestLayer0,
  };
}

export const GEOGRAPHIC_MACRO_REGIONS = Object.freeze(
  MACRO_REGION_IDS.map((id) => ({
    id,
    key: `region.${id}`,
    shardFile: `region_${String(id).padStart(2, "0")}.json`,
  }))
);

export function listCountriesInRegion(indexOrShards, macroRegionId) {
  const idx = indexOrShards && typeof indexOrShards.listSubregions === "function"
    ? indexOrShards
    : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  return idx.listSubregions(macroRegionId);
}

export function listLanguagesInCountry(indexOrShards, macroRegionId, subregionName = "") {
  const idx = indexOrShards && typeof indexOrShards.listByRegion === "function"
    ? indexOrShards
    : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  return idx.listByRegion(macroRegionId, subregionName);
}

export function searchLanguages(indexOrShards, query, options = {}) {
  const idx = indexOrShards && typeof indexOrShards.search === "function"
    ? indexOrShards
    : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  return idx.search(query, options);
}

export function suggestLayer0Languages(indexOrShards, options = {}) {
  const idx = indexOrShards && typeof indexOrShards.suggestLayer0 === "function"
    ? indexOrShards
    : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  return idx.suggestLayer0(options);
}

/**
 * Retorna una ventana acotada (`<= 36` filas por defecto, GOLD-684) sobre búsqueda o subregión.
 */
export function listLanguagesWindow(indexOrShards, { query = "", macroRegionId = 0, subregionName = "", offset = 0, limit = 36 } = {}) {
  const safeCap = Math.max(1, Math.min(36, Number(limit) || 36));
  const cleanOffset = Math.max(0, Number(offset) || 0);
  const idx = indexOrShards && typeof indexOrShards.search === "function"
    ? indexOrShards
    : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  const full = String(query || "").trim()
    ? idx.search(query, { macroRegionId: macroRegionId || undefined, limit: cleanOffset + safeCap })
    : idx.listByRegion(macroRegionId || 1, subregionName);
  return (Array.isArray(full) ? full : []).slice(cleanOffset, cleanOffset + safeCap);
}

/**
 * Embudo cero-tecleo de 3 capas (`SLICE-HIG17B-06`):
 * Capa 0: estante local (`navigator.languages` + `Intl` timezone).
 * Capa 1: 8-12 macro-regiones 3NF (sin wildcard Oceania).
 * Capa 2: lenguas de la obra activa + enlace directo a `datos/#censo` para 7,164 lenguas.
 */
export function buildZeroTyping3LayerFunnel(indexOrShards, {
  navigatorLanguages = [],
  timeZone = "",
  activeWork = "biblia",
  selectedMacroRegionId = null,
  subregionName = "",
  limit = 24,
  i18n = null,
} = {}) {
  const idx = indexOrShards && typeof indexOrShards.suggestLayer0 === "function"
    ? indexOrShards
    : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  const layer0LocalShelf = idx.suggestLayer0({ navigatorLanguages, timeZone }).slice(0, 8);
  const layer1MacroRegions = listMacroRegions(i18n).map((r) => ({
    ...r,
    subregionCount: idx.listSubregions(r.id).length,
    activeCount: (idx.byRegion?.get?.(r.id)?.languages || []).filter((l) => l.hasText).length,
  }));
  const resolvedReg = selectedMacroRegionId ? resolveMacroRegionId(selectedMacroRegionId) : null;
  const layer2Pool = resolvedReg
    ? idx.listByRegion(resolvedReg, subregionName)
    : Array.from(idx.byIso?.values?.() || []).filter((l) => l.hasText);
  return {
    layers: 3,
    requiresTyping: false,
    activeWork: String(activeWork || "biblia").toLowerCase(),
    layer0LocalShelf,
    layer1MacroRegions,
    layer2WorkLanguages: layer2Pool.slice(0, Math.max(1, Math.min(36, Number(limit) || 24))),
    censusHref: "datos/#censo",
  };
}
