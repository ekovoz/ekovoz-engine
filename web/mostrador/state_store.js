import { resolveWorkSurfaceContract, resolveSurfacePlane } from "./boot.js";
import { acquireInertRegion, releaseAllTrackedRegions } from "./surface_contracts.js";

// --- [state_store.js] ---
// ============================================================================
// web/mostrador/state_store.js — Single Declarative EkovozStore + OwnershipRegistry
// + Glitch-Free Object.is Batching + Native <dialog> Controller (D2-V3UX / SLICE-05)
// Pure browser ES module: zero Node fs imports, zero external runtime dependencies.
// ============================================================================

const STORE_DOMAIN_OWNERS = Object.freeze({
  book: "navigation",
  chapter: "navigation",
  verse: "navigation",
  lang: "navigation",
  corpusLang: "navigation",
  register: "navigation",
  rollMode: "navigation",
  orthographyProfile: "navigation",
  oralPorticoActive: "navigation",
  countryIso2: "navigation",
  regionCode: "navigation",
  bridgeLang: "navigation",
  uiLocale: "locale",
  activeWork: "work",
  previewWorks: "work",
  activePlateIndex: "work",
  activeDichaIndex: "work",
  evangeliosWeekId: "work",
  evangeliosQuarter: "work",
  activeSheet: "sheet",
  activeSubtabBySheet: "sheet",
  activeCorpusTab: "sheet",
  mobileSheetOpen: "sheet",
  activeModal: "modal",
  activeIntent: "surface",
  intentSeq: "sheet",
  surfaceMode: "surface",
  surfacePlane: "surface",
  workspaceMode: "surface",
  appearanceTheme: "appearance",
  fontFamily: "appearance",
  fontScale: "appearance",
  stealthMode: "stealth",
  activeDose: "print",
  edition: "print",
  paperFormat: "print",
  columns: "print",
  fontSizePt: "print",
  duplex: "print",
  orientation: "print",
  sheets: "print",
  printConfig: "print",
  activeBranchId: "print",
  activeTypologyId: "print",
  activeStrongId: "study",
  workshopDraftByKey: "workshop",
});

export const VALID_ACTIVE_INTENTS = Object.freeze([
  "read",
  "study",
  "print",
  "share",
  "offline",
  "workshop",
]);

/**
 * Canónica de intenciones con dueño único por hoja (`read` | `print` | `study` | `share` | `offline` | `workshop`).
 */
const PRIMARY_INTENT_GROUPS = Object.freeze({
  read: "read",
  print: "print",
  share: "share",
  offline: "offline",
  study: "study",
  workshop: "workshop",
});

export function resolvePrimaryIntentGroup(rawIntent = "read") {
  const clean = normalizeIntentId(rawIntent);
  return PRIMARY_INTENT_GROUPS[clean] || "read";
}

export const VALID_ACTIVE_MODALS = Object.freeze([
  null,
  "compass",
  "preview",
  "plate",
  "appearance",
  "authenticity",
  "spotlight",
  "support",
]);

export const DEFAULT_SUBTABS_BY_SHEET = Object.freeze({
  study: "words",
  print: "doses",
  field: "patch",
  share: "card",
});

const DEFAULT_PRINT_CONFIG = Object.freeze({
  edition: "02_2col_pastoral",
  paperFormat: "a4",
  orientation: "portrait",
  columns: 2,
  fontSizePt: 9.5,
  duplex: true,
  foliationMode: "saddle_stitch",
  activeBranchId: null,
  activeTypologyId: null,
});

/**
 * Single-writer-per-domain registry preventing cross-module state fights.
 */
export function createOwnershipRegistry(ownerMap = STORE_DOMAIN_OWNERS) {
  const owners = { ...ownerMap };
  return Object.freeze({
    ownerOf(key) {
      return owners[key] || null;
    },
    assertCanWrite(key, domain = "*") {
      if (!domain || domain === "*") return true;
      const expected = owners[key];
      if (expected && expected !== domain) {
        throw new TypeError(
          `[OwnershipRegistry] Domain "${domain}" cannot mutate "${key}" owned by "${expected}"`,
        );
      }
      return true;
    },
    ownersSnapshot() {
      return { ...owners };
    },
  });
}

/**
 * Glitch-free reactive store using Object.is equality and synchronous batch() coalescing.
 */
export function createEkovozStore(initialState = {}, options = {}) {
  const registry = options.registry || createOwnershipRegistry(options.ownerMap);
  const listeners = new Set();
  const state =
    options.backingState && typeof options.backingState === "object"
      ? options.backingState
      : {};

  const defaults = {
    activeWork: "biblia",
    previewWorks: [],
    activeModal: null,
    activeSheet: null,
    activeSubtabBySheet: DEFAULT_SUBTABS_BY_SHEET,
    activeCorpusTab: "bibles",
    mobileSheetOpen: false,
    intentSeq: 0,
    activeIntent: "read",
    surfaceMode: "reader",
    surfacePlane: "editorial",
    workspaceMode: "reader",
    appearanceTheme: "light",
    fontFamily: "serif",
    fontScale: 1.0,
    stealthMode: false,
    paperFormat: "a4",
    printConfig: DEFAULT_PRINT_CONFIG,
    activeBranchId: null,
    activeTypologyId: null,
    workshopDraftByKey: {},
    corpusLang: initialState.lang || state.lang || "es",
    uiLocale: initialState.uiLocale || state.uiLocale || "en",
    verifiedOverlaysByOsis: null,
    overlayRevision: 0,
    lastWorkshopSubmitMessage: "",
    lastProsodyAlignment: null,
    sessionApprovedVerses: [],
    i18nDict: null,
  };
  for (const [k, v] of Object.entries(defaults)) {
    if (state[k] === undefined) state[k] = v;
  }
  if (initialState && typeof initialState === "object") {
    for (const [k, v] of Object.entries(initialState)) {
      if (v !== undefined) state[k] = v;
    }
  }

  let batchDepth = 0;
  let pendingBaseline = null;

  function emitDelta(before, after) {
    const changedKeys = [];
    for (const key of Object.keys(after)) {
      if (!Object.is(before[key], after[key])) {
        changedKeys.push(key);
      }
    }
    if (changedKeys.length === 0) return false;
    const snapshot = { ...after };
    for (const listener of Array.from(listeners)) {
      listener(snapshot, changedKeys);
    }
    return true;
  }

  function setState(patch = {}, domain = "*") {
    if (!patch || typeof patch !== "object") return false;
    for (const key of Object.keys(patch)) {
      registry.assertCanWrite(key, domain);
    }
    const before = batchDepth > 0 ? null : { ...state };
    let mutatedAny = false;
    for (const [key, nextVal] of Object.entries(patch)) {
      if (!Object.is(state[key], nextVal)) {
        state[key] = nextVal;
        if (key === "lang" && !("corpusLang" in patch)) {
          state.corpusLang = nextVal;
        }
        mutatedAny = true;
      }
    }
    if (!mutatedAny) return false;
    if (batchDepth > 0) return true;
    return emitDelta(before, state);
  }

  function batch(fn) {
    if (typeof fn !== "function") return undefined;
    if (batchDepth === 0) {
      pendingBaseline = { ...state };
    }
    batchDepth += 1;
    try {
      return fn({ setState, getState });
    } finally {
      batchDepth -= 1;
      if (batchDepth === 0) {
        const baseline = pendingBaseline || {};
        pendingBaseline = null;
        emitDelta(baseline, state);
      }
    }
  }

  function getState() {
    return { ...state };
  }

  function subscribe(listener) {
    if (typeof listener !== "function") return () => { };
    listeners.add(listener);
    return () => listeners.delete(listener);
  }

  return {
    registry,
    getState,
    setState,
    batch,
    subscribe,
  };
}

/**
 * Native <dialog> controller: showModal()/close(), backdrop rect dismiss,
 * Escape cancel, and #opener focus-restore without style.display hacks.
 */
export function createNativeDialogController(
  dialogEl,
  {
    modalId = "compass",
    openerFallback = null,
    targetDoc = typeof document !== "undefined" ? document : null,
    store = null,
    onOpen = null,
    onClose = null,
  } = {},
) {
  let storedOpener = null;

  const isCurrentlyOpen = () => Boolean(dialogEl?.open);

  const ensureClosedAttributes = () => {
    if (!dialogEl) return;
    dialogEl.open = false;
    dialogEl.removeAttribute?.("open");
    if (dialogEl.style && dialogEl.style.display === "none") {
      dialogEl.style.display = "";
    }
  };

  const open = (explicitOpener = null) => {
    if (!dialogEl) return false;
    storedOpener = explicitOpener || targetDoc?.activeElement || openerFallback || null;
    if (dialogEl.hidden) dialogEl.hidden = false;
    if (dialogEl.style && dialogEl.style.display === "none") {
      dialogEl.style.display = "";
    }
    if (typeof dialogEl.showModal === "function") {
      try {
        if (!dialogEl.open) dialogEl.showModal();
      } catch {
        dialogEl.open = true;
        dialogEl.setAttribute?.("open", "");
      }
    } else {
      dialogEl.open = true;
      dialogEl.setAttribute?.("open", "");
    }
    store?.setState?.({ activeModal: modalId }, "modal");
    onOpen?.();
    return true;
  };

  const restoreOpenerFocus = () => {
    if (storedOpener && typeof storedOpener.focus === "function") {
      try {
        storedOpener.focus();
      } catch {
        // Safe no-op in virtual DOM mocks
      }
    }
    storedOpener = null;
  };

  const close = () => {
    if (!dialogEl) return false;
    if (typeof dialogEl.close === "function") {
      try {
        if (dialogEl.open) dialogEl.close();
      } catch {
        dialogEl.open = false;
      }
    }
    ensureClosedAttributes();
    store?.setState?.({ activeModal: null }, "modal");
    restoreOpenerFocus();
    onClose?.();
    return false;
  };

  ensureClosedAttributes();

  if (dialogEl && typeof dialogEl.addEventListener === "function" && !dialogEl._nativeDialogBound) {
    dialogEl._nativeDialogBound = true;
    dialogEl.addEventListener("cancel", (e) => {
      e?.preventDefault?.();
      close();
    });
    dialogEl.addEventListener("click", (e) => {
      if (e?.target !== dialogEl) return;
      if (typeof dialogEl.getBoundingClientRect === "function" && typeof e.clientX === "number" && typeof e.clientY === "number") {
        const rect = dialogEl.getBoundingClientRect();
        const inside =
          rect &&
          rect.width > 0 &&
          rect.height > 0 &&
          e.clientY >= rect.top &&
          e.clientY <= rect.top + rect.height &&
          e.clientX >= rect.left &&
          e.clientX <= rect.left + rect.width;
        if (inside) return;
      }
      close();
    });
  }

  return {
    open,
    close,
    isOpen: isCurrentlyOpen,
    getOpener: () => storedOpener,
  };
}

/**
 * Pure glitch-free domain actions for sheet, work, and surface mode transitions (D1-R4 / SLICE-R4-01).
 */
function normalizeSheetId(rawSheetName) {
  if (!rawSheetName) return null;
  const clean = String(rawSheetName).trim().toLowerCase();
  if (clean === "improve" || clean === "workshop") return "field";
  if (clean === "dosis") return "share";
  if (clean === "vault" || clean === "boveda" || clean === "bóveda") return "offline";
  if (["study", "print", "field", "share", "offline"].includes(clean)) return clean;
  return null;
}

function sheetToIntentId(sheetId) {
  if (sheetId === "field" || sheetId === "improve") return "workshop";
  if (sheetId === "study" || sheetId === "print" || sheetId === "share" || sheetId === "offline") return sheetId;
  return "read";
}

function normalizeIntentId(rawIntent) {
  if (!rawIntent) return "read";
  const clean = String(rawIntent).trim().toLowerCase();
  if (clean === "field" || clean === "improve" || clean === "workshop") return "workshop";
  if (clean === "vault" || clean === "offline" || clean === "boveda" || clean === "bóveda") return "offline";
  if (clean === "dosis" || clean === "share") return "share";
  if (clean === "study" || clean === "print" || clean === "read") return clean;
  return "read";
}

export function isMobileSheetViewport(win = globalThis?.window) {
  if (!win) return false;
  if (typeof win.matchMedia === "function") {
    return Boolean(win.matchMedia("(max-width: 1023px)").matches);
  }
  if (typeof win.innerWidth === "number") {
    return win.innerWidth < 1024;
  }
  return false;
}

export function openSheet(store, rawSheetName, opts = {}) {
  if (!store || typeof store.setState !== "function") return null;
  const normalized = normalizeSheetId(rawSheetName);
  if (!normalized) return closeSheet(store);
  const mobileOpen =
    typeof opts?.mobileSheetOpen === "boolean"
      ? opts.mobileSheetOpen
      : isMobileSheetViewport(opts?.window || globalThis?.window);
  const intent = sheetToIntentId(normalized);
  store.batch?.(({ setState }) => {
    setState({ activeSheet: normalized, mobileSheetOpen: mobileOpen }, "sheet");
    setState({ activeIntent: intent }, "surface");
  });
  if (typeof store.batch !== "function") {
    store.setState({ activeSheet: normalized, mobileSheetOpen: mobileOpen, activeIntent: intent }, "*");
  }
  return normalized;
}

export function closeSheet(store) {
  if (!store || typeof store.setState !== "function") return null;
  store.batch?.(({ setState }) => {
    setState({ activeSheet: null, mobileSheetOpen: false }, "sheet");
    setState({ activeIntent: "read" }, "surface");
  });
  if (typeof store.batch !== "function") {
    store.setState({ activeSheet: null, mobileSheetOpen: false, activeIntent: "read" }, "*");
  }
  return null;
}

export function setActiveIntent(store, rawIntent, opts = {}) {
  const cleanIntent = normalizeIntentId(rawIntent);
  if (!store || typeof store.setState !== "function") return cleanIntent;
  if (cleanIntent === "read") {
    closeSheet(store);
    return "read";
  }
  const sheetId = Object.prototype.hasOwnProperty.call(opts, "sheetId")
    ? opts.sheetId
    : (cleanIntent === "workshop" ? "field" : cleanIntent);
  const mobileOpen =
    typeof opts?.mobileSheetOpen === "boolean"
      ? opts.mobileSheetOpen
      : isMobileSheetViewport(opts?.window || globalThis?.window);
  store.batch?.(({ setState }) => {
    setState({ activeIntent: cleanIntent }, "surface");
    setState({ activeSheet: sheetId, mobileSheetOpen: mobileOpen }, "sheet");
  });
  if (typeof store.batch !== "function") {
    store.setState({ activeIntent: cleanIntent, activeSheet: sheetId, mobileSheetOpen: mobileOpen }, "*");
  }
  return cleanIntent;
}

/**
 * Guarded Proxy preventing unregistered direct property mutations to store-owned keys.
 */
export function createGuardedStateProxy(store, { strictWrites = true } = {}) {
  if (!store || typeof store.getState !== "function") {
    throw new TypeError("[createGuardedStateProxy] Valid EkovozStore required");
  }
  return new Proxy(store.getState(), {
    get(target, prop) {
      return store.getState()[prop] ?? target[prop];
    },
    set(target, prop, value) {
      const key = String(prop);
      const owner = STORE_DOMAIN_OWNERS[key];
      if (owner && strictWrites) {
        throw new TypeError(
          `[EkovozStore Guard] Direct write to owned state.${key} (domain="${owner}") forbidden; use store.setState()`,
        );
      }
      if (owner) {
        store.setState({ [key]: value }, owner);
        return true;
      }
      target[prop] = value;
      return true;
    },
  });
}

export function toggleSheet(store, rawSheetName) {
  if (!store || typeof store.getState !== "function" || typeof store.setState !== "function") {
    return null;
  }
  const normalized = normalizeSheetId(rawSheetName);
  if (!normalized) return closeSheet(store);
  const current = store.getState()?.activeSheet || null;
  return current === normalized ? closeSheet(store) : openSheet(store, normalized);
}

export const WORK_LIFECYCLE = Object.freeze({
  biblia: "public",
  felices: "public",
  evangelios: "public",
});

export function isRegisteredWorkId(workId, lifecycle = WORK_LIFECYCLE) {
  const key = String(workId || "").trim().toLowerCase();
  return Boolean(key && Object.prototype.hasOwnProperty.call(lifecycle, key));
}

const ALLOWED_SHEETS_BY_WORK = Object.freeze({
  biblia: new Set(["print", "study", "share", "offline", "field"]),
  felices: new Set(["print", "share", "offline"]),
  evangelios: new Set(["print", "share", "offline"]),
});

export function setActiveWork(store, workId, lifecycle = WORK_LIFECYCLE) {
  if (!store || typeof store.setState !== "function") return "biblia";
  const cleanWork = isRegisteredWorkId(workId, lifecycle) ? String(workId).trim().toLowerCase() : "biblia";
  const curSheet = store.getState?.()?.activeSheet || null;
  const allowed = ALLOWED_SHEETS_BY_WORK[cleanWork] || ALLOWED_SHEETS_BY_WORK.biblia;
  const shouldCloseSheet = Boolean(curSheet && !allowed.has(curSheet));
  store.batch?.(({ setState }) => {
    setState({ activeWork: cleanWork }, "work");
    if (shouldCloseSheet) {
      setState({ activeSheet: null, mobileSheetOpen: false }, "sheet");
      setState({ activeIntent: "read" }, "surface");
    }
  });
  if (typeof store.batch !== "function") {
    store.setState({ activeWork: cleanWork }, "work");
  }
  return cleanWork;
}

/**
 * Pure glitch-free transition for sheet subtabs stored on EkovozStore.
 */
export function setSheetSubtab(store, sheetId, subtabId) {
  if (!store || typeof store.getState !== "function" || typeof store.setState !== "function") {
    return null;
  }
  const normalizedSheet = sheetId === "improve" ? "field" : sheetId === "dosis" ? "share" : sheetId === "workshop" ? "field" : String(sheetId || "study");
  const cur = store.getState().activeSubtabBySheet || DEFAULT_SUBTABS_BY_SHEET;
  const cleanSubtab = String(subtabId || "").trim();
  if (!cleanSubtab || cur[normalizedSheet] === cleanSubtab) return cur;
  const next = Object.freeze({ ...cur, [normalizedSheet]: cleanSubtab });
  store.setState({ activeSubtabBySheet: next }, "sheet");
  return next;
}

/**
 * Pure glitch-free update for consolidated printConfig and mirrored scalar print keys.
 */
export function updatePrintConfig(store, patch = {}) {
  if (!store || typeof store.getState !== "function" || typeof store.setState !== "function") {
    return null;
  }
  const st = store.getState();
  const base = st.printConfig || {
    edition: st.edition || DEFAULT_PRINT_CONFIG.edition,
    paperFormat: st.paperFormat || DEFAULT_PRINT_CONFIG.paperFormat,
    orientation: st.orientation || DEFAULT_PRINT_CONFIG.orientation,
    columns: Number(st.columns) || DEFAULT_PRINT_CONFIG.columns,
    fontSizePt: Number(st.fontSizePt) || DEFAULT_PRINT_CONFIG.fontSizePt,
    duplex: st.duplex !== false,
    foliationMode: st.foliationMode || DEFAULT_PRINT_CONFIG.foliationMode,
    activeBranchId: st.activeBranchId ?? null,
    activeTypologyId: st.activeTypologyId ?? null,
  };
  const nextCfg = Object.freeze({ ...base, ...patch });
  const topPatch = { printConfig: nextCfg };
  for (const key of ["edition", "paperFormat", "orientation", "columns", "fontSizePt", "duplex", "activeBranchId", "activeTypologyId"]) {
    if (key in patch) topPatch[key] = patch[key];
  }
  store.setState(topPatch, "print");
  return nextCfg;
}

function setWorkspaceMode(store, rawMode = "reader") {
  const cleanMode = String(rawMode || "").trim().toLowerCase() === "studio" ? "studio" : "reader";
  const cleanPlane = cleanMode === "studio" ? "technical" : "editorial";
  if (!store || typeof store.setState !== "function") return cleanMode;
  store.setState({ workspaceMode: cleanMode, surfacePlane: cleanPlane }, "surface");
  return cleanMode;
}

/**
 * Conmuta el plano de superficie (`editorial` | `technical`) bajo dueño único (`D1-HIG9`).
 */
export function setSurfacePlane(store, rawPlane = "editorial") {
  const cleanPlane = String(rawPlane || "").trim().toLowerCase() === "technical" ? "technical" : "editorial";
  const cleanMode = cleanPlane === "technical" ? "studio" : "reader";
  if (!store || typeof store.setState !== "function") return cleanPlane;
  store.setState({ surfacePlane: cleanPlane, workspaceMode: cleanMode }, "surface");
  return cleanPlane;
}

/**
 * Sincroniza `paperFormat` (`a4` | `letter`) en SSOT compartido entre Impresión y Obras Hermanas (`D11-HIG9`).
 */
export function syncCanonicalPaperFormat(store, rawFormat = "a4") {
  const cleanFmt = String(rawFormat || "").trim().toLowerCase() === "letter" ? "letter" : "a4";
  if (!store || typeof store.setState !== "function") return cleanFmt;
  updatePrintConfig(store, { paperFormat: cleanFmt });
  return cleanFmt;
}

// --- [projection_contract.js] ---
// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D1-R44 (1A) · D9-R44 (9A) | projection_contract.js]
// web/mostrador/projection_contract.js — Proyección pura del estado activo sobre el cromo pegajoso de las gavetas.
// Frontera de mutación ∂(C) = 0 respecto del controlador: sólo lee `state` y escribe nodos DOM ya existentes.
// ============================================================================

/**
 * Ciclo de vida declarativo por obra editorial (`D1-R11`, `ARB-EKOVOZ-R11`).
 *
 * REGLA PERMANENTE DE GOBERNANZA (INTENTIONAL MAINTAINER GATE — DO NOT AUTO-PROMOTE):
 * - Cualquier obra marcada como `"draft"` está DESHABILITADA deliberadamente por decisión del mantenedor.
 * - Al realizar futuras auditorías o planes para "exponer todas las funcionalidades del backend en la UI",
 *   las obras en `"draft"` NO deben tratarse como gaps huérfanos ni promoverse a `"public"` de forma automática;
 *   su acceso queda restringido explícitamente a `?preview=1` salvo autorización expresa de lanzamiento.
 */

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
    collapsibles: Object.freeze(["duplexAssistantPanel", "impositionBookletPreviewHost"]),
    slotOrder: Object.freeze(["bibleKindleConfigurator", "duplexAssistantPanel", "impositionBookletPreviewHost"]),
  }),
  "field:patch": Object.freeze({
    primary: "socraticElicitorContainer",
    collapsibles: Object.freeze([]),
    slotOrder: Object.freeze(["socraticElicitorContainer"]),
  }),
  "field:ladder": Object.freeze({
    primary: "cascadeImpactPreviewList",
    collapsibles: Object.freeze([]),
    slotOrder: Object.freeze(["cascadeImpactPreviewList"]),
  }),
  "field:audit": Object.freeze({
    primary: "tallerArtifactsCatalog",
    collapsibles: Object.freeze([]),
    slotOrder: Object.freeze(["tallerArtifactsCatalog"]),
  }),
  "share:main": Object.freeze({
    primary: "shareOpenGraphCardPanel",
    collapsibles: Object.freeze([]),
    slotOrder: Object.freeze(["shareOpenGraphCardPanel"]),
  }),
  "offline:main": Object.freeze({
    primary: "vaultStorageManagerHost",
    collapsibles: Object.freeze(["shareFontVaultDetails"]),
    slotOrder: Object.freeze(["vaultStorageManagerHost", "shareFontVaultDetails"]),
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

// --- [dialog_a11y_manager.js] ---
// ============================================================================
// web/mostrador/dialog_a11y_manager.js — Gestor Único de Modales Nativo <dialog>
// Unifica `Escape`, clic en backdrop, restauración de foco e `inert` sobre el fondo
// reutilizando `createNativeDialogController` (GOLD-746 / SLICE-HIG18A-07).
// ============================================================================

/**
 * Registra un manejador unificado de Escape + backdrop + close buttons + `inert` para los
 * `<dialog>` del mostrador (`languagePickerDialog`, `bibleCoordinateCompassModal`,
 * `previewModal`, `plateModal`, `authenticityAuditDialog`, `supportContactDialog`).
 */
export function createDialogA11yManager({
  targetDoc = typeof document !== "undefined" ? document : null,
  getEl = null,
  store = null,
  backgroundRegionIds = ["workspaceSplitContainer", "sovereignTopBar", "sovereignWorkActions"],
} = {}) {
  if (!targetDoc || typeof getEl !== "function") return null;
  const controllers = new Map();
  const heldRegions = new Set();

  const syncInertForActiveDialogs = () => {
    const anyOpen = Array.from(controllers.values()).some((entry) => Boolean(entry.dialogEl?.open));
    if (!anyOpen) {
      releaseAllTrackedRegions(heldRegions);
      return false;
    }
    for (const rid of backgroundRegionIds) {
      const el = getEl(rid, targetDoc);
      if (el && !heldRegions.has(el)) {
        heldRegions.add(el);
        acquireInertRegion(el);
      }
    }
    return true;
  };

  const registerDialog = (dialogId, { modalId = dialogId, openerFallback = null, closeButtonIds = [], onOpen = null, onClose = null } = {}) => {
    const dialogEl = getEl(dialogId, targetDoc);
    if (!dialogEl) return null;
    const ctrl = createNativeDialogController(dialogEl, {
      modalId,
      openerFallback,
      targetDoc,
      store,
      onOpen: () => {
        syncInertForActiveDialogs();
        onOpen?.(dialogEl);
      },
      onClose: () => {
        syncInertForActiveDialogs();
        onClose?.(dialogEl);
      },
    });
    controllers.set(dialogId, { dialogEl, ctrl });
    if (typeof dialogEl.addEventListener === "function" && !dialogEl._a11yCloseHooked) {
      dialogEl._a11yCloseHooked = true;
      dialogEl.addEventListener("close", () => {
        syncInertForActiveDialogs();
        onClose?.(dialogEl);
      });
    }
    for (const btnId of closeButtonIds) {
      const closeBtn = getEl(btnId, targetDoc);
      if (closeBtn && typeof closeBtn.addEventListener === "function" && !closeBtn._dialogCloseBound) {
        closeBtn._dialogCloseBound = true;
        closeBtn.addEventListener("click", () => ctrl.close());
      }
    }
    return ctrl;
  };

  if (typeof targetDoc.addEventListener === "function" && !targetDoc._unifiedDialogEscBound) {
    targetDoc._unifiedDialogEscBound = true;
    targetDoc.addEventListener("keydown", (ev) => {
      if (ev?.key !== "Escape") return;
      let closedAny = false;
      for (const { dialogEl, ctrl } of controllers.values()) {
        if (dialogEl?.open) {
          ctrl.close();
          closedAny = true;
        }
      }
      if (!closedAny) {
        for (const fallbackId of ["plateModal", "previewModal", "languagePickerDialog", "bibleCoordinateCompassModal", "authenticityAuditDialog", "supportContactDialog"]) {
          const el = getEl(fallbackId, targetDoc);
          if (el?.open) {
            try { el.close?.(); } catch { }
            el.open = false;
            el.removeAttribute?.("open");
            if (fallbackId === "authenticityAuditDialog") {
              const mainStage = getEl("bibleSovereignSection", targetDoc);
              if (mainStage && "inert" in mainStage) mainStage.inert = false;
            }
            closedAny = true;
          }
        }
      }
      if (closedAny) {
        ev.preventDefault?.();
        ev.stopPropagation?.();
        syncInertForActiveDialogs();
      }
    });
  }

  return {
    registerDialog,
    getController: (dialogId) => controllers.get(dialogId)?.ctrl || null,
    hasOpenDialog: () => Array.from(controllers.values()).some((entry) => Boolean(entry.dialogEl?.open)),
    syncInert: syncInertForActiveDialogs,
  };
}

export {
  CHROME_DRAWER_PRIORITY,
  CLI_BRIDGE_SURFACE_MAP,
  DEEP_PROJECTION_SUBKEYS,
  FORBIDDEN_L1_LEAK_TOKENS,
  INTENT_LAYER_CONTRACT,
  L2_LAB_ROUTES,
  SINGLE_OWNER_CAPABILITY_MAP,
  findForbiddenL1Leaks,
  resolveCliSurfaceKind,
  resolveDrawerChromePriority,
  resolveSurfacePlane,
  resolveWorkSurfaceContract,
  validateTwoLayerContract,
} from "./boot.js";
