// ============================================================================
// web/mostrador/data_layer_editorial.js — Cargadores Perezosos Editoriales,
// Taller de Campo, Archivo Completo y Onomástico (LCOM4 C3 · `SLICE-H17A-11`).
// ============================================================================

import { projectNsmRealiaLexicon3NF } from "./data_layer_wasm_codecs.js";
import { decodeRfc8878RawZstdFrameJs } from "./ekpack_binary_codec.js";
import { registerDynamicVerifiedTier1Codes } from "./language_selector_view.js";

const MAX_ONOMASTICON_BYTES = 2 * 1024 * 1024;

export function createEditorialDataLoaders({
  getJson,
  loadBytes,
  ensurePlayerWasmLoaded,
  decodeZstdFrameInPlayerWasm,
  STATUS,
  LANG_RE,
} = {}) {
  let hydratedRosettaIndex = null;
  let hydratedPericopesAndGlosses = null;
  let hydratedDiachronicAudit = null;
  let hydratedEditorialProfiles = null;
  let hydratedFieldWorkshopData = null;
  let hydratedMasterCensusSummary = null;
  let hydratedOfflinePacksCatalog = null;
  let hydratedArchiveFullEditions = null;
  let hydratedAnnotationIndexReport = null;
  let hydratedBlindCalibrationReport = null;
  let hydratedOnomasticonCatalog = null;

  async function loadPhilologyRosettaIndex() {
    const val = await getJson("shards/philology_rosetta_index.json");
    if (val) hydratedRosettaIndex = val;
    return val;
  }

  async function loadPericopesAndGlosses() {
    const val = await getJson("data/pericopes_and_glosses.json");
    if (val) hydratedPericopesAndGlosses = val;
    return val;
  }

  async function loadDiachronicRegisterAudit() {
    const val = await getJson("data/diachronic_register_es.json");
    if (val) hydratedDiachronicAudit = val;
    return val;
  }

  async function loadEditorialProfiles() {
    const val = await getJson("data/editorial_profiles.json");
    if (val) hydratedEditorialProfiles = val;
    return val;
  }

  async function loadEditorialProvenance() {
    return getJson("data/editorial_provenance.json");
  }

  async function loadFieldWorkshopData(lang = "stp") {
    const safeLang = LANG_RE.test(String(lang || "").trim())
      ? String(lang).trim().toLowerCase()
      : "stp";
    const val = await getJson(`data/field_workshop_${safeLang}.json`).catch(() => null);
    if (val) {
      hydratedFieldWorkshopData = val;
      return val;
    }
    const zstBytes = await loadBytes(`packs/taller/${safeLang}.json.zst`).catch(() => null);
    if (!zstBytes || !(zstBytes instanceof Uint8Array) || zstBytes.byteLength === 0) return null;
    const wasmMod = await ensurePlayerWasmLoaded().catch(() => null);
    const raw = wasmMod && wasmMod.status === STATUS.READY
      ? decodeZstdFrameInPlayerWasm(wasmMod, zstBytes, 4 * 1024 * 1024)
      : decodeRfc8878RawZstdFrameJs(zstBytes, 4 * 1024 * 1024);
    if (!raw || raw.byteLength === 0) return null;
    const parsed = JSON.parse(new TextDecoder("utf-8").decode(raw));
    if (parsed) hydratedFieldWorkshopData = parsed;
    return parsed;
  }

  async function loadMasterCensusSummary() {
    const val = await getJson("data/master_census_summary.json");
    if (val) hydratedMasterCensusSummary = val;
    return val;
  }

  async function loadOfflinePacksCatalog() {
    const catalogDoc = await getJson("data/offline_packs_catalog.json").catch(() => null);
    const packsManifest =
      catalogDoc && Array.isArray(catalogDoc.packs) && catalogDoc.packs.length > 0
        ? catalogDoc
        : await getJson("packs/packs_manifest.json").catch(() => null);
    const manifestPacks = Array.isArray(packsManifest?.packs) ? packsManifest.packs : [];
    const verifiedTier1 = manifestPacks
      .filter((p) => Number(p?.tier) <= 1 && p?.lang)
      .map((p) => String(p.lang));
    if (verifiedTier1.length > 0) {
      registerDynamicVerifiedTier1Codes(verifiedTier1);
    }
    const unified = {
      ...(catalogDoc || {}),
      packsManifest: packsManifest || null,
    };
    hydratedOfflinePacksCatalog = unified;
    return unified;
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

  async function loadAnnotationIndexReport() {
    const val = await getJson("data/annotation_index_report.json");
    if (val) hydratedAnnotationIndexReport = val;
    return val;
  }

  async function loadBlindCalibrationReport() {
    const val = await getJson("data/blind_calibration_report.json");
    if (val) hydratedBlindCalibrationReport = val;
    return val;
  }

  async function loadOnomasticonCatalog() {
    if (hydratedOnomasticonCatalog) return hydratedOnomasticonCatalog;
    let zstBytes = await loadBytes("data/onomasticon_3657.json.zst").catch(() => null);
    if (!zstBytes || !(zstBytes instanceof Uint8Array) || zstBytes.byteLength === 0) {
      zstBytes = await loadBytes("packs/onomasticon_3657.json.zst").catch(() => null);
    }
    if (!zstBytes || !(zstBytes instanceof Uint8Array) || zstBytes.byteLength === 0) {
      return null;
    }
    const wasmMod = await ensurePlayerWasmLoaded().catch(() => null);
    const rawBytes =
      wasmMod && wasmMod.status === STATUS.READY
        ? decodeZstdFrameInPlayerWasm(wasmMod, zstBytes, MAX_ONOMASTICON_BYTES)
        : decodeRfc8878RawZstdFrameJs(zstBytes, MAX_ONOMASTICON_BYTES);
    if (!rawBytes || rawBytes.byteLength === 0 || rawBytes.byteLength > MAX_ONOMASTICON_BYTES) {
      throw new Error("ONOMASTICON_ZSTD_CAP_EXCEEDED");
    }
    const parsed = JSON.parse(new TextDecoder("utf-8").decode(rawBytes));
    hydratedOnomasticonCatalog = parsed;
    return parsed;
  }

  return {
    loadPhilologyRosettaIndex,
    loadPericopesAndGlosses,
    loadDiachronicRegisterAudit,
    loadEditorialProfiles,
    loadEditorialProvenance,
    loadFieldWorkshopData,
    loadFieldWorkshopStpLexicon,
    loadMasterCensusSummary,
    loadOfflinePacksCatalog,
    loadArchiveFullEditions,
    loadAnnotationIndexReport,
    loadBlindCalibrationReport,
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

export async function loadNsmRealiaLexiconFromSource({
  createFetchSource,
  baseUrl = "",
  fetchImpl = globalThis.fetch,
  source = null,
} = {}) {
  const activeSource = source || createFetchSource({ baseUrl, fetchImpl });
  const getJson = activeSource.getJson || activeSource.readJson;
  const [pericopesDoc, rosettaDoc] = await Promise.all([
    Promise.resolve(getJson.call(activeSource, "data/pericopes_and_glosses.json")).catch(() => null),
    Promise.resolve(getJson.call(activeSource, "shards/philology_rosetta_index.json")).catch(() => null),
  ]);
  return projectNsmRealiaLexicon3NF(pericopesDoc || {}, rosettaDoc || {});
}
