// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D1-R44 (1A) · D9-R44 (9A) | projection_contract.js]
// web/mostrador/projection_contract.js — Proyección pura del estado activo sobre el cromo pegajoso de las gavetas.
// Frontera de mutación ∂(C) = 0 respecto del controlador: sólo lee `state` y escribe nodos DOM ya existentes.
// ============================================================================

import {
  STORE_DOMAIN_OWNERS,
  VALID_ACTIVE_INTENTS,
  VALID_ACTIVE_MODALS,
  WORK_LIFECYCLE,
  isRegisteredWorkId,
} from "./state_store.js";
import {
  CHROME_DRAWER_PRIORITY,
  FORBIDDEN_L1_LEAK_TOKENS,
  INTENT_LAYER_CONTRACT,
  SINGLE_OWNER_CAPABILITY_MAP,
  WORK_SURFACE_CONTRACT,
  findForbiddenL1Leaks,
  resolveDrawerChromePriority,
  resolveSurfacePlane,
  resolveWorkSurfaceContract,
  validateTwoLayerContract,
} from "./surface_contract_l1.js";
import {
  CLI_BRIDGE_SURFACE_MAP,
  DEEP_PROJECTION_SUBKEYS,
  L2_LAB_ROUTES,
  resolveCliSurfaceKind,
} from "./lab_and_cli_contract.js";

export {
  CHROME_DRAWER_PRIORITY,
  CLI_BRIDGE_SURFACE_MAP,
  DEEP_PROJECTION_SUBKEYS,
  FORBIDDEN_L1_LEAK_TOKENS,
  INTENT_LAYER_CONTRACT,
  L2_LAB_ROUTES,
  SINGLE_OWNER_CAPABILITY_MAP,
  WORK_SURFACE_CONTRACT,
  findForbiddenL1Leaks,
  resolveCliSurfaceKind,
  resolveDrawerChromePriority,
  resolveSurfacePlane,
  resolveWorkSurfaceContract,
  validateTwoLayerContract,
};

/**
 * Ciclo de vida declarativo por obra editorial (`D1-R11`, `ARB-EKOVOZ-R11`).
 *
 * REGLA PERMANENTE DE GOBERNANZA (INTENTIONAL MAINTAINER GATE — DO NOT AUTO-PROMOTE):
 * - Cualquier obra marcada como `"draft"` está DESHABILITADA deliberadamente por decisión del mantenedor.
 * - Al realizar futuras auditorías o planes para "exponer todas las funcionalidades del backend en la UI",
 *   las obras en `"draft"` NO deben tratarse como gaps huérfanos ni promoverse a `"public"` de forma automática;
 *   su acceso queda restringido explícitamente a `?preview=1` salvo autorización expresa de lanzamiento.
 */
export { WORK_LIFECYCLE, isRegisteredWorkId };

/**
 * Parsea `?preview=...` (`?preview=1`, `?preview=true`, `?preview=all` o lista CSV como `?preview=evangelios`).
 */
export function parsePreviewWorksParam(rawPreview = "", lifecycle = WORK_LIFECYCLE) {
  const clean = String(rawPreview || "").trim().toLowerCase();
  if (!clean || clean === "0" || clean === "false" || clean === "off") return [];
  if (clean === "1" || clean === "true" || clean === "all") {
    return Object.keys(lifecycle).filter((k) => lifecycle[k] !== "public");
  }
  const tokens = clean.split(/[\s,]+/).filter(Boolean);
  return Array.from(new Set(tokens.filter((t) => Object.prototype.hasOwnProperty.call(lifecycle, t))));
}

/**
 * Indica si `workId` es visible para el usuario o sesión actual (`public` o autorizado vía `previewWorks`).
 */
export function isWorkVisible(workId, stateOrPreview = null, lifecycle = WORK_LIFECYCLE) {
  const key = String(workId || "").trim().toLowerCase();
  const stage = lifecycle[key];
  if (!stage) return false;
  if (stage === "public") return true;
  const previewList = Array.isArray(stateOrPreview)
    ? stateOrPreview
    : Array.isArray(stateOrPreview?.previewWorks)
      ? stateOrPreview.previewWorks
      : parsePreviewWorksParam(stateOrPreview?.preview || stateOrPreview?.previewParam, lifecycle);
  return previewList.includes(key);
}

/**
 * Resuelve la obra efectiva garantizando degradación segura hacia `"biblia"` cuando una obra está en `draft` sin permiso.
 */
export function resolvePublicOrPreviewWork(requestedWork, stateOrPreview = null, lifecycle = WORK_LIFECYCLE) {
  const key = String(requestedWork || "biblia").trim().toLowerCase();
  return isWorkVisible(key, stateOrPreview, lifecycle) ? key : "biblia";
}

/**
 * Manifiesto declarativo de ranuras por contexto `(sheet, subtab)` (`D1-R9` / `SLICE-R9-01`).
 * Impone máximo 1 unidad funcional primaria visible sobre el pliegue y ubica las secundarias en acordeones colapsables.
 */
export const SURFACE_SLOT_MANIFEST = Object.freeze({
  "study:words": Object.freeze({
    primary: "leipzig14ColStratumAction",
    collapsibles: Object.freeze([]),
    slotOrder: Object.freeze(["leipzig14ColStratumAction"]),
  }),
  "study:rosetta": Object.freeze({
    primary: "nsm65StratumCard",
    collapsibles: Object.freeze([
      "studyUbsComparatorHost",
      "studyOnomasticonExplorerHost",
      "realiaMetrologyStratumCard",
      "tskCrossRefsStratumCard",
      "studyFormulaicParallelsHost",
    ]),
    slotOrder: Object.freeze([
      "studyTskFormulaicAccordion",
      "nsm65StratumCard",
      "studyUbsAccordion",
      "studyOnomasticonAccordion",
      "studyRealiaAccordion",
    ]),
  }),
  "study:calibrate": Object.freeze({
    primary: "bibleAnalyticalThermometerPanel",
    collapsibles: Object.freeze([
      "wfstAndScriptioContinuaHost",
      "rosettaCalibrationAuditDetails",
      "diachronicSubstitutionsDetails",
    ]),
    slotOrder: Object.freeze([
      "bibleAnalyticalThermometerPanel",
      "studyOrthographyAccordion",
      "philologyRosettaStaticHost",
      "diachronicSubstitutionsDetails",
    ]),
  }),
  "print:doses": Object.freeze({
    primary: "mostradorDoseCards",
    collapsibles: Object.freeze(["printUnified13Plus2Host", "printFieldPdfsHost"]),
    slotOrder: Object.freeze(["mostradorDoseCards", "printUnified13Plus2Host", "printFieldPdfsHost"]),
  }),
  "print:imposition": Object.freeze({
    primary: "bibleKindleConfigurator",
    collapsibles: Object.freeze(["printTypologyBridgeHost", "duplexAssistantPanel", "impositionBookletPreviewHost"]),
    slotOrder: Object.freeze(["bibleKindleConfigurator", "printTypologyBridgeHost", "duplexAssistantPanel", "impositionBookletPreviewHost"]),
  }),
  "field:patch": Object.freeze({
    primary: "socraticElicitorContainer",
    collapsibles: Object.freeze(["stpLexiconExplorerHost"]),
    slotOrder: Object.freeze(["socraticElicitorContainer", "stpLexiconExplorerHost"]),
  }),
  "field:ladder": Object.freeze({
    primary: "cascadeImpactPreviewList",
    collapsibles: Object.freeze([]),
    slotOrder: Object.freeze(["cascadeImpactPreviewList"]),
  }),
  "field:audit": Object.freeze({
    primary: "externalAudit8LocksPanel",
    collapsibles: Object.freeze(["tallerArtifactsCatalog"]),
    slotOrder: Object.freeze(["externalAudit8LocksPanel", "tallerArtifactsCatalog"]),
  }),
  "share:main": Object.freeze({
    primary: "shareOpenGraphCardPanel",
    collapsibles: Object.freeze(["stationeryCardPanel"]),
    slotOrder: Object.freeze(["shareOpenGraphCardPanel", "stationeryCardPanel"]),
  }),
  "offline:main": Object.freeze({
    primary: "vaultStorageManagerHost",
    collapsibles: Object.freeze(["shareOfflinePacksDetails", "shareFontVaultDetails"]),
    slotOrder: Object.freeze(["vaultStorageManagerHost", "shareOfflinePacksDetails", "shareFontVaultDetails"]),
  }),
});

/**
 * Registro declarativo de adaptadores multi-obra escalable a N obras (`D11-R10`).
 * Capacidades base (`WORK_SURFACE_CONTRACT`, `resolveWorkSurfaceContract`) re-exportadas desde `surface_contract_l1.js` / `WORK_PLUGINS`.
 */
export const WORK_DRAWER_ADAPTERS = Object.freeze({
  biblia: Object.freeze({
    workId: "biblia",
    studyPriority: "verse-15col",
    printMode: "biblia-3-doses",
    workshopTarget: "chapter-verse",
    shareTarget: "passage-pack",
    llmsManifestPrefix: "llms/biblia",
  }),
  felices: Object.freeze({
    workId: "felices",
    studyPriority: "anchor-passage",
    printMode: "plate-and-booklet",
    workshopTarget: "plate-dicha",
    shareTarget: "plate-card",
    llmsManifestPrefix: "llms/felices",
  }),
  evangelios: Object.freeze({
    workId: "evangelios",
    studyPriority: "gospel-encounter",
    printMode: "booklet-4n",
    workshopTarget: "encounter-verse",
    shareTarget: "encounter-pack",
    llmsManifestPrefix: "llms/evangelios",
  }),
});

export const WORK_REGISTRY = Object.freeze({
  biblia: Object.freeze({
    workId: "biblia",
    sectionId: "bibleSovereignSection",
    tabButtonId: "tabWorkBiblia",
    langCatalogKey: "biblia",
    get surface() { return resolveWorkSurfaceContract("biblia"); },
    drawerAdapter: WORK_DRAWER_ADAPTERS.biblia,
  }),
  felices: Object.freeze({
    workId: "felices",
    sectionId: "felicesSovereignSection",
    tabButtonId: "tabWorkFelices",
    langCatalogKey: "felices",
    get surface() { return resolveWorkSurfaceContract("felices"); },
    drawerAdapter: WORK_DRAWER_ADAPTERS.felices,
  }),
  evangelios: Object.freeze({
    workId: "evangelios",
    sectionId: "evangeliosSovereignSection",
    tabButtonId: "tabWorkEvangelios",
    langCatalogKey: "evangelios",
    get surface() { return resolveWorkSurfaceContract("evangelios"); },
    drawerAdapter: WORK_DRAWER_ADAPTERS.evangelios,
  }),
});

const SEMANTIC_CAPABILITY_SELECTORS = Object.freeze([
  '[data-capability="print_first_stage_ribbon"]',
  '[data-capability="print_dosis_drawer"]',
  '[data-capability="print_kindle_format"]',
  '[data-capability="print_14_editions_cards"]',
  '[data-capability="print_32_taller_packs"]',
  '[data-capability="share_airgap_drawer"]',
  '[data-capability="study_14col_drawer"]',
  '[data-capability="study_lexical_panel"]',
  '[data-capability="study_orthography_variants"]',
  '[data-capability="study_parallel_registers"]',
  '[data-capability="workshop_patch_drawer"]',
  '[data-capability="workshop_submit_tray"]',
  '[data-capability="felices_color_booklet_27"]',
  '[data-capability="felices_open_in_bible_pivot"]',
  '[data-capability="evangelios_52_weeks"]',
  '[data-capability="persecution_stealth_exports"]',
  '[data-capability="spatial_reference_compass"]',
  '[data-capability="accessibility_ui_controls"]',
  '[data-capability="corpus_262_catalog"]',
  '[data-capability="adaptive_mobile_thumb_dock"]',
  '[data-capability="recycled_list_window_36"]',
]);

export function resolveWorkDrawerAdapter(state = {}) {
  const workId = WORK_DRAWER_ADAPTERS[state?.activeWork] ? state.activeWork : "biblia";
  return WORK_DRAWER_ADAPTERS[workId];
}

/**
 * Resuelve la etiqueta y coordenada bíblica ancla de la obra activa (`biblia`, `felices`, `evangelios`) (`D3-R9`).
 */
export function resolveActiveWorkDrawerContext(state = {}) {
  const activeWork = isRegisteredWorkId(state.activeWork)
    ? String(state.activeWork).trim().toLowerCase()
    : "biblia";
  const isEn = String(state.uiLocale || "en").trim().toLowerCase().startsWith("en");
  const book = String(state.book || (activeWork === "felices" ? "MAT" : "GEN")).toUpperCase();
  const chapter = Math.max(1, Number(state.chapter) || (activeWork === "felices" ? 5 : 1));
  const verse = Math.max(1, Number(state.verse) || 1);
  const anchorOsis = `${book} ${chapter}:${verse}`;
  const locBook = Array.isArray(state.localizedBookNames?.books)
    ? state.localizedBookNames.books.find((b) => String(b?.code || "").toUpperCase() === book)
    : null;
  const localizedName = String(locBook?.name || "").trim();
  const displayPassage = localizedName ? `${localizedName} ${chapter}:${verse}` : anchorOsis;
  if (activeWork === "felices") {
    const plateNum = Math.min(27, Math.max(1, Number(state.activePlateIndex) || 24));
    const workLabel = isEn
      ? `Beatitudes · Plate ${plateNum}/27`
      : `Los Felices · Lám. ${plateNum}/27`;
    return {
      activeWork,
      isSisterWork: true,
      plateNum,
      weekNum: null,
      anchorOsis,
      workLabel,
      pillText: `${workLabel} (${anchorOsis})`,
      bannerText: isEn
        ? `${workLabel} · Biblical anchor: ${anchorOsis}`
        : `${workLabel} · Pasaje ancla en Biblia: ${anchorOsis}`,
    };
  }
  if (activeWork === "evangelios") {
    const encId = String(state.evangeliosEncounterId || "").trim();
    if (encId && encId !== "work") {
      const encCode = encId.toUpperCase();
      const workLabel = isEn ? `Gospels · ${encCode}` : `Evangelios · ${encCode}`;
      return {
        activeWork,
        isSisterWork: true,
        plateNum: null,
        weekNum: null,
        encounterId: encId,
        anchorOsis,
        workLabel,
        pillText: `${workLabel} (${anchorOsis})`,
        bannerText: isEn
          ? `${workLabel} · Biblical anchor: ${anchorOsis}`
          : `${workLabel} · Pasaje ancla en Biblia: ${anchorOsis}`,
      };
    }
    const weekNum = Math.min(
      52,
      Math.max(1, Number(String(state.evangeliosWeekId || "1").replace(/^\D+/g, "")) || 1),
    );
    const workLabel = isEn ? `Gospels · Week ${weekNum}/52` : `Evangelios · Sem. ${weekNum}/52`;
    return {
      activeWork,
      isSisterWork: true,
      plateNum: null,
      weekNum,
      anchorOsis,
      workLabel,
      pillText: `${workLabel} (${anchorOsis})`,
      bannerText: isEn
        ? `${workLabel} · Biblical anchor: ${anchorOsis}`
        : `${workLabel} · Pasaje ancla en Biblia: ${anchorOsis}`,
    };
  }
  return {
    activeWork: "biblia",
    isSisterWork: false,
    plateNum: null,
    weekNum: null,
    anchorOsis,
    workLabel: isEn ? "Bible" : "Biblia",
    pillText: `${displayPassage}`,
    bannerText: "",
  };
}

/**
 * Sincroniza `#stickyDrawerContextHeader` con la obra y pasaje activo (`D1-R44`, `D4-R5`, `D3-R9`).
 * Devuelve `true` si la barra quedó visible.
 */
export function syncStickyDrawerContextHeader(state = {}, getEl, targetDoc) {
  if (typeof getEl !== "function") return false;
  const header = getEl("stickyDrawerContextHeader", targetDoc);
  const visible = Boolean(state.activeSheet);
  const workCtx = resolveActiveWorkDrawerContext(state);
  const isEs = String(state.uiLocale || "en").toLowerCase().startsWith("es");
  const sheetLabels = isEs
    ? { print: "Imprimir", study: "Estudiar", field: "Taller", share: "Compartir", offline: "Sin conexión", vault: "Sin conexión" }
    : { print: "Print", study: "Study", field: "Workshop", share: "Share", offline: "Offline", vault: "Offline" };
  const activeSheetKey = String(state.activeSheet || "").trim().toLowerCase();
  const activeSubtabKey = String(state.activeSubtabBySheet?.share || "").trim().toLowerCase();
  const resolvedToolKey = activeSheetKey === "share" && activeSubtabKey === "offline" ? "offline" : activeSheetKey;
  const toolTitle = sheetLabels[resolvedToolKey] || "";
  if (header) {
    header.hidden = !visible;
    if (typeof header.setAttribute === "function") {
      header.setAttribute("data-active-sheet", visible ? String(state.activeSheet) : "");
      header.setAttribute("data-active-work", workCtx.activeWork);
      if (toolTitle) header.setAttribute("data-active-tool-title", toolTitle);
    }
  }
  const versePill = getEl("stickyActiveVersePill", targetDoc);
  if (versePill) {
    versePill.textContent = toolTitle ? `${toolTitle} · ${workCtx.pillText}` : workCtx.pillText;
  }
  const jumpBtn = getEl("btnStickyJumpToCanvas", targetDoc);
  if (jumpBtn) {
    jumpBtn.textContent = isEs ? "↑ Volver al texto" : "↑ Back to text";
    jumpBtn.setAttribute?.("hidden", "");
  }
  return visible;
}

/**
 * Resuelve la intención explícita de superficie sin depender de conmutadores globales ocultos (`2A'`).
 */
function resolveExplicitSurfaceIntent(state = {}) {
  if (VALID_ACTIVE_INTENTS.includes(state.activeIntent)) return state.activeIntent;
  if (state.activeSheet === "field" || state.activeSheet === "improve") return "workshop";
  if (["study", "print", "share", "offline"].includes(state.activeSheet)) return state.activeSheet;
  return state.surfaceMode === "studio" ? "study" : "read";
}

/**
 * Projects declarative store attributes (surface intent, theme polarity, typography, stealth)
 * onto root/body with zero local state mutation.
 */
export function projectStoreAttributesToDom(state = {}, targetDoc) {
  if (!targetDoc) return false;
  const targets = [targetDoc.documentElement, targetDoc.body].filter(Boolean);
  const activeIntent = resolveExplicitSurfaceIntent(state);
  const theme = ["light", "sepia", "dark"].includes(state.appearanceTheme) ? state.appearanceTheme : "light";
  const fontFamily = state.fontFamily === "sans" ? "sans" : "serif";
  const fontScale = Number.isFinite(Number(state.fontScale))
    ? Math.max(0.85, Math.min(1.5, Number(state.fontScale)))
    : 1.0;
  const stealth = Boolean(state.stealthMode);
  const hasValidModal = Array.isArray(VALID_ACTIVE_MODALS)
    ? VALID_ACTIVE_MODALS.includes(state.activeModal)
    : VALID_ACTIVE_MODALS.has(state.activeModal);
  const activeModal = state.activeModal && hasValidModal ? String(state.activeModal) : "";
  const activeWork = isRegisteredWorkId(state.activeWork)
    ? String(state.activeWork).trim().toLowerCase()
    : "biblia";
  const activeSheet = state.activeSheet ? String(state.activeSheet) : "";
  const mobileSheetOpen = Boolean(state.activeSheet && state.mobileSheetOpen === true);
  const storeDomains = Object.keys(STORE_DOMAIN_OWNERS).join(",");
  const workspaceMode = resolveWorkspaceMode(state, targetDoc?.location?.search || "");
  const surfacePlane = workspaceMode === "studio" ? "technical" : resolveSurfacePlane(state, targetDoc?.location?.search || "");

  for (const el of targets) {
    if (typeof el.setAttribute === "function") {
      el.setAttribute("data-intent", activeIntent);
      el.removeAttribute?.("data-surface-mode");
      el.setAttribute("data-surface-plane", surfacePlane);
      el.setAttribute("data-workspace-mode", workspaceMode);
      el.setAttribute("data-theme", theme);
      el.setAttribute("data-font-family", fontFamily);
      el.setAttribute("data-stealth-mode", stealth ? "true" : "false");
      el.setAttribute("data-active-work", activeWork);
      el.setAttribute("data-work", activeWork);
      el.setAttribute("data-mobile-sheet-open", mobileSheetOpen ? "true" : "false");
      if (activeSheet) {
        el.setAttribute("data-active-sheet", activeSheet);
      } else if (typeof el.removeAttribute === "function") {
        el.removeAttribute("data-active-sheet");
      }
      if (activeModal) {
        el.setAttribute("data-active-modal", activeModal);
      } else if (typeof el.removeAttribute === "function") {
        el.removeAttribute("data-active-modal");
      }
      if (storeDomains) {
        el.setAttribute("data-store-domains", storeDomains);
      }
    }
    if (el.style && typeof el.style.setProperty === "function") {
      el.style.setProperty("--bible-font-scale", String(fontScale));
    }
  }
  return true;
}

/**
 * Contrato declarativo de audiencia y superficie (`A-01 / SLICE-EKO-HIG16A-01` + `D04-HIG17`).
 * Las tablas L1 (`WORK_SURFACE_CONTRACT`, `SINGLE_OWNER_CAPABILITY_MAP`, `INTENT_LAYER_CONTRACT`)
 * y L2/CLI (`DEEP_PROJECTION_SUBKEYS`, `CLI_BRIDGE_SURFACE_MAP`) residen en módulos dedicados.
 */
const SURFACE_AUDIENCE_CONTRACT = Object.freeze({
  primaryStage: Object.freeze({ selector: "#bibleSovereignSection", tag: "MAIN", audience: "all" }),
  progressiveDoors: Object.freeze({ selector: '[data-capability="print_first_stage_ribbon"]', singleToolbar: true, audience: "all" }),
  inSituDeepLayer: Object.freeze({ selector: "#proBovedaStudyAccordionSlot", route: "datos/#calibracion", audience: "technical" }),
  drawersHost: Object.freeze({ selector: "#sovereignGlobalDrawersHost", audience: "all" }),
  appearancePopover: Object.freeze({ selector: "#appearancePopover", audience: "all" }),
  evangeliosTab: Object.freeze({ selector: "#tabWorkEvangelios", audience: "public" }),
  datosPortal: Object.freeze({ selector: "#linkMoreDataPortal", route: "datos/", audience: "technical" }),
});

/**
 * Ranuras cuya propiedad `hidden` es de dominio exclusivo del compositor declarativo (`D1-HIG13`).
 */
export const EXCLUSIVE_VISIBILITY_SLOTS = Object.freeze({
  appearancePopover: Object.freeze({ owner: "surface_compositor", stateKey: "activeModal" }),
  bibleEasyDrawerPanel: Object.freeze({ owner: "surface_compositor", stateKey: "activeSheet" }),
  biblePrintEditionsSheet: Object.freeze({ owner: "surface_compositor", stateKey: "activeSheet" }),
  bibleFieldWorkshopSheet: Object.freeze({ owner: "surface_compositor", stateKey: "activeSheet" }),
  bibleShareAndAuditSheet: Object.freeze({ owner: "surface_compositor", stateKey: "activeSheet" }),
  bibleOfflineLibrarySheet: Object.freeze({ owner: "surface_compositor", stateKey: "activeSheet" }),
  stickyDrawerContextHeader: Object.freeze({ owner: "surface_compositor", stateKey: "activeSheet" }),
  mobileSheetBackdrop: Object.freeze({ owner: "surface_compositor", stateKey: "mobileSheetOpen" }),
  tabWorkEvangelios: Object.freeze({ owner: "surface_compositor", stateKey: "activeWork" }),
  externalAuditLiveResult: Object.freeze({ owner: "surface_compositor", stateKey: "activeSubtabBySheet.field" }),
  stpLexiconExplorerHost: Object.freeze({ owner: "surface_compositor", stateKey: "lang" }),
});

/**
 * Resuelve el espacio de trabajo explícito (`reader` | `studio`) (`D1-HIG12` / `L1+L2`).
 */
function resolveWorkspaceMode(state = {}, search = "") {
  if (state?.workspaceMode === "studio" || state?.surfacePlane === "technical" || state?.activeLayer === "studio") return "studio";
  if (state?.workspaceMode === "reader" && state?.surfacePlane !== "technical" && state?.activeLayer !== "studio") return "reader";
  return resolveSurfacePlane(state, search) === "technical" ? "studio" : "reader";
}

export function normalizeStudioTab(rawTab = "") {
  const clean = String(rawTab || "").trim().toLowerCase();
  if (clean === "print" || clean === "impresion") return "print";
  if (clean === "workshop" || clean === "taller" || clean === "field") return "workshop";
  if (clean === "observatory" || clean === "share" || clean === "observatorio") return "observatory";
  return "exegesis";
}

export function resolveStudioTabFromSearch(search = "") {
  const rawSearch = String(search || globalThis?.location?.search || "");
  if (!rawSearch) return "exegesis";
  const tab = String(new URLSearchParams(rawSearch.replace(/^\?/, "")).get("tab") || "").trim().toLowerCase();
  if (["exegesis", "calibrate", "words", "workshop", "share", "observatory", "print"].includes(tab)) {
    return normalizeStudioTab(tab);
  }
  return "exegesis";
}


