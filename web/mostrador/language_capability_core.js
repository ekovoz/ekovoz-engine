// ============================================================================
// web/mostrador/language_capability_core.js — Núcleo L0 Puro de Capacidad (D2-LC..D6-LC)
// Sin dependencias DOM ni Node fs. Fuente única en memoria derivada de manifiestos reales.
// ============================================================================

import { CORE_WEB_BOOK_NAMES_LANGS } from "./pack_route_resolver.js";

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
