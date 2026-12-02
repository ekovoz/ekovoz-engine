// pack_route_resolver.js — Pure ES module routing `.ekpack` assets across primary `/packs/`,
// embedded `data/packs/matrix_tier0.ekpack`, and regional overflow mounts `packs-r01..packs-r12`.

export const REGIONAL_PACK_SHARD_COUNT = 12;

export const CORE_WEB_BOOK_NAMES_LANGS = Object.freeze(
  new Set([
    "ar", "bn", "en", "es-1909", "es", "fa", "fr", "grc", "he", "hi", "id", "ja", "pt", "ru",
    "stp", "ur", "zh-Hans",
  ]),
);

/**
 * Resolves candidate JSON paths for `book_names/<lang>.json`:
 * core cold languages read from `data/book_names/`, extended/sharded languages resolve from `<mount_base>/book_names/`.
 */
export function resolveCandidateBookNamesUrls(lang, options = {}) {
  const raw = String(lang || "").trim();
  if (!raw) return [];
  if (CORE_WEB_BOOK_NAMES_LANGS.has(raw)) {
    return [`data/book_names/${raw}.json`, `packs/book_names/${raw}.json`];
  }
  const cleanLc = raw.toLowerCase();
  const out = [];
  const push = (rel) => {
    if (rel && !out.includes(rel)) out.push(rel);
  };
  const packCat = options?.packCatalog || null;
  if (Array.isArray(packCat?.packs)) {
    const entry = packCat.packs.find(
      (p) => String(p?.lang || "").trim().toLowerCase() === cleanLc,
    );
    if (entry) {
      const mount = normalizePackMountBase(
        entry.mount_base || entry.mountBase || entry.regionalMount,
      );
      if (mount && mount !== "data/packs") {
        push(`${mount}/book_names/${raw}.json`);
      }
    }
  }
  push(`packs/book_names/${raw}.json`);
  push(`data/book_names/${raw}.json`);
  return out;
}

export const REGIONAL_PACK_MOUNT_BASES = Object.freeze(
  Array.from(
    { length: REGIONAL_PACK_SHARD_COUNT },
    (_, idx) => `packs-r${String(idx + 1).padStart(2, "0")}`,
  ),
);

const REGIONAL_MOUNT_SET = new Set(REGIONAL_PACK_MOUNT_BASES);

/**
 * Validates and normalizes a relative mount base path.
 * Accepts `"packs"`, `"data/packs"`, or `"packs-r01"`..`"packs-r12"`.
 */
export function normalizePackMountBase(rawBase) {
  const clean = String(rawBase || "").trim().replace(/^\/+|\/+$/g, "");
  if (clean === "packs" || clean === "data/packs" || REGIONAL_MOUNT_SET.has(clean)) {
    return clean;
  }
  return "";
}

/**
 * Deterministic regional overflow bucket (`packs-r01`..`packs-r12`) from ISO/lang code.
 */
export function computeRegionalPackMount(lang) {
  const clean = String(lang || "es").trim().toLowerCase() || "es";
  let hash = 2166136261;
  for (let i = 0; i < clean.length; i += 1) {
    hash ^= clean.charCodeAt(i);
    hash = Math.imul(hash, 16777619) >>> 0;
  }
  const slot = (hash % REGIONAL_PACK_SHARD_COUNT) + 1;
  return `packs-r${String(slot).padStart(2, "0")}`;
}

function normalizeCandidatePath(rawPath) {
  return String(rawPath || "").trim().replace(/^\/+/, "");
}

function isMatrixTier0Lang(cleanLang) {
  return cleanLang === "matrix_tier0" || cleanLang === "tier0";
}

/**
 * Resolves the canonical primary URL for a verified `.ekpack` artifact,
 * preserving canonical BCP-47 casing (e.g., `zh-Hans.ekpack`, `zh-Hant.ekpack`)
 * required by case-sensitive CDNs such as GitHub Pages.
 */
export function resolvePackRoute(lang, manifestItem = null) {
  const rawLang = String(lang || "es").trim() || "es";
  const cleanLang = rawLang.toLowerCase();
  if (isMatrixTier0Lang(cleanLang)) {
    return "data/packs/matrix_tier0.ekpack";
  }
  const canonicalLang = String(manifestItem?.lang || rawLang).trim() || rawLang;
  const explicitUrl = normalizeCandidatePath(manifestItem?.ekpackUrl || manifestItem?.url);
  if (
    explicitUrl &&
    explicitUrl.endsWith(".ekpack") &&
    !explicitUrl.startsWith("data/packs/")
  ) {
    return explicitUrl;
  }
  const explicitMount = normalizePackMountBase(
    manifestItem?.mount_base || manifestItem?.mountBase || manifestItem?.regionalMount,
  );
  if (explicitMount) {
    return `${explicitMount}/${canonicalLang}.ekpack`;
  }
  return `packs/${canonicalLang}.ekpack`;
}

/**
 * Builds ordered fallback candidate URLs for loading a language `.ekpack`,
 * honoring canonical BCP-47 filename casing, `pack_mounts` (`packs`, `packs-r01..packs-r12`, `data/packs`),
 * and pruning failed probes.
 */
export function resolveCandidatePackUrls(lang, options = {}) {
  const rawLang = String(lang || "es").trim() || "es";
  const cleanLang = rawLang.toLowerCase();
  const failedProbes = options?.failedProbes;
  const isFailed = (candidate) => {
    if (!failedProbes) return false;
    if (typeof failedProbes.has === "function") return failedProbes.has(candidate);
    if (Array.isArray(failedProbes)) return failedProbes.includes(candidate);
    return false;
  };

  if (isMatrixTier0Lang(cleanLang)) {
    return isFailed("data/packs/matrix_tier0.ekpack") ? [] : ["data/packs/matrix_tier0.ekpack"];
  }

  const out = [];
  const pushCandidate = (candidate) => {
    const norm = normalizeCandidatePath(candidate);
    if (norm && !out.includes(norm) && !isFailed(norm)) {
      out.push(norm);
    }
  };

  const manifestItem = options?.manifestItem || null;
  const packCat = options?.packCatalog || null;
  const catEntry = Array.isArray(packCat?.packs)
    ? packCat.packs.find((p) => String(p?.lang || "").trim().toLowerCase() === cleanLang) || null
    : null;
  const canonicalLang = String(catEntry?.lang || manifestItem?.lang || rawLang).trim() || rawLang;

  if (manifestItem) {
    pushCandidate(manifestItem.ekpackUrl || manifestItem.url);
    const itemMount = normalizePackMountBase(
      manifestItem.mount_base || manifestItem.mountBase || manifestItem.regionalMount,
    );
    if (itemMount) {
      pushCandidate(`${itemMount}/${canonicalLang}.ekpack`);
    }
  }

  if (catEntry) {
    pushCandidate(catEntry.ekpackUrl || catEntry.url);
    const entryMount = normalizePackMountBase(
      catEntry.mount_base || catEntry.mountBase || catEntry.regionalMount,
    );
    if (entryMount) {
      pushCandidate(`${entryMount}/${canonicalLang}.ekpack`);
    }
  }

  const mounts = Array.isArray(packCat?.pack_mounts)
    ? packCat.pack_mounts
        .map((m) => normalizePackMountBase(typeof m === "string" ? m : m?.base_url))
        .filter(Boolean)
    : [];
  const orderedBases = mounts.length > 0 ? mounts : ["packs"];
  for (const base of orderedBases) {
    pushCandidate(`${base}/${canonicalLang}.ekpack`);
  }

  pushCandidate(`packs/${canonicalLang}.ekpack`);
  if (options?.includeRegionalFallback) {
    pushCandidate(`${computeRegionalPackMount(cleanLang)}/${canonicalLang}.ekpack`);
  }
  pushCandidate(`data/packs/${canonicalLang}.ekpack`);

  if (canonicalLang !== cleanLang) {
    for (const base of orderedBases) {
      pushCandidate(`${base}/${cleanLang}.ekpack`);
    }
    pushCandidate(`packs/${cleanLang}.ekpack`);
    if (options?.includeRegionalFallback) {
      pushCandidate(`${computeRegionalPackMount(cleanLang)}/${cleanLang}.ekpack`);
    }
    pushCandidate(`data/packs/${cleanLang}.ekpack`);
  }
  return out;
}
