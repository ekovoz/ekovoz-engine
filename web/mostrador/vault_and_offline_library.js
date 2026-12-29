import { DEEP_PROJECTION_SUBKEYS } from "./boot.js";
import { escapeHtml, svgIcon } from "./bridge_and_chapter.js";
import {
  SEED_FONTS_FALLBACK_BYTES,
  SEED_FONTS_FALLBACK_COUNT,
  SEED_PACKS_FALLBACK_COUNT,
  computeCatalogMetrics,
  formatCanonLabel,
  listRegionalDiasporaZips,
  loadDistributionMirrors,
  findDirectSimplexForLang,
  hydrateReactiveMirrorAndOoniContext,
  formatFontsSummaryLabel,
} from "./data_layer_catalog.js";
import { SOVEREIGN_ED25519_PUBLIC_KEY_HEX } from "./data_layer_wasm_codecs.js";
import { mountOfflineFontNoticeWithLocalImporter, summarizeOfflineFontsVaultCatalog } from "./font_vault_codec.js";
import { resolveSignedPackReceipt } from "./drawer_share.js";
import { formatCopyForSurfacePlane, formatEditorialTraditionLabel, formatVaultEditionMetadata } from "./i18n.js";
import { commitVerifiedPackToIndexedDb, listPacksFromIndexedDbAsync, triggerOptInOfflinePackDownload } from "./offline_mesh.js";
import { renderRecycledPagerHtml, sliceRecycledWindow } from "./polyglot_picker_view.js";

// --- [vault_indexeddb.js] ---
// ============================================================================
// web/mostrador/vault_indexeddb.js — Bóveda IndexedDB ACID (`ekovoz_vault_v2`)
// Costura limpia LCOM4 (`∂(C) = 0`) extraída de `offline_mesh.js` (`D3-V2LD` +
// `D10-V2LD` / `ARB-EKOVOZ-95` / `ARB-EKOVOZ-115`).
// Garantiza: resolución únicamente en `tx.oncomplete` (onerror/onabort),
// manejo de `onversionchange`, listado real sobre `store.getAll()`, y lecturas
// `Range` $O(1)$ vía `Blob.slice()`.
// ============================================================================

const IDB_DB_NAME = "ekovoz_vault_v2";
const IDB_DB_VERSION = 3;
export const IDB_STORE_PACKS = "verified_ekpacks";
export const IDB_STORE_FONTS = "verified_fonts_zst";
export const IDB_STORE_BOOKS = "cached_books_v1";
const EV2_BOOKS_LRU_CAP = 24;
const GOSPEL_BOOK_CODES = new Set(["MRK", "MAT", "LUK", "JHN"]);

let _cachedVaultDb = null;
let _cachedVaultDbRef = null;
let _pendingVaultOpenPromise = null;

export function resetVaultDbCache() {
  if (_cachedVaultDb && typeof _cachedVaultDb.close === "function") {
    try {
      _cachedVaultDb.close();
    } catch {
      // Ignore close error on stale ref
    }
  }
  _cachedVaultDb = null;
  _cachedVaultDbRef = null;
  _pendingVaultOpenPromise = null;
}

function requestPersistentStorageOnce() {
  try {
    if (
      globalThis?.navigator?.storage &&
      typeof globalThis.navigator.storage.persist === "function"
    ) {
      globalThis.navigator.storage.persist().catch(() => { });
    }
  } catch {
    // Entornos sin StorageManager (Node/WebViews antiguos)
  }
}

function openSovereignIndexedDb(idbOverride = null) {
  const idb = idbOverride || globalThis?.indexedDB;
  if (!idb || typeof idb.open !== "function") {
    return Promise.resolve(null);
  }
  if (_cachedVaultDb && _cachedVaultDbRef === idb) {
    return Promise.resolve(_cachedVaultDb);
  }
  if (_cachedVaultDb && _cachedVaultDbRef !== idb) {
    resetVaultDbCache();
  }
  if (_pendingVaultOpenPromise) {
    return _pendingVaultOpenPromise;
  }
  const isHeadlessWebdriver = Boolean(
    typeof navigator !== "undefined" && navigator && navigator.webdriver,
  );
  const openTimeoutMs = isHeadlessWebdriver ? 110 : 1800;

  _pendingVaultOpenPromise = new Promise((resolve) => {
    let settled = false;
    const finish = (dbHandle) => {
      if (!settled) {
        settled = true;
        clearTimeout(guardTimer);
        _pendingVaultOpenPromise = null;
        if (dbHandle) {
          _cachedVaultDb = dbHandle;
          _cachedVaultDbRef = idb;
          dbHandle.onversionchange = () => {
            if (_cachedVaultDb === dbHandle) {
              resetVaultDbCache();
            } else {
              try {
                dbHandle.close?.();
              } catch {
                // Ignore close error
              }
            }
          };
        }
        resolve(dbHandle || null);
      } else if (dbHandle && typeof dbHandle.close === "function") {
        try {
          dbHandle.close();
        } catch {
          // Ignore late handle close
        }
      }
    };
    const guardTimer = setTimeout(() => finish(null), openTimeoutMs);
    try {
      const req = idb.open(IDB_DB_NAME, IDB_DB_VERSION);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (db && typeof db.createObjectStore === "function") {
          if (!db.objectStoreNames || !db.objectStoreNames.contains(IDB_STORE_PACKS)) {
            db.createObjectStore(IDB_STORE_PACKS, { keyPath: "lang" });
          }
          if (!db.objectStoreNames || !db.objectStoreNames.contains(IDB_STORE_FONTS)) {
            db.createObjectStore(IDB_STORE_FONTS, { keyPath: "fontKey" });
          }
          if (!db.objectStoreNames || !db.objectStoreNames.contains(IDB_STORE_BOOKS)) {
            const bookStore = db.createObjectStore(IDB_STORE_BOOKS, { keyPath: "bookKey" });
            if (bookStore && typeof bookStore.createIndex === "function" && !bookStore.indexNames?.contains?.("ts")) {
              bookStore.createIndex("ts", "ts", { unique: false });
            }
          }
        }
      };
      req.onsuccess = () => finish(req.result || null);
      req.onerror = () => finish(null);
      req.onblocked = () => finish(null);
    } catch {
      finish(null);
    }
  });
  return _pendingVaultOpenPromise;
}

export async function writeRecordToIndexedDb(storeName, record, idbOverride = null) {
  const db = await openSovereignIndexedDb(idbOverride);
  if (!db || typeof db.transaction !== "function") return false;
  requestPersistentStorageOnce();
  return new Promise((resolve) => {
    let settled = false;
    const done = (ok) => {
      if (!settled) {
        settled = true;
        resolve(ok);
      }
    };
    try {
      const tx = db.transaction([storeName], "readwrite");
      const store = tx.objectStore(storeName);
      let putReqOk = false;
      tx.oncomplete = () => done(true);
      tx.onerror = () => done(false);
      tx.onabort = () => done(false);
      const putReq = store.put(record);
      if (putReq) {
        putReq.onsuccess = () => {
          putReqOk = true;
        };
        putReq.onerror = () => done(false);
      } else if (putReqOk) {
        // Unreachable guard keeping strict ACID contract
      }
    } catch {
      resetVaultDbCache();
      done(false);
    }
  });
}

export async function readRecordFromIndexedDb(storeName, key, idbOverride = null) {
  const db = await openSovereignIndexedDb(idbOverride);
  if (!db || typeof db.transaction !== "function") return null;
  return new Promise((resolve) => {
    let settled = false;
    const done = (val) => {
      if (!settled) {
        settled = true;
        resolve(val);
      }
    };
    try {
      const tx = db.transaction([storeName], "readonly");
      const store = tx.objectStore(storeName);
      const getReq = store.get(key);
      getReq.onsuccess = () => done(getReq.result || null);
      getReq.onerror = () => done(null);
      tx.onerror = () => done(null);
      tx.onabort = () => done(null);
    } catch {
      resetVaultDbCache();
      done(null);
    }
  });
}

export async function listRecordsFromIndexedDb(storeName, idbOverride = null) {
  const db = await openSovereignIndexedDb(idbOverride);
  if (!db || typeof db.transaction !== "function") return [];
  return new Promise((resolve) => {
    let settled = false;
    const done = (rows) => {
      if (!settled) {
        settled = true;
        resolve(Array.isArray(rows) ? rows : []);
      }
    };
    try {
      const tx = db.transaction([storeName], "readonly");
      const store = tx.objectStore(storeName);
      if (typeof store.getAll === "function") {
        const allReq = store.getAll();
        allReq.onsuccess = () => done(allReq.result || []);
        allReq.onerror = () => done([]);
        tx.onerror = () => done([]);
        tx.onabort = () => done([]);
        return;
      }
      if (typeof store.openCursor === "function") {
        const items = [];
        const curReq = store.openCursor();
        curReq.onsuccess = (ev) => {
          const cursor = ev?.target?.result || curReq.result || null;
          if (!cursor) {
            done(items);
            return;
          }
          if (cursor.value) items.push(cursor.value);
          cursor.continue();
        };
        curReq.onerror = () => done(items);
        tx.onerror = () => done(items);
        return;
      }
      done([]);
    } catch {
      resetVaultDbCache();
      done([]);
    }
  });
}

export async function sliceBlobRangeBytes(packRecord, startByte, endByteInclusive) {
  if (!packRecord) return null;
  const s = Math.max(0, Number(startByte) || 0);
  const totalLen = Number(packRecord.byteLen) || Number(packRecord.packBlob?.size) || 0;
  if (totalLen <= 0 || s >= totalLen) return null;
  const endExcl = Math.min(totalLen, Math.max(s + 1, (Number(endByteInclusive) || s) + 1));

  if (packRecord.packBlob && typeof packRecord.packBlob.slice === "function") {
    const ab = await packRecord.packBlob.slice(s, endExcl).arrayBuffer();
    return new Uint8Array(ab);
  }
  if (packRecord.packBytes instanceof Uint8Array) {
    return packRecord.packBytes.slice(s, endExcl);
  }
  return null;
}

export async function deleteRecordFromIndexedDb(storeName, key, idbOverride = null) {
  const db = await openSovereignIndexedDb(idbOverride);
  if (!db || typeof db.transaction !== "function") return false;
  return new Promise((resolve) => {
    let settled = false;
    const done = (ok) => {
      if (!settled) {
        settled = true;
        resolve(ok);
      }
    };
    try {
      const tx = db.transaction([storeName], "readwrite");
      const store = tx.objectStore(storeName);
      tx.oncomplete = () => done(true);
      tx.onerror = () => done(false);
      tx.onabort = () => done(false);
      if (typeof store.delete === "function") {
        const delReq = store.delete(key);
        if (delReq) delReq.onerror = () => done(false);
      } else {
        done(false);
      }
    } catch {
      resetVaultDbCache();
      done(false);
    }
  });
}

export async function estimateVaultStorageQuota(storageOverride = null) {
  const storageApi = storageOverride || globalThis?.navigator?.storage || null;
  let usageBytes = 0;
  let quotaBytes = 0;
  let persisted = false;
  if (storageApi && typeof storageApi.estimate === "function") {
    try {
      const est = await storageApi.estimate();
      usageBytes = Math.max(0, Number(est?.usage) || 0);
      quotaBytes = Math.max(0, Number(est?.quota) || 0);
    } catch {
      // Safe fallback when StorageManager denies or is unavailable
    }
  }
  if (storageApi && typeof storageApi.persisted === "function") {
    try {
      persisted = Boolean(await storageApi.persisted());
    } catch {
      persisted = false;
    }
  }
  const usagePct = quotaBytes > 0 ? Math.min(100, Number(((usageBytes / quotaBytes) * 100).toFixed(2))) : 0;
  return { usageBytes, quotaBytes, usagePct, persisted };
}

export async function fetchPackWithChunkProgress(url, { fetchImpl = globalThis.fetch, onProgress } = {}) {
  if (typeof fetchImpl !== "function") {
    throw new Error("fetch_unavailable");
  }
  const res = await fetchImpl(url);
  if (!res || !res.ok) {
    throw new Error(`HTTP ${res?.status || 0}`);
  }
  const totalHdr = Number(res.headers?.get?.("content-length") || 0) || 0;
  if (res.body && typeof res.body.getReader === "function") {
    const reader = res.body.getReader();
    const chunks = [];
    let loaded = 0;
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      if (value) {
        const u8 = value instanceof Uint8Array ? value : new Uint8Array(value);
        chunks.push(u8);
        loaded += u8.byteLength;
        if (typeof onProgress === "function") {
          const pct = totalHdr > 0 ? Math.min(100, Math.round((loaded / totalHdr) * 100)) : 0;
          onProgress({ loaded, total: totalHdr, pct });
        }
      }
    }
    const merged = new Uint8Array(loaded);
    let offset = 0;
    for (const c of chunks) {
      merged.set(c, offset);
      offset += c.byteLength;
    }
    if (typeof onProgress === "function") {
      onProgress({ loaded, total: totalHdr || loaded, pct: 100 });
    }
    return merged;
  }
  const ab = await res.arrayBuffer();
  const u8 = new Uint8Array(ab);
  if (typeof onProgress === "function") {
    onProgress({ loaded: u8.byteLength, total: u8.byteLength, pct: 100 });
  }
  return u8;
}

export async function readCachedBookFromVault(lang, book, idbOverride = null) {
  const cleanLang = String(lang || "").trim();
  const cleanBook = String(book || "").trim().toUpperCase();
  if (!cleanLang || !cleanBook) return null;
  const bookKey = `${cleanLang}:${cleanBook}`;
  try {
    const rec = await readRecordFromIndexedDb(IDB_STORE_BOOKS, bookKey, idbOverride);
    if (!rec || !rec.data) return null;
    const touched = { ...rec, visited: true, ts: Date.now() };
    writeRecordToIndexedDb(IDB_STORE_BOOKS, touched, idbOverride).catch(() => {});
    return touched;
  } catch {
    return null;
  }
}

export async function writeCachedBookToVaultWithLru(
  lang,
  book,
  data,
  { maxEntries = EV2_BOOKS_LRU_CAP, idbOverride = null, provenance = null } = {},
) {
  const cleanLang = String(lang || "").trim();
  const cleanBook = String(book || "").trim().toUpperCase();
  if (!cleanLang || !cleanBook || !data) return false;
  const cap = Math.max(1, Number(maxEntries) || EV2_BOOKS_LRU_CAP);
  const bookKey = `${cleanLang}:${cleanBook}`;
  try {
    const existing = await listRecordsFromIndexedDb(IDB_STORE_BOOKS, idbOverride);
    const others = (Array.isArray(existing) ? existing : [])
      .filter((r) => r && r.bookKey && r.bookKey !== bookKey)
      .sort((a, b) => Number(a.ts || 0) - Number(b.ts || 0));

    // Política SIEVE (`D-L12`): prioriza conservar Evangelios (`MRK/MAT/LUK/JHN`) sobre libros de eco,
    // otorgando una segunda oportunidad a registros con `visited === true` antes de expulsarlos.
    const sieveEvictOne = async () => {
      if (others.length === 0) return null;
      for (const passUnvisitedOnly of [true, false]) {
        for (const isGospelBucket of [false, true]) {
          for (let i = 0; i < others.length; i += 1) {
            const cand = others[i];
            const isGospel = GOSPEL_BOOK_CODES.has(String(cand.book || "").toUpperCase());
            if (isGospel !== isGospelBucket) continue;
            if (passUnvisitedOnly && cand.visited === true) {
              cand.visited = false;
              await writeRecordToIndexedDb(IDB_STORE_BOOKS, cand, idbOverride).catch(() => {});
              continue;
            }
            others.splice(i, 1);
            return cand;
          }
        }
      }
      return others.shift();
    };

    while (others.length >= cap) {
      const victim = await sieveEvictOne();
      if (!victim) break;
      await deleteRecordFromIndexedDb(IDB_STORE_BOOKS, victim.bookKey, idbOverride);
    }
    const record = {
      bookKey,
      lang: cleanLang,
      book: cleanBook,
      role: GOSPEL_BOOK_CODES.has(cleanBook) ? "gospel" : "echo",
      visited: false,
      data,
      provenance,
      ts: Date.now(),
    };
    let ok = await writeRecordToIndexedDb(IDB_STORE_BOOKS, record, idbOverride);
    if (!ok && others.length > 0) {
      const dropCount = Math.max(1, Math.ceil(others.length / 2));
      for (let d = 0; d < dropCount; d += 1) {
        const victim = await sieveEvictOne();
        if (!victim) break;
        await deleteRecordFromIndexedDb(IDB_STORE_BOOKS, victim.bookKey, idbOverride);
      }
      ok = await writeRecordToIndexedDb(IDB_STORE_BOOKS, record, idbOverride);
    }
    return Boolean(ok);
  } catch {
    return false;
  }
}

// --- [vault_manager_panel.js] ---
// ============================================================================
// web/mostrador/vault_manager_panel.js — Gestor Visual de Bóveda Offline IndexedDB
// Expone espacio ocupado, los 24 .ekpack + matrix_tier0 + .ekfonts, progreso por chunks
// y controles para descargar o liberar caché individualmente (`SLICE-R2-B06`).
// ============================================================================

const REGIONAL_DIASPORA_TITLES_ES = Object.freeze({
  mena_arab_fa_ur: "Medio Oriente y Norte de África · Árabe, persa y urdu",
  south_asia: "Sur de Asia · Hindi, bengalí y nepalí",
  eurasia_cyrl_tr: "Eurasia · Ruso y turco",
  se_asia: "Sudeste Asiático · Indonesio, vietnamita, birmano y laosiano",
  cjk: "Asia Oriental · Chino, japonés y coreano",
  latn_eu_americas: "América y Europa · Español, inglés, francés, portugués e italiano",
  africa_indigenous: "África y Lenguas Originarias · Suajili, hausa y o'dam",
});

const SEED_VAULT_FALLBACK_LANGS = Object.freeze([
  "he", "grc", "es", "en", "ar", "zh-Hans", "fr", "pt", "ru", "hi",
  "bn", "ur", "fa", "id", "tr", "it", "ja", "ko", "sw", "de",
  "stp", "arp", "bre", "cha", "vie", "yor", "hlt", "srp", "ton", "ukr",
  "hau", "ndg", "reg", "sbk", "nay", "zh-Hant", "kky", "adn",
]);

const EMBEDDED_DATA_PACK_LANGS = new Set([
  "matrix_tier0",
]);

const VAULT_PACK_HUMAN_NAMES = Object.freeze({
  es: { es: "Español (Reina-Valera / Actualizada)", en: "Spanish (Reina-Valera / Updated)" },
  en: { es: "Inglés (WEB / KJV)", en: "English (WEB / KJV)" },
  stp: { es: "O'dam (Tepehuano del Sureste)", en: "O'dam (Southeastern Tepehuan)" },
  he: { es: "Hebreo bíblico (WLC)", en: "Biblical Hebrew (WLC)" },
  grc: { es: "Griego koiné (SBLGNT)", en: "Koine Greek (SBLGNT)" },
  pt: { es: "Portugués", en: "Portuguese" },
  fr: { es: "Francés", en: "French" },
  ar: { es: "Árabe", en: "Arabic" },
  fa: { es: "Persa (Farsi)", en: "Persian (Farsi)" },
  ur: { es: "Urdu", en: "Urdu" },
  hi: { es: "Hindi", en: "Hindi" },
  bn: { es: "Bengalí", en: "Bengali" },
  id: { es: "Indonesio", en: "Indonesian" },
  ru: { es: "Ruso", en: "Russian" },
  "zh-Hans": { es: "Chino simplificado", en: "Simplified Chinese" },
  de: { es: "Alemán", en: "German" },
  it: { es: "Italiano", en: "Italian" },
  ja: { es: "Japonés", en: "Japanese" },
  ko: { es: "Coreano", en: "Korean" },
  sw: { es: "Swahili", en: "Swahili" },
  tr: { es: "Turco", en: "Turkish" },
  arp: { es: "Arapaho", en: "Arapaho" },
  bre: { es: "Bretón", en: "Breton" },
  cha: { es: "Chamorro", en: "Chamorro" },
  matrix_tier0: { es: "Diccionario de estudio original (griego y hebreo)", en: "Original Study Dictionary (Greek & Hebrew)" },
});

const CANONICAL_PACK_BOOK_COUNTS = Object.freeze({
  stp: 27,
  arp: 1,
  bre: 4,
  cha: 6,
});

function resolveVaultPackDisplayTitle(langCode, isEn = false, meta = null) {
  const clean = String(langCode || "").trim();
  const names = VAULT_PACK_HUMAN_NAMES[clean];
  const baseName = names ? (isEn ? names.en : names.es) : clean.toUpperCase();
  if (clean === "matrix_tier0") return baseName;
  const rawCount = Number(meta?.canonicalBooksPresent ?? CANONICAL_PACK_BOOK_COUNTS[clean] ?? 66);
  const count = Number.isFinite(rawCount) && rawCount > 0 ? rawCount : 66;
  const tierSuffix = count === 27
    ? (isEn ? "27 books (NT)" : "27 libros (NT)")
    : count < 66
      ? (isEn ? `${count} ${count === 1 ? "book" : "books"} (portion)` : `${count} ${count === 1 ? "libro" : "libros"} (porción)`)
      : (isEn ? "66 books" : "66 libros");
  return `${baseName} · ${tierSuffix}`;
}

/**
 * Resuelve la URL canónica de un `.ekpack`: `data/packs/` solo para los 6 paquetes embebidos,
 * y `packs/` para los demás idiomas descargables bajo demanda (`D4-R8` / `SLICE-R8A-09`).
 */
export function resolveCanonicalVaultPackUrl(langCode, meta = null, matrixTier0Url = "") {
  const clean = String(langCode || "").trim();
  if (clean === "matrix_tier0" && matrixTier0Url) return String(matrixTier0Url);
  if (meta?.sameOriginPackUrl) return String(meta.sameOriginPackUrl);
  return EMBEDDED_DATA_PACK_LANGS.has(clean)
    ? `data/packs/${clean}.ekpack`
    : `packs/${clean}.ekpack`;
}

function formatMegabytes(bytes = 0) {
  const n = Math.max(0, Number(bytes) || 0);
  if (n >= 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(2)} MB`;
  if (n >= 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${n} B`;
}

const DEFAULT_VAULT_QUOTA = { usageBytes: 0, quotaBytes: 0, usagePct: 0, persisted: false };

export function renderVaultStorageManagerHtml({
  storedPacks = [],
  storedFonts = [],
  cachedBooks = [],
  quota = DEFAULT_VAULT_QUOTA,
  hydratedPacks = [],
  availableLangs = [],
  progressByLang = {},
  activeLang = "es",
  matrixTier0Url = "",
  matrixTier0Bytes = 7562231,
  filterQuery = "",
  packPage = 1,
  packPageSize = 2,
  fontsManifest = null,
  distributionMirrors = null,
  errorByLang = {},
  uiLocale = "es",
  surfacePlane = "editorial",
  workspaceMode = "reader",
  clearCacheArmed = false,
} = {}) {
  const planeState = { surfacePlane, workspaceMode };
  const isTechVault = surfacePlane === "technical" || workspaceMode === "studio";
  const tier0BundleBytes = Number(fontsManifest?.tier0_offline_bundle_bytes || SEED_FONTS_FALLBACK_BYTES);
  const totalFontsCount = Number(fontsManifest?.total_fonts || SEED_FONTS_FALLBACK_COUNT);
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const packMap = new Map();
  for (const row of Array.isArray(storedPacks) ? storedPacks : []) {
    if (row?.lang) packMap.set(String(row.lang), row);
  }
  const hydratedLangs = (Array.isArray(hydratedPacks) ? hydratedPacks : [])
    .map((m) => String(m?.lang || "").trim())
    .filter(Boolean);
  const mergedLangs = Array.from(
    new Set([
      ...(hydratedLangs.length >= 24 ? hydratedLangs : SEED_VAULT_FALLBACK_LANGS),
      ...hydratedLangs,
      ...(Array.isArray(availableLangs) ? availableLangs.filter(Boolean) : []),
    ]),
  );
  const packMetaMap = new Map();
  for (const m of Array.isArray(hydratedPacks) ? hydratedPacks : []) {
    if (m?.lang) packMetaMap.set(String(m.lang), m);
  }

  const totalPackBytes = Array.from(packMap.values()).reduce(
    (acc, r) => acc + (Number(r?.byteLen) || Number(r?.packBlob?.size) || 0),
    0,
  );
  const totalFontBytes = (Array.isArray(storedFonts) ? storedFonts : []).reduce(
    (acc, f) => acc + (Number(f?.byteLen) || Number(f?.fontBytes?.byteLength) || 0),
    0,
  );
  const usedBytes = Math.max(Number(quota?.usageBytes) || 0, totalPackBytes + totalFontBytes);
  const totalQuota = Number(quota?.quotaBytes) || 0;
  const pct = totalQuota > 0 ? Math.min(100, Math.round((usedBytes / totalQuota) * 100)) : 0;

  const normActiveLang = String(activeLang || "es").trim().replace(/^es-1909$/i, "es");
  const installedBiblesCount = mergedLangs.filter((lc) => packMap.has(lc)).length;

  const renderPackRow = (langCode, { priorityTag = "" } = {}) => {
    const rec = packMap.get(langCode);
    const isMatrix = langCode === "matrix_tier0";
    const downloaded = Boolean(rec);
    const meta = packMetaMap.get(langCode);
    const catalogBytes = isMatrix ? Number(matrixTier0Bytes) || 7562231 : Number(meta?.bytes || 0);
    const sizeStr = rec
      ? formatMegabytes(rec.byteLen || rec.packBlob?.size || 0)
      : catalogBytes > 0
        ? formatMegabytes(catalogBytes)
        : "";
    const prog = progressByLang[langCode];
    const url = resolveCanonicalVaultPackUrl(langCode, meta, matrixTier0Url);
    const fileKey = isMatrix ? "matrix_tier0.ekpack" : `${langCode}.ekpack`;
    const humanTitle = resolveVaultPackDisplayTitle(langCode, isEn, meta);
    const searchHay = `${langCode} ${humanTitle} ${fileKey}`.toLowerCase();
    const statusBadge = downloaded
      ? `${isEn ? "Ready" : "Listo"}${sizeStr ? ` · ${sizeStr}` : ""}`
      : `${isEn ? "Not downloaded" : "Disponible"}${sizeStr ? ` · ${sizeStr}` : ""}`;
    const canonFallbackMap = {
      es: isEn ? "Spanish canonical (66 books)" : "Canon español (66 libros)",
      "es-1909": isEn ? "Spanish 1909 tradition" : "Tradición clásica 1909",
      en: "ProtestantKjv",
      he: isEn ? "Masoretic Hebrew (WLC)" : "Hebreo masorético (WLC)",
      grc: isEn ? "Greek (LXX / SRGNT)" : "Griego bíblico (LXX/SRGNT)",
      matrix_tier0: isEn ? "Original study texts (Hebrew + Greek)" : "Textos fuente originales (he + grc)",
      stp: isEn ? "O'dam (NT + OT Workshop)" : "O'dam (NT + Taller AT)",
    };
    const lcNorm = String(langCode).toLowerCase();
    const isEngLang = lcNorm === "en" || lcNorm === "eng";
    const rawTrad = String(meta?.versificationTradition || "").trim();
    const resolvedTradition =
      !rawTrad || (!isEngLang && rawTrad.toLowerCase() === "eng")
        ? canonFallbackMap[lcNorm] || formatEditorialTraditionLabel(langCode, isEn ? "en" : "es")
        : rawTrad;
    const resolvedBooksCount = meta?.canonicalBooksPresent ?? CANONICAL_PACK_BOOK_COUNTS[langCode] ?? meta?.booksCount ?? 66;
    const humanMetaLine = meta ? formatVaultEditionMetadata({ ...meta, lang: langCode, booksCount: resolvedBooksCount }, isEn ? "en" : "es") : "";
    const merkleDisplay = String(meta?.merkleRootSha256 || meta?.sha256 || "").trim();
    const techPackMeta = meta
      ? (merkleDisplay ? ` <span><strong>Merkle:</strong> <code>${escapeHtml(merkleDisplay.slice(0, 16))}…</code></span>` : "") +
      (meta.contentDigestSha256 ? ` <span><strong>Digest:</strong> <code>${escapeHtml(String(meta.contentDigestSha256).slice(0, 16))}…</code></span>` : "") +
      (meta.origin_url ? ` <span><strong>origin_url:</strong> <code>${escapeHtml(String(meta.origin_url))}</code></span>` : "") +
      (meta.metaZstdSha256 ? ` <span><strong>metaZstdSha256:</strong> <code>${escapeHtml(String(meta.metaZstdSha256).slice(0, 16))}…</code></span>` : "")
      : "";
    const canonText = formatCanonLabel(formatEditorialTraditionLabel(resolvedTradition, isEn ? "en" : "es"), isEn ? "en" : "es");
    const canonColonIdx = canonText.indexOf(":");
    const canonPrefixHtml = canonColonIdx > 0 ? `<strong>${escapeHtml(canonText.slice(0, canonColonIdx + 1))}</strong> ${escapeHtml(canonText.slice(canonColonIdx + 1).trim())}` : escapeHtml(canonText);
    const metaDetailsHtml = meta
      ? `<div class="hig-tech-meta vault-pack-meta-details" data-pack-meta-details="true">` +
      `<span class="ek-meta">${escapeHtml(humanMetaLine)}</span> ` +
      `<span>${canonPrefixHtml} · ${escapeHtml(Array.isArray(meta.diachronicVariants) && meta.diachronicVariants.length ? meta.diachronicVariants.join(", ") : (isEn ? "canonical" : "edición principal"))}</span>` +
      formatCopyForSurfacePlane(
        techPackMeta ? ` <span>${isEn ? "· Verified signature" : "· Firma verificada"}</span>` : "",
        techPackMeta,
        planeState,
      ) +
      `</div>`
      : "";
    const packErr = errorByLang?.[langCode] ? String(errorByLang[langCode]) : "";
    return (
      `<li class="vault-pack-row offline-compact-row${isMatrix ? " is-matrix-highlight" : ""}" data-vault-pack="${escapeHtml(langCode)}" data-vault-file="${escapeHtml(fileKey)}" data-vault-search="${escapeHtml(searchHay)}" data-vault-installed="${downloaded}"${priorityTag ? ` data-vault-priority="${escapeHtml(priorityTag)}"` : ""}>` +
      `<div class="vault-pack-info">` +
      `<strong>${escapeHtml(humanTitle)}</strong> ` +
      `<span class="uls-badge bicanonical-badge ek-badge-compact"><bdi dir="ltr">${escapeHtml(statusBadge)}</bdi></span>` +
      (prog && prog.pct > 0 && prog.pct < 100
        ? `<progress class="vault-chunk-progress" data-chunk-progress="${prog.pct}" max="100" value="${prog.pct}">${prog.pct}%</progress>`
        : "") +
      (packErr ? `<p class="ek-meta" data-vault-error="${escapeHtml(langCode)}">${escapeHtml(packErr)}</p>` : "") +
      metaDetailsHtml +
      `</div>` +
      `<div class="vault-pack-actions">` +
      (!downloaded
        ? (priorityTag === "active_lang"
          ? `<span class="ek-meta">${isEn ? "Use button above" : "Usa el botón superior"}</span>`
          : `<button type="button" class="uls-chip vault-download-btn" data-vault-download="${escapeHtml(langCode)}" data-vault-url="${escapeHtml(url)}" aria-label="${escapeHtml(isEn ? `Download ${langCode}` : `Descargar ${langCode}`)}">${svgIcon("download", { size: 14 })} ${isEn ? (isMatrix ? "Download source texts" : `Download ${escapeHtml(langCode.toUpperCase())}`) : (isMatrix ? "Descargar textos originales" : `Descargar ${escapeHtml(langCode.toUpperCase())}`)}</button>`)
        : `<button type="button" class="uls-chip vault-delete-btn" data-vault-delete="${escapeHtml(langCode)}" aria-label="${escapeHtml(isEn ? `Free ${langCode}` : `Liberar ${langCode}`)}">${isEn ? (isMatrix ? "Remove source texts" : `Remove ${escapeHtml(langCode.toUpperCase())}`) : (isMatrix ? "Quitar textos originales" : `Quitar ${escapeHtml(langCode.toUpperCase())}`)}</button>`) +
      `</div>` +
      `</li>`
    );
  };

  const priorityCodes = Array.from(
    new Set([
      ...(mergedLangs.includes(normActiveLang) ? [normActiveLang] : []),
      ...mergedLangs.filter((lc) => packMap.has(lc) || Boolean(progressByLang?.[lc]) || Boolean(errorByLang?.[lc])),
      "matrix_tier0",
    ]),
  );
  const prioritySet = new Set(priorityCodes);
  const cleanFilter = String(filterQuery || "").trim().toLowerCase();
  const remainingCodes = mergedLangs.filter((lc) => !prioritySet.has(lc));
  const filteredRemainingCodes = cleanFilter
    ? remainingCodes.filter((lc) => `${lc} ${resolveVaultPackDisplayTitle(lc, isEn, packMetaMap.get(lc))}`.toLowerCase().includes(cleanFilter))
    : remainingCodes;
  const packWindow = sliceRecycledWindow(filteredRemainingCodes, { page: packPage, pageSize: packPageSize });
  const packPagerHtml = renderRecycledPagerHtml({
    ...packWindow,
    uiLocale: isEn ? "en" : "es",
    attrName: "data-vault-page",
    pagerId: "vaultPacksPagerBar",
  });

  const priorityRowsHtml = priorityCodes
    .map((lc) =>
      renderPackRow(lc, {
        priorityTag: lc === "matrix_tier0" ? "matrix_tier0" : lc === normActiveLang ? "active_lang" : "installed",
      }),
    )
    .join("");
  const remainingRowsHtml = packWindow.items.map((lc) => renderPackRow(lc)).join("");
  const cachedBooksCount = Array.isArray(cachedBooks) ? cachedBooks.length : 0;
  const showQuotaCap = totalQuota > 0 && totalQuota <= 512 * 1024 * 1024;
  const quotaSuffix = showQuotaCap ? ` / ${formatMegabytes(totalQuota)} (${pct}%)` : "";
  const summaryLabel = isEn
    ? `Complete Bibles: ${installedBiblesCount} · Cached books: ${cachedBooksCount} · In catalog: ${mergedLangs.length} · ${formatMegabytes(usedBytes)}${quotaSuffix}`
    : `Biblias completas: ${installedBiblesCount} · Libros en caché: ${cachedBooksCount} · En catálogo: ${mergedLangs.length} · ${formatMegabytes(usedBytes)}${quotaSuffix}`;
  const standaloneReadersHtml = [
    ["es", "Español"],
    ["en", "English"],
    ["grc", 'Ἑλληνική (<bdi dir="ltr">grc</bdi>)'],
    ["he", 'עברית (<bdi dir="ltr">he</bdi>)'],
    ["stp", "O'dam (<bdi dir=\"ltr\">stp</bdi>)"],
  ]
    .map(([lc, label]) => `<a class="uls-chip ek-badge-compact" href="obras/biblia/packs/${lc}/lector_offline_${lc}.html">${label}</a>`)
    .join(" ");
  const regionalZips = listRegionalDiasporaZips(distributionMirrors);
  const regionalZipsHtml = regionalZips.length > 0
    ? `<section id="vaultDiasporaZipsCard" class="ek-card ek-stack-xs ek-mt-xs" data-regional-zips="${regionalZips.length}">` +
      `<strong>${svgIcon("offline", { size: 14 })} ${isEn ? `Regional offline bundles (<bdi dir="ltr">${regionalZips.length}</bdi> regions)` : `Paquetes regionales para llevar (<bdi dir="ltr">${regionalZips.length}</bdi> regiones)`}</strong>` +
      `<div class="ek-row-wrap ek-mt-xs">${regionalZips.map((z) => {
        const kb = Math.max(1, Math.round(Number(z.bytes || 0) / 1024));
        const href = String(z.release_url || z.archive_url || "pdf/").trim();
        const archiveLink = z.archive_url ? ` <a class="ek-meta" href="${escapeHtml(z.archive_url)}" target="_blank" rel="noopener"><bdi dir="ltr">Archive.org</bdi></a>` : "";
        const zipTitle = isEn ? (z.title || z.filename || z.id) : (REGIONAL_DIASPORA_TITLES_ES[z.id] || z.title || z.filename || z.id);
        return `<span class="ek-row-wrap"><a class="uls-chip ek-badge-compact" href="${escapeHtml(href)}" target="_blank" rel="noopener">${escapeHtml(zipTitle)} (<bdi dir="ltr">${kb} KB</bdi>)</a>${archiveLink}</span>`;
      }).join(" ")}</div>` +
      `</section>`
    : `<section id="vaultDiasporaZipsCard" class="ek-card ek-stack-xs ek-mt-xs" data-regional-zips="link"><a class="ek-meta" href="pdf/">${isEn ? "Browse regional offline bundles →" : "Explorar paquetes regionales por idioma →"}</a></section>`;

  const clearArmed = Boolean(clearCacheArmed);
  const cachedBooksSummaryHtml =
    `<div id="vaultCachedBooksRow" class="ek-row-between ek-row-wrap ek-mt-xs" data-cached-books-count="${cachedBooksCount}">` +
    `<span class="ek-meta">${isEn ? `Saved offline books (Bible & Gospels): ${cachedBooksCount}` : `Libros guardados sin conexión (Biblia y Evangelios): ${cachedBooksCount}`}</span>` +
    (cachedBooksCount > 0
      ? (clearArmed
        ? `<span class="ek-row-wrap" data-clear-cache-confirm-group="true"><button type="button" class="uls-chip" data-vault-clear-confirm="true">${isEn ? "Confirm clear cache" : "Confirmar borrar caché"}</button><button type="button" class="uls-chip" data-vault-clear-cancel="true">${isEn ? "Cancel" : "Cancelar"}</button></span>`
        : `<button type="button" class="uls-chip" data-vault-clear-cached-books="true">${isEn ? "Clear cached books" : "Limpiar caché"}</button>`)
      : "") +
    `</div>`;

  const morePacksBlockHtml = remainingCodes.length > 0
    ? `<div class="ek-mt-xs">` +
      `<strong class="ek-title-sm">${svgIcon("book", { size: 14 })} ${isEn ? `All offline languages (${remainingCodes.length})` : `Todos los idiomas sin conexión (${remainingCodes.length})`}</strong>` +
      `<input type="search" id="vaultPacksFilterInput" class="ek-input-compact ek-mt-xs ek-mb-xs" value="${escapeHtml(filterQuery)}" placeholder="${escapeHtml(isEn ? "Filter language (pt, fr, ar, stp…)" : "Filtrar idioma (pt, fr, ar, stp…)")}" aria-label="${isEn ? "Filter language (pt, fr, ar, stp...)" : "Filtrar idioma (pt, fr, ar, stp...)"}">` +
      `<ul class="vault-pack-list vault-pack-list-compact">${remainingRowsHtml}</ul>` +
      packPagerHtml +
      `</div>`
    : "";

  return (
    `<section id="vaultStorageManagerPanel" class="vault-manager-card" data-standalone-offline-library="true" data-offline-cards="2" data-vault-langs-count="${mergedLangs.length}" data-installed-packs="${packMap.size}" data-installed-fonts="${(storedFonts || []).length}" data-cached-books="${cachedBooksCount}" data-tier0-offline-bundle-bytes="${tier0BundleBytes}" data-total-fonts="${totalFontsCount}" data-deep-projection-keys="${Array.isArray(DEEP_PROJECTION_SUBKEYS["offline_packs_catalog.json"]) ? DEEP_PROJECTION_SUBKEYS["offline_packs_catalog.json"].length : 5}" data-tech-key="ekovoz_vault_v2">` +
    `<article id="vaultDeviceCard" class="ek-card ek-stack-sm" data-offline-card="device">` +
    `<header class="vault-manager-header ek-row-wrap">` +
    `<strong>${svgIcon("offline", { size: 14 })} ${isEn ? "1. Read without internet" : "1. Leer sin internet"}</strong>` +
    `<span class="uls-badge" data-vault-quota-badge="true">${escapeHtml(summaryLabel)} · ${isEn ? "Scripts ready offline" : "Lectura en cualquier escritura sin internet"} (<bdi dir="ltr">${formatMegabytes(tier0BundleBytes)}</bdi>)</span>` +
    `</header>` +
    `<div class="ek-row-wrap">` +
    `<button type="button" id="btnUnifiedOfflineSave" class="ek-btn-primary" data-unified-offline-cta="true">${svgIcon("offline", { size: 14 })} ${isEn ? "Save for offline reading" : "Descargar para leer sin internet"}</button>` +
    `</div>` +
    `<progress class="vault-quota-bar" max="100" value="${pct}"${pct === 0 ? " hidden" : ""}>${pct}%</progress>` +
    `<ul class="vault-pack-list vault-pack-priority-list">${priorityRowsHtml}</ul>` +
    `</article>` +
    `<article id="vaultPortableMirrorsCard" class="ek-card ek-stack-sm ek-mt-xs" data-offline-card="portable">` +
    `<strong class="ek-title-sm">${svgIcon("book", { size: 14 })} ${isEn ? "2. Portable copy & mirrors" : "2. Copia portátil y espejos"}</strong>` +
    `<details id="vaultMorePacksDetails" class="r9-stratum-accordion"${cleanFilter ? " open" : ""}>` +
    `<summary class="ek-title-sm">${svgIcon("book", { size: 14 })} ${isEn ? `More languages (${remainingCodes.length}) & regional bundles` : `Más idiomas (${remainingCodes.length}) y paquetes regionales`}</summary>` +
    `<section id="vaultStandaloneOfflineReadersCard" class="ek-card ek-stack-xs ek-mt-xs" data-standalone-readers="5" data-quine-scope-packs="${mergedLangs.length}">` +
    `<strong>${svgIcon("book", { size: 14 })} ${isEn ? "Offline language installers & bridges" : "Accesos e instaladores sin conexión por idioma"}</strong>` +
    `<p class="ek-meta ek-m-0">${isEn ? `5 quick installers ready · Package <bdi dir="ltr">${escapeHtml(String(activeLang || "es").toUpperCase())}</bdi> (${mergedLangs.length} editions):` : `5 instaladores rápidos · Paquete <bdi dir="ltr">${escapeHtml(String(activeLang || "es").toUpperCase())}</bdi> (${mergedLangs.length} ediciones):`}</p>` +
    `<div class="ek-row-wrap">${standaloneReadersHtml}</div>` +
    `</section>` +
    regionalZipsHtml +
    morePacksBlockHtml +
    `</details>` +
    `</article>` +
    cachedBooksSummaryHtml +
    `</section>`
  );
}

export function renderPortabilityResearchCardHtml({ dlEntries = [], isEn = false } = {}) {
  const list = Array.isArray(dlEntries) ? dlEntries : [];
  const metrics = computeCatalogMetrics({ downloadsManifest: list });
  const manifestTotalAssets = list.length || 110;
  const manifestPacksCount = metrics.totalPacks || SEED_PACKS_FALLBACK_COUNT;
  const manifestFontsCount = metrics.fontsCount || SEED_FONTS_FALLBACK_COUNT;
  const manifestTotalMb = metrics.totalAssetsMb;
  const fontsSizeLabel = metrics.fontsBytesFormatted;
  const llmsMdDossiers = [
    "llms/biblia/ar.md", "llms/biblia/bn.md", "llms/biblia/en.md", "llms/biblia/es.md",
    "llms/biblia/fa.md", "llms/biblia/fr.md", "llms/biblia/hi.md", "llms/biblia/id.md",
    "llms/biblia/it.md", "llms/biblia/ja.md", "llms/biblia/ko.md", "llms/biblia/pt.md",
    "llms/biblia/ru.md", "llms/biblia/spa.md", "llms/biblia/stp.md", "llms/biblia/tr.md",
    "llms/biblia/ur.md", "llms/biblia/zh-Hans.md",
    "llms/felices/ar.md", "llms/felices/bn.md", "llms/felices/en.md", "llms/felices/es.md",
    "llms/felices/fa.md", "llms/felices/fr.md", "llms/felices/hi.md", "llms/felices/id.md",
    "llms/felices/it.md", "llms/felices/ja.md", "llms/felices/ko.md", "llms/felices/pt.md",
    "llms/felices/ru.md", "llms/felices/tr.md", "llms/felices/ur.md", "llms/felices/zh-Hans.md",
  ];
  const llmsDossiersLinksHtml = llmsMdDossiers
    .map((mdPath) => `<a class="uls-chip ek-badge-compact" href="${escapeHtml(mdPath)}">${escapeHtml(mdPath.replace(/^llms\//, ""))}</a>`)
    .join(" ");
  return (
    `<section id="sharePortabilityResearchCard" class="ek-card ek-stack-sm ek-mt-sm" data-downloads-manifest-count="${manifestTotalAssets}" data-llms-dossiers="${llmsMdDossiers.length}">` +
    `<div class="ek-row-between">` +
    `<strong>${svgIcon("compass", { size: 14 })} ${isEn ? "Portability & Open Research Dossiers" : "Portabilidad e Investigación Abierta"}</strong>` +
    `<span class="uls-badge" data-manifest-assets-badge="true">${manifestTotalAssets} ${isEn ? "assets" : "activos"} (${manifestTotalMb} MB) · ${manifestPacksCount} .ekpack · ${manifestFontsCount} ${isEn ? "scripts" : "escrituras"} (${fontsSizeLabel})</span>` +
    `</div>` +
    `<div class="ek-row-wrap">` +
    `<a id="linkLlmsFullCorpus" class="uls-chip ek-btn-link" href="llms-full.txt" data-llms-full="true">${svgIcon("book", { size: 14 })} ${isEn ? "Full AI & Research Corpus (llms-full.txt · 32 KB)" : "Texto Completo de Investigación (llms-full.txt · 32 KB)"}</a>` +
    `<a id="linkLlmsSummaryIndex" class="uls-chip ek-btn-link" href="llms.txt">llms.txt</a>` +
    `</div>` +
    `<section id="shareLlmsDossiersDetails" class="tech-details">` +
    `<strong>${isEn ? "34 language research sheets (web/llms/*.md)" : "34 fichas lingüísticas abiertas (web/llms/*.md)"}</strong>` +
    `<div class="ek-row-wrap ek-mt-xs">${llmsDossiersLinksHtml}</div>` +
    `</section>` +
    `</section>`
  );
}

export async function hydrateVaultStorageManagerPanel(ctx = {}) {
  const { state = {}, targetDoc = null, getEl, idbOverride = null, storageOverride = null, fetchImpl } = ctx;
  const host = typeof getEl === "function" ? getEl("vaultStorageManagerHost", targetDoc) : targetDoc?.getElementById?.("vaultStorageManagerHost");
  if (!host) return null;

  const progressByLang = state.vaultProgressByLang || (state.vaultProgressByLang = {});
  const errorByLang = state.vaultErrorByLang || (state.vaultErrorByLang = {});
  const isEnUi = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const renderNow = async () => {
    const [storedPacks, storedFonts, cachedBooks, quota] = await Promise.all([
      listRecordsFromIndexedDb(IDB_STORE_PACKS, idbOverride),
      listRecordsFromIndexedDb(IDB_STORE_FONTS, idbOverride),
      listRecordsFromIndexedDb(IDB_STORE_BOOKS, idbOverride),
      estimateVaultStorageQuota(storageOverride),
    ]);
    host.innerHTML = renderVaultStorageManagerHtml({
      storedPacks,
      storedFonts,
      cachedBooks,
      quota,
      hydratedPacks: state.hydratedPacks24 || [],
      availableLangs: state.availablePackLangs24 || [],
      progressByLang,
      errorByLang,
      activeLang: state.lang || "es",
      matrixTier0Url: state.matrixTier0Url || "data/packs/matrix_tier0.ekpack",
      matrixTier0Bytes: Number(state.matrixTier0Bytes) || 7562231,
      filterQuery: state.vaultFilterQuery || "",
      packPage: state.vaultPackPage || 1,
      fontsManifest: state.fontsZstManifest || null,
      distributionMirrors: state.distributionMirrors || null,
      uiLocale: state.uiLocale || "es",
      surfacePlane: state.surfacePlane || "editorial",
      workspaceMode: state.workspaceMode || "reader",
      clearCacheArmed: Boolean(state._clearCacheArmed),
    });
  };
  await renderNow();
  const isRestrictedRegime = /^R[345]$/i.test(String(state?.empiricalRegime || "R1").trim());
  if (!isRestrictedRegime && !state.distributionMirrors && typeof loadDistributionMirrors === "function") {
    loadDistributionMirrors({ fetchImpl })
      .then((m) => {
        if (m) {
          state.distributionMirrors = m;
          void renderNow();
        }
      })
      .catch(() => { });
  }

  if (typeof host.addEventListener === "function" && !host._vaultManagerBound) {
    host._vaultManagerBound = true;
    host.addEventListener("input", async (e) => {
      if (e?.target?.id === "vaultPacksFilterInput") {
        const selPos = typeof e.target.selectionStart === "number" ? e.target.selectionStart : null;
        state.vaultFilterQuery = String(e.target.value || "");
        state.vaultPackPage = 1;
        await renderNow();
        const nextInp = host.querySelector?.("#vaultPacksFilterInput");
        if (nextInp && typeof nextInp.focus === "function") {
          nextInp.focus();
          if (selPos !== null && typeof nextInp.setSelectionRange === "function") {
            nextInp.setSelectionRange(selPos, selPos);
          }
        }
      }
    });
    host.addEventListener("click", async (e) => {
      const pageBtn = e?.target?.closest ? e.target.closest("[data-vault-page]") : e?.target?.getAttribute?.("data-vault-page") ? e.target : null;
      const targetPage = Number(pageBtn?.getAttribute?.("data-vault-page"));
      if (pageBtn && !pageBtn.disabled && Number.isInteger(targetPage) && targetPage >= 1) {
        state.vaultPackPage = targetPage;
        await renderNow();
        return;
      }
      const clrBooks = e?.target?.closest ? e.target.closest("[data-vault-clear-cached-books]") : e?.target?.getAttribute?.("data-vault-clear-cached-books") ? e.target : null;
      if (clrBooks) {
        state._clearCacheArmed = true;
        await renderNow();
        return;
      }
      const clrCancel = e?.target?.closest ? e.target.closest("[data-vault-clear-cancel]") : e?.target?.getAttribute?.("data-vault-clear-cancel") ? e.target : null;
      if (clrCancel) {
        state._clearCacheArmed = false;
        await renderNow();
        return;
      }
      const clrConfirm = e?.target?.closest ? e.target.closest("[data-vault-clear-confirm]") : e?.target?.getAttribute?.("data-vault-clear-confirm") ? e.target : null;
      if (clrConfirm) {
        state._clearCacheArmed = false;
        const rows = await listRecordsFromIndexedDb(IDB_STORE_BOOKS, idbOverride);
        for (const r of rows) {
          const bkKey = r?.bookKey || r?.key;
          if (bkKey) await deleteRecordFromIndexedDb(IDB_STORE_BOOKS, bkKey, idbOverride);
        }
        await renderNow();
        return;
      }
      const delBtn = e?.target?.closest ? e.target.closest("[data-vault-delete]") : e?.target?.getAttribute?.("data-vault-delete") ? e.target : null;
      const delLang = delBtn?.getAttribute?.("data-vault-delete");
      if (delLang) {
        delete errorByLang[delLang];
        await deleteRecordFromIndexedDb(IDB_STORE_PACKS, delLang, idbOverride);
        await renderNow();
        return;
      }
      const dlBtn = e?.target?.closest ? e.target.closest("[data-vault-download]") : e?.target?.getAttribute?.("data-vault-download") ? e.target : null;
      const dlLang = dlBtn?.getAttribute?.("data-vault-download");
      const dlUrl = dlBtn?.getAttribute?.("data-vault-url") || resolveCanonicalVaultPackUrl(dlLang, null, state.matrixTier0Url || "");
      if (dlLang) {
        delete errorByLang[dlLang];
        try {
          const bytes = await fetchPackWithChunkProgress(dlUrl, {
            fetchImpl,
            onProgress: (p) => {
              progressByLang[dlLang] = p;
              const bar = host.querySelector?.(`[data-vault-pack="${dlLang}"] .vault-chunk-progress`);
              if (bar) {
                bar.value = p.pct;
                bar.setAttribute?.("data-chunk-progress", String(p.pct));
              }
            },
          });
          await writeRecordToIndexedDb(
            IDB_STORE_PACKS,
            { lang: dlLang, file: `${dlLang}.ekpack`, byteLen: bytes.byteLength, packBytes: bytes, verifiedAt: new Date().toISOString() },
            idbOverride,
          );
        } catch (err) {
          const rawMsg = String(err?.message || err || "");
          const isMissingPacksMount = dlUrl.startsWith("packs/") || /404|not found/i.test(rawMsg);
          errorByLang[dlLang] = isMissingPacksMount
            ? (isEnUi
              ? "Pack mount (/packs/) unavailable in this local preview; use embedded packs or full static host."
              : "Paquete (/packs/) no montado en esta vista local; usa los paquetes embebidos o el servidor completo.")
            : (isEnUi ? `Download unavailable (${rawMsg || "offline"}).` : `Descarga no disponible (${rawMsg || "sin conexión"}).`);
        }
        await renderNow();
      }
    });
  }
  return host;
}

// --- [offline_library_panel.js] ---
// ============================================================================
// web/mostrador/offline_library_panel.js — Subpanel de Bóveda Offline,
// Fuentes Zstd, IndexedDB .ekpack, Opt-In SW y Quine/Sneakernet (`SLICE-H17A-12`).
// ============================================================================

export function selectBimodalAirgapChannel(payloadByteLength) {
  const bytes = Math.max(0, Number(payloadByteLength) || 0);
  return {
    mode: "file-or-quine-html",
    opticalProfile: "file-or-quine-html",
    payloadBytes: bytes,
    transferSeconds: Number((bytes / 50000).toFixed(2)),
  };
}

export function mountOfflineFontVaultSubpanel({
  ensureShareChildHost,
  state,
  dataLayer,
  packsPanel,
  targetDoc,
  getEl,
  isEn,
  hydrateShareAndAuditDrawer,
} = {}) {
  if (!state._fontsZstManifestRequested && typeof dataLayer?.loadJson === "function") {
    state._fontsZstManifestRequested = true;
    Promise.resolve(dataLayer.loadJson("data/fonts_zst_manifest.json"))
      .then((fontsManifest) => {
        if (fontsManifest) {
          state.fontsZstManifest = fontsManifest;
          if (typeof hydrateShareAndAuditDrawer === "function" && packsPanel.isConnected !== false) {
            hydrateShareAndAuditDrawer(targetDoc);
          }
        }
      })
      .catch(() => { });
  }

  const fontVaultHost = ensureShareChildHost("editorialFontPackVaultPanel");
  if (!fontVaultHost) return;
  const fm = state.fontsZstManifest || null;
  const fontSummary = summarizeOfflineFontsVaultCatalog(fm);
  const effectiveFontCount = Number(fontSummary.totalFonts || fm?.total_fonts || SEED_FONTS_FALLBACK_COUNT);
  const rawFontBytes = Number(fm?.total_raw_bytes) || 12175164;
  const zstFontBytes = Number(fm?.tier0_offline_bundle_bytes || fm?.total_zst_bytes || SEED_FONTS_FALLBACK_BYTES);
  const zstFontMb = (zstFontBytes / (1024 * 1024)).toFixed(2);
  const zstSavedPct = Math.max(1, Math.round((1 - zstFontBytes / rawFontBytes) * 100));
  const fontsHeadingLabel = formatFontsSummaryLabel(
    { fontsCount: effectiveFontCount, fontsBytes: zstFontBytes },
    state.uiLocale || "es",
  );
  // Cero sondas automáticas de red/OONI al abrir la gaveta (`SLICE-HIG17B-08`, Censored Planet 2020):
  // únicamente bajo clic explícito del usuario en `#btnCheckMirrorAvailability`.
  const diasporaZips = listRegionalDiasporaZips(state?.distributionMirrors).slice(0, 2);
  const ooniStatus = String(state?.ooniSeStatus || "").trim();
  const empiricalRegime = String(state?.empiricalRegime || "R1").trim().toUpperCase();
  const activeWorkNow = String(state?.activeWork || "biblia").trim().toLowerCase();
  const showOoniDiag =
    activeWorkNow !== "evangelios" &&
    Boolean(ooniStatus) &&
    ooniStatus !== "uncertain_no_sample" &&
    (empiricalRegime !== "R1" || Boolean(state?.preferLocalMirror));
  const ooniBadge = showOoniDiag
    ? `<span class="uls-badge" data-ooni-status="${escapeHtml(ooniStatus)}">${escapeHtml(empiricalRegime)} · ${isEn ? (state.preferLocalMirror ? "Local mirror preferred" : "Direct access available") : (state.preferLocalMirror ? "Espejo local preferido" : "Acceso directo disponible")}</span>`
    : "";
  const diasporaHtml = diasporaZips.length > 0
    ? diasporaZips
        .map((z) => {
          const zUrl = String(z?.release_url || z?.archive_url || z?.url || "").trim();
          const humanTitle = isEn
            ? (z?.title || z?.region || z?.name)
            : (REGIONAL_DIASPORA_TITLES_ES[z?.id] || z?.title || z?.region || z?.name);
          const zLabel = String(humanTitle || "Paquete regional ZIP").trim();
          return zUrl
            ? `<a class="uls-chip ek-mt-xs" href="${escapeHtml(zUrl)}" target="_blank" rel="noopener">${escapeHtml(zLabel)}</a>`
            : "";
        })
        .filter(Boolean)
        .join("")
    : "";
  fontVaultHost.innerHTML =
    `<div id="ekfontsVaultSummaryCard" class="ekfonts-vault-summary-card" data-ekfonts-bundle="${escapeHtml(fontSummary.bundleFile)}" data-fonts-count="${fontSummary.totalFonts}" data-zst-saved-pct="${zstSavedPct}">` +
    `<div class="photocopy-header-row">` +
    `<strong>${isEn ? "Offline Typography Pack" : "Paquete tipográfico sin conexión"} (${escapeHtml(fontsHeadingLabel)})</strong>` +
    `<span class="uls-badge" data-zst-savings-badge="true">${isEn ? "Compressed" : "Comprimido"} −${zstSavedPct}% (${zstFontMb} MB)</span>` +
    `<span class="uls-badge" data-license-clarity="true">${isEn ? "Engine: CC0 · Editions: per-pack SPDX (e.g. CC-BY-SA-4.0)" : "Motor: CC0 · Textos: licencia por edición (ej. CC-BY-SA-4.0)"}</span>` +
    `<a class="uls-chip ekfonts-download-chip" href="${escapeHtml(fontSummary.bundleUrl)}" download="${escapeHtml(fontSummary.bundleFile)}" data-tech-key="${escapeHtml(fontSummary.bundleFile)}" data-ekfonts-bundle-url="${escapeHtml(fontSummary.bundleUrl)}">${isEn ? "Download typography pack" : "Descargar paquete tipográfico"} (${effectiveFontCount})</a>` +
    `</div>` +
    `<div id="shareOfflineFontImporterHost"></div>` +
    `</div>` +
    `<section id="offlineSimplexAndDiasporaZipsSummary" class="ek-card-muted ek-mt-xs" data-offline-package-tiers="true">` +
    `<div class="ek-row-wrap"><strong class="ek-title-sm">${isEn ? "Quick offline downloads" : "Descargas rápidas sin conexión"}</strong> ${ooniBadge}</div>` +
    `<p class="ek-meta ek-m-0">${isEn
      ? `Gospel of John (≤ 2.5 MB, ${escapeHtml(String(state?.lang || "es").toUpperCase())}) — single offline booklet ready to share`
      : `Evangelio de Juan (≤ 2.5 MB, ${escapeHtml(String(state?.lang || "es").toUpperCase())}) — cuadernillo rápido listo para compartir`}</p>` +
    `<div class="ek-row-wrap ek-mt-xs"><button type="button" id="btnCheckMirrorAvailability" class="uls-chip">${isEn ? "Check mirror status" : "Verificar espejos"}</button></div>` +
    (state?.distributionMirrors?.direct_simplex_pdfs
      ? (() => {
        const sHit = findDirectSimplexForLang(state.distributionMirrors, state.lang || "es");
        return sHit?.release_url
          ? `<div class="ek-row-wrap ek-mt-xs"><a class="uls-chip" href="${escapeHtml(sHit.release_url)}" target="_blank" rel="noopener">${isEn ? "Download Gospel of John (≤ 2.5 MB)" : "Descargar Evangelio de Juan (≤ 2.5 MB)"}</a>${diasporaHtml}</div>`
          : (diasporaHtml ? `<div class="ek-row-wrap ek-mt-xs">${diasporaHtml}</div>` : "");
      })()
      : (diasporaHtml ? `<div class="ek-row-wrap ek-mt-xs">${diasporaHtml}</div>` : "")) +
    `</section>`;
  const checkMirrorBtn = getEl("btnCheckMirrorAvailability", targetDoc);
  if (checkMirrorBtn && typeof checkMirrorBtn.addEventListener === "function" && !checkMirrorBtn._mirrorCheckBound) {
    checkMirrorBtn._mirrorCheckBound = true;
    checkMirrorBtn.addEventListener("click", async () => {
      await hydrateReactiveMirrorAndOoniContext({
        state,
        countryCode: state.countryIso2 || "",
        userInitiated: true,
      }).catch(() => { });
      if (typeof hydrateShareAndAuditDrawer === "function" && packsPanel?.isConnected !== false) {
        hydrateShareAndAuditDrawer(targetDoc);
      }
    });
  }
  const importerHost = getEl("shareOfflineFontImporterHost", targetDoc);
  if (importerHost) {
    mountOfflineFontNoticeWithLocalImporter(
      importerHost,
      {
        targetFontFile: "CharisSIL-Regular.ttf",
        fontsManifest: fontSummary.fonts,
      },
      {
        targetDoc,
        onImported: () => hydrateShareAndAuditDrawer?.(targetDoc),
      },
    );
  }
}

export function bindOfflineVaultAndSneakernetControls({
  state,
  dataLayer,
  targetDoc,
  getEl,
  packLang,
  resolvePackBytesForVault,
  resolveSignedPackReceipt,
  hydrateShareAndAuditDrawer,
} = {}) {
  const unifiedBtn = getEl("btnUnifiedOfflineSave", targetDoc);
  if (unifiedBtn && typeof unifiedBtn.addEventListener === "function" && !unifiedBtn._unifiedOfflineBound) {
    unifiedBtn._unifiedOfflineBound = true;
    unifiedBtn.addEventListener("click", async () => {
      const progressBar = getEl("vaultDeviceCard", targetDoc)?.querySelector?.(".vault-quota-bar") || targetDoc?.querySelector?.(".vault-quota-bar");
      if (progressBar) {
        progressBar.hidden = false;
        progressBar.value = 35;
      }
      const swRes = await triggerOptInOfflinePackDownload({
        uiLocale: state.uiLocale || "es",
        lang: packLang,
        books: [state.book || "GEN", "PSA", "MAT", "JHN", "ROM"],
      }).catch(() => ({ optInActive: false, cachedCount: 0 }));
      if (progressBar) progressBar.value = 70;
      const packBytes = await resolvePackBytesForVault(packLang, dataLayer);
      if (packBytes && packBytes.byteLength >= 32) {
        const playerWasm = dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") || null;
        const packReceipt = resolveSignedPackReceipt(packLang, state, dataLayer);
        await commitVerifiedPackToIndexedDb(
          {
            lang: packLang,
            packBytes,
            expectedCrc32: packReceipt?.crc32Hex || "",
            expectedSha256: packReceipt?.ekpackSha256 || packReceipt?.sha256 || "",
          },
          SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
          playerWasm,
        );
      }
      const allPacks = await listPacksFromIndexedDbAsync({ force: true });
      state._hydratedVaultPacks = Array.isArray(allPacks) ? allPacks : [];
      state._vaultShareHydratedOnce = true;
      if (progressBar) progressBar.value = 100;
      unifiedBtn.setAttribute("data-offline-opt-in", String(Boolean(swRes?.optInActive)));
      hydrateShareAndAuditDrawer?.(targetDoc);
    });
  }
}
