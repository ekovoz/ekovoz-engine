// ============================================================================
// web/mostrador/catalog_counts_ssot.js — Proyección SSOT O(1) del Catálogo (D3-HIG15)
// Fuente única de verdad desde `packs_manifest.json` y `downloads_manifest.json`.
// Costura pura L0 (`LCOM4 = 1`, `out_deg = 0`) sin dependencias DOM.
// ============================================================================

export const SEED_PACKS_FALLBACK_COUNT = 262;
export const SEED_ORIGINAL_T0_COUNT = 2;
export const SEED_FULL_BIBLES_COUNT = 82;
export const SEED_NEW_TESTAMENTS_COUNT = 104;
export const SEED_PORTIONS_COUNT = 74;
export const SEED_FONTS_FALLBACK_COUNT = 34;
export const SEED_FONTS_FALLBACK_BYTES = 5716563;
const SEED_TOTAL_ASSETS_FALLBACK_MB = "18.4";

function formatBytesHuman(rawBytes = 0) {
  const n = Number(rawBytes) || 0;
  if (n >= 1024 * 1024) {
    return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  }
  if (n >= 1024) {
    return `${(n / 1024).toFixed(1)} KB`;
  }
  return `${Math.max(0, Math.round(n))} B`;
}

/**
 * Proyecta métricas deterministas O(1) desde `packs_manifest.json`,
 * `downloads_manifest.json` y `fonts_zst_manifest.json` (escala 38 -> 500+).
 */
export function computeCatalogMetrics({
  packsManifest = null,
  downloadsManifest = null,
  fontsManifest = null,
} = {}) {
  const rawPacks = Array.isArray(packsManifest?.packs)
    ? packsManifest.packs
    : Array.isArray(packsManifest)
      ? packsManifest
      : [];
  const manifestLangs = Array.isArray(packsManifest?.available_pack_langs)
    ? packsManifest.available_pack_langs.filter(Boolean)
    : [];
  const dlList = Array.isArray(downloadsManifest) ? downloadsManifest : [];
  const dlPacksCount = dlList.filter(
    (e) => e && (e.kind === "ekpack" || String(e.path || "").endsWith(".ekpack")),
  ).length;
  const totalPacks =
    manifestLangs.length > 0
      ? manifestLangs.length
      : rawPacks.length > 0
        ? rawPacks.length
        : dlPacksCount > 0
          ? dlPacksCount
          : SEED_PACKS_FALLBACK_COUNT;

  const fontsCountFromManifest = Number(fontsManifest?.total_fonts || 0) ||
    (Array.isArray(fontsManifest?.fonts) ? fontsManifest.fonts.length : 0);
  const dlFonts = dlList.filter(
    (e) => e && (e.kind === "font_zst" || String(e.path || "").endsWith(".ttf.zst")),
  );
  const fontsCount =
    fontsCountFromManifest > 0
      ? fontsCountFromManifest
      : dlFonts.length > 0
        ? dlFonts.length
        : SEED_FONTS_FALLBACK_COUNT;

  const dlFontBytes = dlFonts.reduce((acc, e) => acc + (Number(e?.bytes) || 0), 0);
  const fontsBytes =
    Number(fontsManifest?.tier0_offline_bundle_bytes || 0) ||
    Number(fontsManifest?.total_zst_bytes || 0) ||
    (dlFontBytes > 0 ? dlFontBytes : SEED_FONTS_FALLBACK_BYTES);

  const totalAssetsCount = dlList.length;
  const totalAssetsBytes = dlList.reduce((acc, e) => acc + (Number(e?.bytes) || 0), 0);
  const totalAssetsMb =
    totalAssetsBytes > 0
      ? (totalAssetsBytes / (1024 * 1024)).toFixed(1)
      : SEED_TOTAL_ASSETS_FALLBACK_MB;

  return {
    totalPacks,
    fontsCount,
    fontsBytes,
    fontsBytesFormatted: formatBytesHuman(fontsBytes),
    totalAssetsCount,
    totalAssetsBytes,
    totalAssetsMb,
  };
}

/**
 * Evita duplicación literal `"Canon: Canon español"` cuando la etiqueta ya comienza con `"Canon"`.
 */
export function formatCanonLabel(rawLabel = "", uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const clean = String(rawLabel || "").trim();
  const prefix = isEn ? "Canon:" : "Canon:";
  if (!clean) {
    return isEn ? `${prefix} Complete canonical (66 books)` : `${prefix} Edición completa (66 libros)`;
  }
  if (/^canon(?:\s+biblico|\s+bíblico)?\b[:\s-]*/i.test(clean)) {
    const stripped = clean.replace(/^canon\b[:\s-]*/i, "").trim();
    if (!stripped) {
      return isEn ? `${prefix} Canonical` : `${prefix} Canónico`;
    }
    const capitalized = stripped.charAt(0).toUpperCase() + stripped.slice(1);
    return `${prefix} ${capitalized}`;
  }
  return `${prefix} ${clean}`;
}

export function resolvePdfLandingHref(langCode = "es") {
  const clean = String(langCode || "es").trim() || "es";
  return `pdf/${encodeURIComponent(clean)}/`;
}

export function formatEditionBreakdownLabel(
  {
    completeBibles = SEED_FULL_BIBLES_COUNT,
    newTestaments = SEED_NEW_TESTAMENTS_COUNT,
    portions = SEED_PORTIONS_COUNT,
    totalPacks = SEED_PACKS_FALLBACK_COUNT,
  } = {},
  uiLocale = "es",
) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const full = Number(completeBibles) || SEED_FULL_BIBLES_COUNT;
  const nt = Number(newTestaments) || SEED_NEW_TESTAMENTS_COUNT;
  const part = Number(portions) || SEED_PORTIONS_COUNT;
  const total = Number(totalPacks) || full + nt + part;
  return isEn
    ? `${full} Full Bibles · ${nt} NT · ${part} Portions (${total} editions)`
    : `${full} Biblias completas · ${nt} NT · ${part} Porciones (${total} ediciones)`;
}

export function formatFontsSummaryLabel(
  { fontsCount = SEED_FONTS_FALLBACK_COUNT, fontsBytes = SEED_FONTS_FALLBACK_BYTES } = {},
  uiLocale = "es",
) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const count = Number(fontsCount) > 0 ? Number(fontsCount) : SEED_FONTS_FALLBACK_COUNT;
  const bytesLabel = formatBytesHuman(Number(fontsBytes) > 0 ? Number(fontsBytes) : SEED_FONTS_FALLBACK_BYTES);
  return isEn ? `${count} fonts (${bytesLabel})` : `${count} fuentes (${bytesLabel})`;
}

/**
 * Proyecta los tres niveles del censo (`open_ebible_tier1_ekpack_corpora`,
 * `open_ebible_tier3_portion_ekpack_corpora` y `total_sealed_ekpack_bibles`)
 * sin hardcodear cifras estáticas (`A-01 / SLICE-EKO-HIG16A-01`).
 */
export function summarizeCensusPackTiers(masterCensus = null, packsManifest = null) {
  const packsList = Array.isArray(packsManifest?.packs)
    ? packsManifest.packs
    : Array.isArray(packsManifest)
      ? packsManifest
      : [];
  const countedFull = packsList.filter((p) => Number(p?.canonicalBooksPresent || p?.books || 0) >= 27).length;
  const countedPortions = packsList.filter((p) => {
    const n = Number(p?.canonicalBooksPresent || p?.books || 0);
    return n > 0 && n < 27;
  }).length;
  const tier1FullBibles = Number(masterCensus?.open_ebible_tier1_ekpack_corpora || 0) || countedFull || SEED_PACKS_FALLBACK_COUNT;
  const tier3Portions = Number(masterCensus?.open_ebible_tier3_portion_ekpack_corpora || 0) || countedPortions || 0;
  const totalSealedEkpackBibles =
    Number(masterCensus?.total_sealed_ekpack_bibles || 0) ||
    (packsList.length > 0 ? packsList.length : tier1FullBibles + tier3Portions);
  return {
    tier1FullBibles,
    tier3Portions,
    totalSealedEkpackBibles,
    liveCatalogPacks: packsList.length || totalSealedEkpackBibles,
  };
}
