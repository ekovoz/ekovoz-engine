// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D04-HIG17 | surface_contract_l1.js]
// Contrato estricto de Capa 1 (L1 `/` — Lector universal sin fuga técnica Rust/CLI).
// Deriva puertas de obra directamente del registro único `WORK_PLUGINS`.
// ============================================================================

import { resolvePluginSurfaceContract } from "./work_plugins.js";

/**
 * Tokens técnicos de Capa 2 (`/datos/`) / Rust / CLI vetados en el DOM de L1 (`/`).
 */
export const FORBIDDEN_L1_LEAK_TOKENS = Object.freeze([
  "raw_preview",
  "core_surface_score",
  "fountain_lt_probe_packets",
  "MACULA:",
  "concepticon",
  "ATTRIBUTION.md",
  "ubsicap",
  "chrF++",
  "Zstd -54%",
  "Juan Simplex",
  "screen-to-camera",
  "optical_qr_rx",
  "braille_nemeth_b70",
  "13 web + 2 campo",
  "Tipología 12×16",
  "Berna 15.3",
]);

/**
 * Detecta fugas de vocabulario técnico L2/CLI dentro de texto HTML o fuente L1.
 */
export function findForbiddenL1Leaks(sourceText = "", forbiddenTokens = FORBIDDEN_L1_LEAK_TOKENS) {
  const raw = String(sourceText || "");
  if (!raw) return [];
  const lower = raw.toLowerCase();
  const hits = [];
  for (const token of forbiddenTokens) {
    if (lower.includes(String(token).toLowerCase())) {
      hits.push(token);
    }
  }
  return hits;
}

/**
 * Resuelve capacidades L1 permitidas para una obra delegando al registro único `WORK_PLUGINS` sin ciclo TDZ.
 */
export const WORK_SURFACE_CONTRACT = Object.freeze({
  get biblia() { return resolvePluginSurfaceContract("biblia"); },
  get felices() { return resolvePluginSurfaceContract("felices"); },
  get evangelios() { return resolvePluginSurfaceContract("evangelios"); },
});

/**
 * Resuelve capacidades L1 permitidas para una obra sin duplicar definiciones.
 */
export function resolveWorkSurfaceContract(workId = "biblia") {
  return resolvePluginSurfaceContract(workId);
}

/**
 * Contrato de revelación en 2 Capas para L1 (`maxProdDetails = 18`).
 */
export const INTENT_LAYER_CONTRACT = Object.freeze({
  maxProdDetails: 18,
  requireInteractiveFlow: true,
  intents: Object.freeze({
    read: Object.freeze({ primaryOwner: "bibleVerseViewport", inspectorDrawer: null, singlePrimaryCta: true }),
    study: Object.freeze({ primaryOwner: "bibleEasyDrawerPanel", inspectorDrawer: "studyDeepCorpusMetricsDetails", singlePrimaryCta: true }),
    print: Object.freeze({ primaryOwner: "biblePrintEditionsSheet", inspectorDrawer: "printEditorialPreviewsDetails", singlePrimaryCta: true }),
    workshop: Object.freeze({ primaryOwner: "bibleFieldWorkshopSheet", inspectorDrawer: "tallerCc0DownloadsDetails", singlePrimaryCta: true }),
    share: Object.freeze({ primaryOwner: "bibleShareAndAuditSheet", inspectorDrawer: null, singlePrimaryCta: true }),
    offline: Object.freeze({ primaryOwner: "bibleOfflineLibrarySheet", inspectorDrawer: "offlinePacksCatalogPanel", singlePrimaryCta: true }),
  }),
});

export function validateTwoLayerContract(detailsCount = 0, contract = INTENT_LAYER_CONTRACT) {
  const maxAllowed = Number(contract?.maxProdDetails) || 18;
  const count = Number(detailsCount) || 0;
  return { valid: count <= maxAllowed, detailsCount: count, maxProdDetails: maxAllowed };
}

/**
 * Dueño único por capacidad en L1 (cromo simplificado + hojas por intención).
 */
export const SINGLE_OWNER_CAPABILITY_MAP = Object.freeze({
  appLocale: Object.freeze({ owner: "#languagePickerDialog", storeKey: "uiLocale", plane: "editorial" }),
  corpusLang: Object.freeze({ owner: "#languagePickerDialog", storeKey: "lang", plane: "editorial" }),
  register: Object.freeze({ owner: "#languagePickerDialog", storeKey: "register", plane: "editorial" }),
  paperFormat: Object.freeze({ owner: "#kindlePaperFormatSelector", storeKey: "paperFormat", plane: "editorial" }),
  editions16: Object.freeze({ owner: "#printUnified13Plus2Host", storeKey: "edition", plane: "editorial" }),
  typology12x16: Object.freeze({ owner: "#printUnified13Plus2Host", storeKey: "activeTypologyId", plane: "editorial" }),
  studySheetPrimary: Object.freeze({ owner: "#bibleEasyDrawer", storeKey: "activeSheet", plane: "editorial" }),
  printSheetPrimary: Object.freeze({ owner: "#btnOpenPrintEditionsSheet", storeKey: "activeSheet", plane: "editorial" }),
  offlineSheetPrimary: Object.freeze({ owner: "#btnOpenOfflineLibrarySheet", storeKey: "activeSheet", plane: "editorial" }),
  shareSheetPrimary: Object.freeze({ owner: "#btnOpenShareAndAuditSheet", storeKey: "activeSheet", plane: "editorial" }),
  workshopSheetSecondary: Object.freeze({ owner: "#btnOpenFieldWorkshopSheet", storeKey: "activeSheet", plane: "editorial" }),
});

/**
 * Prioridad visual de gavetas en L1 (`primary` / `secondary`).
 */
export const CHROME_DRAWER_PRIORITY = Object.freeze({
  print: "primary",
  study: "primary",
  offline: "primary",
  share: "primary",
  field: "secondary",
});

export function resolveDrawerChromePriority(sheetKey = "") {
  const clean = String(sheetKey || "").trim().toLowerCase();
  return CHROME_DRAWER_PRIORITY[clean] || "primary";
}

/**
 * Resuelve si la URL/estado solicita L1 (`editorial`) o transición PutGet hacia `/datos/` (`technical`).
 */
export function resolveSurfacePlane(state = {}, search = "") {
  if (state?.surfacePlane === "technical" || state?.workspaceMode === "studio" || state?.activeLayer === "studio") {
    return "technical";
  }
  if (state?.surfacePlane === "editorial") return "editorial";
  const rawSearch = String(search || state?.search || globalThis?.location?.search || "");
  if (rawSearch) {
    const params = new URLSearchParams(rawSearch.replace(/^\?/, ""));
    const layer = String(params.get("layer") || "").trim().toLowerCase();
    if (layer === "studio" || layer === "study" || layer === "workshop" || params.get("mode") === "studio") {
      return "technical";
    }
  }
  return "editorial";
}
