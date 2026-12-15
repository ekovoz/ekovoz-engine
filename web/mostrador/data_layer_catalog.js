import { projectNsmRealiaLexicon3NF, decodeZstdFrameInPlayerWasm } from "./data_layer_wasm_codecs.js";
import { STATUS, createFetchSource } from "./data_layer.js";
import { decodeRfc8878RawZstdFrameJs } from "./ekpack_binary_codec.js";
import { registerDynamicVerifiedTier1Codes, SE_DIRECT_VALUE_MASK, resolveCountryOoniBridgePolicy } from "./lang_funnel.js";

// ============================================================================
// web/mostrador/data_layer_catalog.js — Cargadores de Catálogo, Manifiestos,
// Editorial, Métricas SSOT y Red OONI/Espejos (SLICE-HIG20B-03).
// ============================================================================

const MAX_ONOMASTICON_BYTES = 2 * 1024 * 1024;
export const SEED_PACKS_FALLBACK_COUNT = 262;
export const SEED_ORIGINAL_T0_COUNT = 2;
export const SEED_FULL_BIBLES_COUNT = 82;
export const SEED_NEW_TESTAMENTS_COUNT = 104;
export const SEED_PORTIONS_COUNT = 74;
export const SEED_FONTS_FALLBACK_COUNT = 34;
export const SEED_FONTS_FALLBACK_BYTES = 5716563;
const SEED_TOTAL_ASSETS_FALLBACK_MB = "18.4";
const memCache = new Map();

function formatBytesHuman(rawBytes = 0) {
  const n = Number(rawBytes) || 0;
  if (n >= 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  if (n >= 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${Math.max(0, Math.round(n))} B`;
}

/** Projects O(1) catalog counts from packs, downloads, and Zstd font manifests. */
export function computeCatalogMetrics({ packsManifest = null, downloadsManifest = null, fontsManifest = null } = {}) {
  const rawPacks = Array.isArray(packsManifest?.packs) ? packsManifest.packs : Array.isArray(packsManifest) ? packsManifest : [];
  const manifestLangs = Array.isArray(packsManifest?.available_pack_langs) ? packsManifest.available_pack_langs.filter(Boolean) : [];
  const dlList = Array.isArray(downloadsManifest) ? downloadsManifest : [];
  const dlPacksCount = dlList.filter((e) => e && (e.kind === "ekpack" || String(e.path || "").endsWith(".ekpack"))).length;
  const totalPacks = manifestLangs.length > 0 ? manifestLangs.length : rawPacks.length > 0 ? rawPacks.length : dlPacksCount > 0 ? dlPacksCount : SEED_PACKS_FALLBACK_COUNT;

  const fontsCountFromManifest = Number(fontsManifest?.total_fonts || 0) || (Array.isArray(fontsManifest?.fonts) ? fontsManifest.fonts.length : 0);
  const dlFonts = dlList.filter((e) => e && (e.kind === "font_zst" || String(e.path || "").endsWith(".ttf.zst")));
  const fontsCount = fontsCountFromManifest > 0 ? fontsCountFromManifest : dlFonts.length > 0 ? dlFonts.length : SEED_FONTS_FALLBACK_COUNT;
  const dlFontBytes = dlFonts.reduce((acc, e) => acc + (Number(e?.bytes) || 0), 0);
  const fontsBytes = Number(fontsManifest?.tier0_offline_bundle_bytes || 0) || Number(fontsManifest?.total_zst_bytes || 0) || (dlFontBytes > 0 ? dlFontBytes : SEED_FONTS_FALLBACK_BYTES);

  const totalAssetsCount = dlList.length;
  const totalAssetsBytes = dlList.reduce((acc, e) => acc + (Number(e?.bytes) || 0), 0);
  const totalAssetsMb = totalAssetsBytes > 0 ? (totalAssetsBytes / (1024 * 1024)).toFixed(1) : SEED_TOTAL_ASSETS_FALLBACK_MB;
  return { totalPacks, fontsCount, fontsBytes, fontsBytesFormatted: formatBytesHuman(fontsBytes), totalAssetsCount, totalAssetsBytes, totalAssetsMb };
}

/** Formats canonical edition label without duplicate "Canon:" prefix. */
export function formatCanonLabel(rawLabel = "", uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const clean = String(rawLabel || "").trim();
  if (!clean) return isEn ? "Canon: Complete canonical (66 books)" : "Canon: Edición completa (66 libros)";
  if (/^canon(?:\s+biblico|\s+bíblico)?\b[:\s-]*/i.test(clean)) {
    const stripped = clean.replace(/^canon\b[:\s-]*/i, "").trim();
    if (!stripped) return isEn ? "Canon: Canonical" : "Canon: Canónico";
    return `Canon: ${stripped.charAt(0).toUpperCase() + stripped.slice(1)}`;
  }
  return `Canon: ${clean}`;
}

export function resolvePdfLandingHref(langCode = "es") {
  return `pdf/${encodeURIComponent(String(langCode || "es").trim() || "es")}/`;
}

export function formatEditionBreakdownLabel({ completeBibles = SEED_FULL_BIBLES_COUNT, newTestaments = SEED_NEW_TESTAMENTS_COUNT, portions = SEED_PORTIONS_COUNT, totalPacks = SEED_PACKS_FALLBACK_COUNT } = {}, uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const full = Number(completeBibles) || SEED_FULL_BIBLES_COUNT, nt = Number(newTestaments) || SEED_NEW_TESTAMENTS_COUNT, part = Number(portions) || SEED_PORTIONS_COUNT;
  const total = Number(totalPacks) || full + nt + part;
  return isEn ? `${full} Full Bibles · ${nt} NT · ${part} Portions (${total} editions)` : `${full} Biblias completas · ${nt} NT · ${part} Porciones (${total} ediciones)`;
}

export function formatFontsSummaryLabel({ fontsCount = SEED_FONTS_FALLBACK_COUNT, fontsBytes = SEED_FONTS_FALLBACK_BYTES } = {}, uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const count = Number(fontsCount) > 0 ? Number(fontsCount) : SEED_FONTS_FALLBACK_COUNT;
  const bytesLabel = formatBytesHuman(Number(fontsBytes) > 0 ? Number(fontsBytes) : SEED_FONTS_FALLBACK_BYTES);
  return isEn ? `${count} fonts (${bytesLabel})` : `${count} fuentes (${bytesLabel})`;
}

/** Projects census readiness tier counts without hardcoded static counters. */
export function summarizeCensusPackTiers(masterCensus = null, packsManifest = null) {
  const packsList = Array.isArray(packsManifest?.packs) ? packsManifest.packs : Array.isArray(packsManifest) ? packsManifest : [];
  const countedFull = packsList.filter((p) => Number(p?.canonicalBooksPresent || p?.books || 0) >= 27).length;
  const countedPortions = packsList.filter((p) => { const n = Number(p?.canonicalBooksPresent || p?.books || 0); return n > 0 && n < 27; }).length;
  const tier1FullBibles = Number(masterCensus?.open_ebible_tier1_ekpack_corpora || 0) || countedFull || SEED_PACKS_FALLBACK_COUNT;
  const tier3Portions = Number(masterCensus?.open_ebible_tier3_portion_ekpack_corpora || 0) || countedPortions || 0;
  const totalSealedEkpackBibles = Number(masterCensus?.total_sealed_ekpack_bibles || 0) || (packsList.length > 0 ? packsList.length : tier1FullBibles + tier3Portions);
  return { tier1FullBibles, tier3Portions, totalSealedEkpackBibles, liveCatalogPacks: packsList.length || totalSealedEkpackBibles };
}

async function fetchJsonLazy(relPath, { baseUrl = "", fetchImpl = globalThis.fetch, force = false } = {}) {
  const key = `${baseUrl}::${relPath}`;
  if (!force && memCache.has(key)) return memCache.get(key);
  if (typeof fetchImpl !== "function") return null;
  const p = (async () => {
    try {
      const resp = await fetchImpl(`${baseUrl}${relPath}`, { cache: "no-store" });
      return resp && resp.ok ? await resp.json() : null;
    } catch { return null; }
  })();
  memCache.set(key, p);
  const resolved = await p;
  if (!resolved) memCache.delete(key);
  return resolved;
}

export function loadDistributionMirrors(opts = {}) { return fetchJsonLazy("data/distribution_mirrors.json", opts); }
export function loadOoniReachabilitySnapshot(opts = {}) { return fetchJsonLazy("data/ooni_reachability_snapshot.json", opts); }

export function findDirectSimplexForLang(mirrorsDoc = null, langCode = "es") {
  const clean = String(langCode || "es").trim().toLowerCase(), base = clean.split(/[-_]/)[0];
  const list = Array.isArray(mirrorsDoc?.direct_simplex_pdfs) ? mirrorsDoc.direct_simplex_pdfs : [];
  return (
    list.find((it) => String(it?.lang || "").trim().toLowerCase() === clean && (Number(it?.mask ?? SE_DIRECT_VALUE_MASK) & SE_DIRECT_VALUE_MASK) !== 0) ||
    list.find((it) => String(it?.lang || "").trim().toLowerCase() === clean) ||
    list.find((it) => String(it?.lang || "").trim().toLowerCase() === base) ||
    null
  );
}

export function listRegionalDiasporaZips(mirrorsDoc = null) {
  return Array.isArray(mirrorsDoc?.regional_zips) ? mirrorsDoc.regional_zips : [];
}

export function hydrateOoniStateFromSnapshot(state = {}, snapshotDoc = null, countryCode = "") {
  const iso2 = String(countryCode || state?.countryIso2 || "").trim().toUpperCase().slice(0, 2);
  if (!state || typeof state !== "object" || !snapshotDoc || typeof snapshotDoc !== "object" || String(snapshotDoc.status || "").toLowerCase() === "no_sample") {
    const out = { regime: state?.empiricalRegime || "R1", ooniSeStatus: "uncertain_no_sample", preferLocalMirror: true };
    if (state && typeof state === "object") { state.empiricalRegime = out.regime; state.ooniSeStatus = out.ooniSeStatus; state.preferLocalMirror = true; }
    return out;
  }
  const countries = snapshotDoc.countries && typeof snapshotDoc.countries === "object" ? snapshotDoc.countries : {};
  const hasExplicitCountry = Boolean(iso2 && countries[iso2]);
  const isBlocked = Boolean(iso2 && Array.isArray(snapshotDoc.blocked_countries) && snapshotDoc.blocked_countries.map((c) => String(c || "").toUpperCase()).includes(iso2));
  const policy = resolveCountryOoniBridgePolicy(snapshotDoc, iso2);
  const seStatus = !hasExplicitCountry && !isBlocked && (!iso2 || (policy.ooniSeStatus === "ok" && !snapshotDoc.countries?.[iso2]))
    ? "uncertain_no_sample" : policy.ooniSeStatus;
  const preferLocalMirror = seStatus !== "ok";
  state.empiricalRegime = policy.regime;
  state.ooniSeStatus = seStatus;
  state.preferLocalMirror = preferLocalMirror;
  state.ooniReachabilitySnapshot = snapshotDoc;
  return { regime: policy.regime, ooniSeStatus: seStatus, preferLocalMirror };
}

export async function hydrateReactiveMirrorAndOoniContext({ state = {}, baseUrl = "", fetchImpl = globalThis.fetch, countryCode = "", userInitiated = true } = {}) {
  const regimeNow = String(state?.empiricalRegime || "R1").trim().toUpperCase();
  if (!userInitiated && /^R[345]$/i.test(regimeNow)) {
    return {
      mirrorsDoc: state?.distributionMirrors || null,
      snapshotDoc: state?.ooniReachabilitySnapshot || null,
      ooni: { regime: regimeNow, ooniSeStatus: state?.ooniSeStatus || "uncertain_no_sample", preferLocalMirror: true, skippedPassiveProbe: true },
    };
  }
  const [mirrorsDoc, snapshotDoc] = await Promise.all([
    state?.distributionMirrors || loadDistributionMirrors({ baseUrl, fetchImpl }),
    state?.ooniReachabilitySnapshot || loadOoniReachabilitySnapshot({ baseUrl, fetchImpl }),
  ]);
  if (mirrorsDoc && state && typeof state === "object") state.distributionMirrors = mirrorsDoc;
  return { mirrorsDoc, snapshotDoc, ooni: hydrateOoniStateFromSnapshot(state, snapshotDoc, countryCode) };
}

/** Creates lazy editorial, workshop, census, and onomasticon catalog loaders. */
export function createEditorialDataLoaders({ getJson, loadBytes, ensurePlayerWasmLoaded, decodeZstdFrameInPlayerWasm, STATUS, LANG_RE } = {}) {
  let hydratedRosettaIndex = null, hydratedPericopesAndGlosses = null, hydratedDiachronicAudit = null;
  let hydratedEditorialProfiles = null, hydratedFieldWorkshopData = null, hydratedMasterCensusSummary = null;
  let hydratedOfflinePacksCatalog = null, hydratedArchiveFullEditions = null, hydratedAnnotationIndexReport = null;
  let hydratedBlindCalibrationReport = null, hydratedOnomasticonCatalog = null;

  const cachedJsonLoader = (path, assign) => async () => {
    const val = await getJson(path);
    if (val) assign(val);
    return val;
  };
  const loadPhilologyRosettaIndex = cachedJsonLoader("shards/philology_rosetta_index.json", (v) => { hydratedRosettaIndex = v; });
  const loadPericopesAndGlosses = cachedJsonLoader("data/pericopes_and_glosses.json", (v) => { hydratedPericopesAndGlosses = v; });
  const loadDiachronicRegisterAudit = cachedJsonLoader("data/diachronic_register_es.json", (v) => { hydratedDiachronicAudit = v; });
  const loadEditorialProfiles = cachedJsonLoader("data/editorial_profiles.json", (v) => { hydratedEditorialProfiles = v; });
  const loadMasterCensusSummary = cachedJsonLoader("data/master_census_summary.json", (v) => { hydratedMasterCensusSummary = v; });
  const loadAnnotationIndexReport = cachedJsonLoader("data/annotation_index_report.json", (v) => { hydratedAnnotationIndexReport = v; });
  const loadBlindCalibrationReport = cachedJsonLoader("data/blind_calibration_report.json", (v) => { hydratedBlindCalibrationReport = v; });
  const loadEditorialProvenance = () => getJson("data/editorial_provenance.json");

  async function loadFieldWorkshopData(lang = "stp") {
    const safeLang = LANG_RE.test(String(lang || "").trim()) ? String(lang).trim().toLowerCase() : "stp";
    const val = await getJson(`data/field_workshop_${safeLang}.json`).catch(() => null);
    if (val) { hydratedFieldWorkshopData = val; return val; }
    const zstBytes = await loadBytes(`packs/taller/${safeLang}.json.zst`).catch(() => null);
    if (!(zstBytes instanceof Uint8Array) || zstBytes.byteLength === 0) return null;
    const wasmMod = await ensurePlayerWasmLoaded().catch(() => null);
    const raw = wasmMod && wasmMod.status === STATUS.READY ? decodeZstdFrameInPlayerWasm(wasmMod, zstBytes, 4 * 1024 * 1024) : decodeRfc8878RawZstdFrameJs(zstBytes, 4 * 1024 * 1024);
    if (!raw || raw.byteLength === 0) return null;
    const parsed = JSON.parse(new TextDecoder("utf-8").decode(raw));
    if (parsed) hydratedFieldWorkshopData = parsed;
    return parsed;
  }

  async function loadOfflinePacksCatalog() {
    const catalogDoc = await getJson("data/offline_packs_catalog.json").catch(() => null);
    const packsManifest = catalogDoc && Array.isArray(catalogDoc.packs) && catalogDoc.packs.length > 0
      ? catalogDoc
      : await getJson("packs/packs_manifest.json").catch(() => null);
    const verifiedTier1 = (Array.isArray(packsManifest?.packs) ? packsManifest.packs : []).filter((p) => Number(p?.tier) <= 1 && p?.lang).map((p) => String(p.lang));
    if (verifiedTier1.length > 0) registerDynamicVerifiedTier1Codes(verifiedTier1);
    hydratedOfflinePacksCatalog = { ...(catalogDoc || {}), packsManifest: packsManifest || null };
    return hydratedOfflinePacksCatalog;
  }

  async function loadArchiveFullEditions() {
    if (hydratedArchiveFullEditions) return hydratedArchiveFullEditions;
    const val = await getJson("data/archive_full_editions.json").catch(() => null);
    if (val) hydratedArchiveFullEditions = val;
    return val;
  }

  async function loadFieldWorkshopStpLexicon() {
    const doc = hydratedFieldWorkshopData || (await loadFieldWorkshopData("stp"));
    if (!doc || typeof doc !== "object") return [];
    const lex = doc.stp_ot_lexicon_600 || doc.stp_lexicon_600 || doc.stp_lexicon || [];
    return Array.isArray(lex) ? lex : [];
  }

  async function loadOnomasticonCatalog() {
    if (hydratedOnomasticonCatalog) return hydratedOnomasticonCatalog;
    let zstBytes = await loadBytes("data/onomasticon_3657.json.zst").catch(() => null);
    if (!(zstBytes instanceof Uint8Array) || zstBytes.byteLength === 0) zstBytes = await loadBytes("packs/onomasticon_3657.json.zst").catch(() => null);
    if (!(zstBytes instanceof Uint8Array) || zstBytes.byteLength === 0) return null;
    const wasmMod = await ensurePlayerWasmLoaded().catch(() => null);
    const rawBytes = wasmMod && wasmMod.status === STATUS.READY ? decodeZstdFrameInPlayerWasm(wasmMod, zstBytes, MAX_ONOMASTICON_BYTES) : decodeRfc8878RawZstdFrameJs(zstBytes, MAX_ONOMASTICON_BYTES);
    if (!rawBytes || rawBytes.byteLength === 0 || rawBytes.byteLength > MAX_ONOMASTICON_BYTES) throw new Error("ONOMASTICON_ZSTD_CAP_EXCEEDED");
    hydratedOnomasticonCatalog = JSON.parse(new TextDecoder("utf-8").decode(rawBytes));
    return hydratedOnomasticonCatalog;
  }

  return {
    loadPhilologyRosettaIndex, loadPericopesAndGlosses, loadDiachronicRegisterAudit, loadEditorialProfiles,
    loadEditorialProvenance, loadFieldWorkshopData, loadFieldWorkshopStpLexicon, loadMasterCensusSummary,
    loadOfflinePacksCatalog, loadArchiveFullEditions, loadAnnotationIndexReport, loadBlindCalibrationReport,
    loadOnomasticonCatalog,
    getHydratedRosettaIndex: () => hydratedRosettaIndex,
    getHydratedPericopesAndGlosses: () => hydratedPericopesAndGlosses,
    getHydratedDiachronicAudit: () => hydratedDiachronicAudit,
    getHydratedEditorialProfiles: () => hydratedEditorialProfiles,
    getHydratedFieldWorkshopData: () => hydratedFieldWorkshopData,
    getHydratedMasterCensusSummary: () => hydratedMasterCensusSummary,
    getHydratedOfflinePacksCatalog: () => hydratedOfflinePacksCatalog,
    getHydratedArchiveFullEditions: () => hydratedArchiveFullEditions,
    getHydratedAnnotationIndexReport: () => hydratedAnnotationIndexReport,
    getHydratedBlindCalibrationReport: () => hydratedBlindCalibrationReport,
    getHydratedOnomasticonCatalog: () => hydratedOnomasticonCatalog,
  };
}

export async function loadNsmRealiaLexiconFromSource({ createFetchSource, baseUrl = "", fetchImpl = globalThis.fetch, source = null } = {}) {
  const activeSource = source || createFetchSource({ baseUrl, fetchImpl });
  const getJson = activeSource.getJson || activeSource.readJson;
  const [pericopesDoc, rosettaDoc] = await Promise.all([
    Promise.resolve(getJson.call(activeSource, "data/pericopes_and_glosses.json")).catch(() => null),
    Promise.resolve(getJson.call(activeSource, "shards/philology_rosetta_index.json")).catch(() => null),
  ]);
  return projectNsmRealiaLexicon3NF(pericopesDoc || {}, rosettaDoc || {});
}
