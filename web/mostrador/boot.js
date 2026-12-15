import { BIBLE_CONSTANTS } from "../bible_constants.js";
import {
  nextPlate,
  nextSlide,
  openActivePlateZoom,
  openModal,
  closeModal,
  prevPlate,
  prevSlide,
  printActivePlate,
  registerPlateCoordinateListener,
  resolvePlateForBibleCoordinate,
  setActivePlateIndex,
  setSlide,
} from "../i18n_ui.js";
import { compileFelicesPdfInBrowser } from "./felices_runtime.js";
import { escapeHtml } from "./bridge_and_chapter.js";
import { projectCrossWorkCoordinate } from "./chapter_viewport_and_bridge.js";
import { resolveFelicesDichaCoordinate } from "./evangelios.js";
import {
  UI_CATALOG_LANGUAGE_ALIASES,
  DEFAULT_LOCALE,
  negotiate,
  requestedUiLocales,
} from "./i18n.js";
import { ensureVaultHydrated } from "./offline_mesh.js";
import { parseBiblicalCoordinateReference } from "./orthography_wfst.js";
import { resolvePluginSurfaceContract } from "./stage_dom_bindings.js";
import {
  isWorkVisible,
  parsePreviewWorksParam,
  resolveStudioTabFromSearch,
  WORK_LIFECYCLE,
} from "./state_store.js";
import { createLazyStudioOpener, applyInitialSurfaceModeFromUrl } from "./surface_compositor.js";
import { resolveCapabilityIntentLayer } from "./surface_contracts.js";

// --- [lab_and_cli_contract.js] ---
// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D04-HIG17 | lab_and_cli_contract.js]
// Contrato de Capa 2 (L2 `/datos/`) y paridad exacta de los 22 subcomandos `ekovoz-cli`.
// Aislado estricto respecto de L1 (`L1 ∩ L2 == ∅`).
// ============================================================================

/**
 * Subclaves profundas consumidas por el Portal Técnico (`/datos/`) y `xtask`.
 */
export const DEEP_PROJECTION_SUBKEYS = Object.freeze({
  "annotation_index_report.json": Object.freeze([
    "totals.ketiv_tokens",
    "totals.nt_macula_tokens",
    "totals.nt_sr_tokens",
    "totals.nt_tagnt_spanish_tokens",
    "totals.tahot_qere_ketiv_rows",
    "totals.tr_supplement_tokens",
    "totals.versification_verses_nt",
    "totals.versification_verses_ot",
  ]),
  "blind_calibration_report.json": Object.freeze(["length", "verses_evaluated"]),
  "diachronic_register_es.json": Object.freeze([
    "corpus_summary.eight_locks_all_passed",
    "corpus_summary.mean_eipen_l",
    "corpus_summary.mean_mattr_50",
    "corpus_summary.tier1_count",
    "corpus_summary.tier2_count",
    "corpus_summary.tier3_count",
  ]),
  "editorial_profiles.json": Object.freeze([
    "print_profiles_14[].raw_preview",
    "rust_domain_engines_telemetry.font_pool_bytes",
    "rust_domain_engines_telemetry.fountain_lt_probe_packets",
    "rust_domain_engines_telemetry.dropcap_typst_len",
    "rust_domain_engines_telemetry.layflat_typst_len",
  ]),
  "elicitation_ladder_250.json": Object.freeze([
    "items[].prompt_es",
    "items[].prompt_en",
    "items[].covered_nsm_primitives",
    "items[].covered_high_freq_strongs",
    "items[].covered_syntactic_frames",
    "items[].marginal_gain_bits",
  ]),
  "field_workshop_stp.json": Object.freeze([
    "stp_ot_lexicon_600[].en_gloss",
    "external_audit_8_locks.pda_unbalanced_count",
    "external_audit_8_locks.normalized_verses_count",
    "external_audit_8_locks.input_source",
    "patch_journal_lock_p2.error_reason",
    "root_notes_stp.verses_mutated_count",
    "root_notes_stp.updated_usfm_files_count",
  ]),
  "formulaic_index.json": Object.freeze(["templates[].parameterized_skeleton"]),
  "master_census_summary.json": Object.freeze([
    "stp_ledger_progress.completed_verses",
    "stp_ledger_progress.nt_human_verified_verses",
    "stp_ledger_progress.ot_workshop_scaffold_verses",
    "stp_ledger_progress.total_batches_planned",
  ]),
  "offline_packs_catalog.json": Object.freeze([
    "packs[].lang",
    "packs[].tier",
    "packs[].script",
    "packs[].bytes",
    "packs[].sha256",
    "packs[].mount_base",
  ]),
  "pericopes_and_glosses.json": Object.freeze([
    "life_trails[].anchor_refs",
    "life_trails[].icon_svg_id",
  ]),
  "static_assets": Object.freeze([
    "preview/0001.png",
    "preview/0006.png",
    "preview/0007.png",
    "preview/0008.png",
    "preview/0016.png",
    "preview/0018.png",
    "obras/biblia/packs/en/lector_offline_en.html",
    "obras/biblia/packs/es/lector_offline_es.html",
    "obras/biblia/packs/grc/lector_offline_grc.html",
    "obras/biblia/packs/he/lector_offline_he.html",
    "obras/biblia/packs/stp/lector_offline_stp.html",
  ]),
});

/**
 * Frontera declarativa de los 22 subcomandos reales de `crates/ekovoz-cli/src/main.rs` (`Commands`):
 * partición explícita entre Portal Técnico L2 (`/datos/`), puente web vivo y CI/escritorio Rust.
 */
export const CLI_BRIDGE_SURFACE_MAP = Object.freeze({
  Compile: Object.freeze({ kind: "web-live", surface: "print:doses", tier: "l1" }),
  VerifyCanon: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  Pack: Object.freeze({ kind: "web-live", surface: "share:offline", tier: "l1" }),
  NewLang: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  NewWork: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  Census: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  ExtractRosetta: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  CompleteBible: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  ModernizeRegister: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  AuditExternal: Object.freeze({ kind: "web-live", surface: "datos:validator", tier: "l2" }),
  ApplyPatch: Object.freeze({ kind: "web-live", surface: "workshop:patch", tier: "l1" }),
  CldfMirror: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  ExportTaller: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  StealthPack: Object.freeze({ kind: "web-live", surface: "print:doses", tier: "l1" }),
  VerifyPack: Object.freeze({ kind: "web-live", surface: "share:verify", tier: "l1" }),
  ModernizeAudit: Object.freeze({ kind: "web-live", surface: "datos:audit", tier: "l2" }),
  ElicitSession: Object.freeze({ kind: "web-live", surface: "datos:cascade", tier: "l2" }),
  ApplyCascade: Object.freeze({ kind: "l2-only", surface: "datos:cascade", tier: "l2" }),
  SyncJsConstants: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  TriageInbox: Object.freeze({ kind: "cli-ci-only", surface: "datos:inbox-triage", tier: "l2" }),
  ExportArchivePdf: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  ExportEvangeliosV2: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
});

export function resolveCliSurfaceKind(commandName = "") {
  const key = String(commandName || "").trim();
  const hit = CLI_BRIDGE_SURFACE_MAP[key];
  return hit ? { command: key, ...hit } : { command: key, kind: "cli-ci-only", surface: "ci", tier: "cli" };
}

/**
 * Tablas válidas de destino técnico L2 (`/datos/#<hash>`) para enlace PutGet sin bucle.
 */
export const L2_LAB_ROUTES = Object.freeze({
  validator: "datos/#validador",
  census: "datos/#censo",
  authenticity: "datos/#autenticidad",
  exegesis: "datos/#validador",
  observatory: "datos/#censo",
  workshop: "datos/#validador",
});

// --- [surface_contract_l1.js] ---
// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D04-HIG17 | surface_contract_l1.js]
// Contrato estricto de Capa 1 (L1 `/` — Lector universal sin fuga técnica Rust/CLI).
// Deriva puertas de obra directamente del registro único `WORK_PLUGINS`.
// ============================================================================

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
const WORK_SURFACE_CONTRACT = Object.freeze({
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
    study: Object.freeze({ primaryOwner: "bibleEasyDrawerPanel", inspectorDrawer: null, singlePrimaryCta: true }),
    print: Object.freeze({ primaryOwner: "biblePrintEditionsSheet", inspectorDrawer: "printEditorialPreviewsDetails", singlePrimaryCta: true }),
    workshop: Object.freeze({ primaryOwner: "bibleFieldWorkshopSheet", inspectorDrawer: null, singlePrimaryCta: true }),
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
  register: Object.freeze({ owner: "#bibleRegisterSelector", storeKey: "register", plane: "editorial" }),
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

// --- [stage_bindings_schema.js] ---
// ============================================================================
// web/mostrador/stage_bindings_schema.js — Capa L0 Pura ∂(C) = 0
// Decisión D13-HIG9 (SLICE-EKO-HIG9-03): Esquemas declarativos de botones,
// perfiles ortográficos, formato de papel y selectores de roving tabindex.
// Cero dependencias de DOM, Store o red.
// ============================================================================

export const ORTHO_PROFILE_BINDINGS = Object.freeze([
  ["btnOrthoInali", "inali", null],
  ["btnOrthoTradicional", "tradicional", null],
  ["btnOrthoFonetica", "fonetica", null],
  ["btnOrthoBnBd", "bn-BD", null],
  ["btnOrthoBnIn", "bn-IN", null],
  ["btnOrthoArbTashkeel", "TASHKEEL_STRIPPED", "VOWELIZED"],
  ["btnOrthoUznCyrl", "CYRL", "LATN"],
  ["btnOrthoTzmTfng", "TFNG", "LATN"],
]);

export const APPEARANCE_THEME_BINDINGS = Object.freeze([
  ["btnThemeLight", "light"],
  ["btnThemeSepia", "sepia"],
  ["btnThemeDark", "dark"],
]);

export const APPEARANCE_FONT_BINDINGS = Object.freeze([
  ["btnFontSerif", "serif"],
  ["btnFontSans", "sans"],
]);

export const APPEARANCE_SCALE_BINDINGS = Object.freeze([
  ["btnScaleDown", -0.1],
  ["btnScaleUp", 0.1],
]);

export const SISTER_WORK_TAB_BINDINGS = Object.freeze([
  ["tabWorkBiblia", "biblia"],
  ["tabWorkFelices", "felices"],
  ["tabWorkEvangelios", "evangelios"],
]);

export const ROVING_TABLIST_SELECTORS = Object.freeze([
  "#sovereignWorkTabs",
  "#studyHarelSubtabsBar",
  "#workshopHarelSubtabsBar",
  "#compassModeTabsBar",
]);

// --- [url_route_lens.js] ---
// ============================================================================
// web/mostrador/url_route_lens.js — Bidirectional URL <-> Store Route Lens
// Implements GetPut/PutGet projection for work, coordinate, intent, dose,
// bilingual bridge pair, print profile, and R11 draft preview gate (`GOLD-634`).
// ============================================================================

const FELICES_N = 27;
const WORK_SLUG_ALIASES = Object.freeze({
  bible: "biblia",
  biblia: "biblia",
  beatitudes: "felices",
  felices: "felices",
  gospels: "evangelios",
  evangelios: "evangelios",
});

function normalizeCanonicalWorkSlug(raw = "") {
  const clean = String(raw || "").trim().toLowerCase();
  return WORK_SLUG_ALIASES[clean] || clean;
}

const clampNum = (v, hi, d = 1) => Math.max(1, Math.min(hi, Number(v) || d));
const trimStr = (v, d = "") => String(v || d).trim();

const parseWeekSlug27 = (s) => {
  const m = trimStr(s).toLowerCase().match(/^s?0*(\d{1,2})$/);
  return m ? `s${String(clampNum(m[1], 52)).padStart(2, "0")}` : null;
};

const parseEncounterSlugV2 = (s) => {
  const m = trimStr(s).toLowerCase().match(/^(mrk|mat|luk|jhn)-0*(\d{1,2})$/);
  if (!m) return null;
  const maxByBook = { mrk: 18, mat: 30, luk: 32, jhn: 24 };
  const idx = Math.max(1, Math.min(maxByBook[m[1]] || 24, Number(m[2]) || 1));
  return `${m[1]}-${String(idx).padStart(2, "0")}`;
};

export const FELICES_PLATE_TO_BIBLE_COORDINATE = Object.fromEntries(
  Array.from({ length: FELICES_N }, (_, i) => {
    if (i >= 26) return [i + 1, { book: "REV", chapter: 22, verse: 14, beatitudeIndex: 11 }];
    if (i >= 24) return [i + 1, { book: "MAT", chapter: 5, verse: 1, beatitudeIndex: 0 }];
    const verse = i < 2 ? 1 : i < 4 ? 3 : i === 11 ? 6 : Math.min(12, (i >> 1) + 2);
    return [
      i + 1,
      {
        book: "MAT",
        chapter: 5,
        verse,
        beatitudeIndex: verse <= 1 ? 0 : Math.min(10, verse - 2),
      },
    ];
  }),
);

const DEFAULT_CORPUS_LANG_BY_UI_MAP = Object.freeze({
  en: "en",
  es: "es",
  fr: "fr",
  pt: "pt",
  it: "it",
  id: "id",
  tr: "tr",
  ru: "ru",
  "zh-hans": "zh-Hans",
  zh: "zh-Hans",
  ja: "ja",
  ko: "ko",
  hi: "hi",
  bn: "bn",
  "bn-bd": "bn",
  "bn-in": "bn",
  ar: "ar",
  ur: "ur",
  fa: "fa",
  vie: "vie",
  vi: "vie",
  mya: "mya",
  my: "mya",
  npi: "npi",
  ne: "npi",
  lao: "lao",
  lo: "lao",
  sw: "sw",
  swh: "sw",
  hau: "hau",
  ha: "hau",
});

export function normalizeRouteIntent(rawIntent = "", rawMode = "", rawLayer = "", rawStudioTab = "") {
  const clean = trimStr(rawIntent).toLowerCase();
  if (clean === "improve" || clean === "field" || clean === "workshop") return "workshop";
  if (clean === "vault" || clean === "offline" || clean === "boveda" || clean === "bóveda") return "offline";
  if (clean === "dosis" || clean === "share") return "share";
  if (clean === "study" || clean === "print" || clean === "read") return clean;
  const layerClean = trimStr(rawLayer).toLowerCase();
  if (layerClean === "study" || layerClean === "workshop") return layerClean;
  if (layerClean === "studio") {
    const tabClean = trimStr(rawStudioTab).toLowerCase();
    if (tabClean === "workshop" || tabClean === "print") return tabClean;
    if (tabClean === "share" || tabClean === "observatory") return "share";
    return "study";
  }
  const modeClean = trimStr(rawMode).toLowerCase();
  if (modeClean === "studio" || modeClean === "lab") return "study";
  return "";
}

export function resolvePrimaryUiIntent(rawIntent = "", rawMode = "") {
  const normalized = normalizeRouteIntent(rawIntent, rawMode);
  if (normalized === "print") return "print";
  if (normalized === "study" || normalized === "workshop" || normalized === "share" || normalized === "offline") {
    return "study-workshop-vault";
  }
  return "read";
}

export function normalizeRouteDose(rawDose = "") {
  const m = trimStr(rawDose).toLowerCase().match(/^(?:dose)?([123])$/);
  return m ? Number(m[1]) : null;
}

export function intentToSheetId(intent = "") {
  const clean = trimStr(intent).toLowerCase();
  if (clean === "workshop" || clean === "field" || clean === "improve") return "field";
  if (clean === "vault" || clean === "offline" || clean === "boveda" || clean === "bóveda") return "offline";
  if (clean === "dosis" || clean === "share") return "share";
  if (clean === "study" || clean === "print") return clean;
  return null;
}

function buildCoordinateFromQueryParts(rawBook = "", rawChapter = "", rawVerse = "") {
  const bk = trimStr(rawBook).toUpperCase();
  if (!/^[1-3]?[A-Z]{2,3}$/.test(bk)) return "";
  const ch = clampNum(rawChapter, 999, 1);
  const vs = rawVerse ? clampNum(rawVerse, 999, 1) : 1;
  return `${bk}.${ch}.${vs}`;
}

export function resolveDefaultCorpusLangForUi(uiLocale = "en") {
  const clean = trimStr(uiLocale, "en").replace(/_/g, "-").toLowerCase();
  if (!clean) return "en";
  if (Object.prototype.hasOwnProperty.call(DEFAULT_CORPUS_LANG_BY_UI_MAP, clean)) {
    return DEFAULT_CORPUS_LANG_BY_UI_MAP[clean];
  }
  const primary = clean.split("-")[0];
  if (Object.prototype.hasOwnProperty.call(DEFAULT_CORPUS_LANG_BY_UI_MAP, primary)) {
    return DEFAULT_CORPUS_LANG_BY_UI_MAP[primary];
  }
  return "en";
}

export function parseInitialRouteAndLocale({
  search = "",
  pathname = "",
  defaultUi = "en",
  defaultLang = null,
  macroThreads = null,
} = {}) {
  const q = new URLSearchParams(trimStr(search).replace(/^\?/, ""));
  const pL = trimStr(pathname).toLowerCase();
  const g = (k) => trimStr(q.get(k));
  const b = (k, h) => {
    const n = Number(q.get(k));
    return n >= 1 ? clampNum(Math.round(n), h) : null;
  };
  const rawPreview = g("preview");
  const previewWorks = parsePreviewWorksParam(rawPreview);
  const previewParam = previewWorks.length > 0 ? (rawPreview || (previewWorks.length === 1 ? previewWorks[0] : "1")) : "";
  const plate = b("plate", FELICES_N);
  const dicha = b("dicha", 12);
  const week = parseWeekSlug27(g("week"));
  const encounterId = parseEncounterSlugV2(g("enc") || g("unit"));
  const rW = normalizeCanonicalWorkSlug(g("work"));
  const pathWork = Object.keys(WORK_SLUG_ALIASES).find((alias) => pL.includes(alias));
  const requestedWork = Object.prototype.hasOwnProperty.call(WORK_LIFECYCLE, rW)
    ? rW
    : plate || dicha
      ? "felices"
      : week || encounterId
        ? "evangelios"
        : pathWork
          ? WORK_SLUG_ALIASES[pathWork]
          : "biblia";
  const workAllowed = isWorkVisible(requestedWork, previewWorks);
  const blockedDraftWork = workAllowed ? null : requestedWork;
  const work = workAllowed ? requestedWork : "biblia";
  const degradedWeek = blockedDraftWork === "evangelios" ? week : null;
  const effectiveWeek = work === "evangelios" ? week : null;
  const dP = dicha ? (dicha === 1 ? 25 : dicha === 12 ? 27 : clampNum(dicha * 2 - 1, 24)) : null;
  const pC = work === "felices" && (plate || dP) ? FELICES_PLATE_TO_BIBLE_COORDINATE[plate || dP] : null;
  const evFallbackRef = degradedWeek && macroThreads?.[degradedWeek]?.anchorOsis
    ? macroThreads[degradedWeek].anchorOsis
    : null;
  const rR = g("ref");
  const bookParamRef = rR ? "" : buildCoordinateFromQueryParts(g("book"), g("chapter"), g("verse"));
  const resolvedRef = rR || bookParamRef;
  const rawUi = g("ui");
  const normUi = rawUi ? (UI_CATALOG_LANGUAGE_ALIASES[rawUi.toLowerCase()] || rawUi) : "";
  const ui = normUi || defaultUi || "en";
  const lang = g("lang") || defaultLang || resolveDefaultCorpusLangForUi(ui);
  const rawIntentParam = g("intent").toLowerCase();
  const rawLayerParam = g("layer").toLowerCase();
  const rawModeParam = g("mode").toLowerCase();
  const studioTab = g("tab").toLowerCase() || (rawLayerParam === "studio" ? resolveStudioTabFromSearch(search) : "");
  const rawIntent = normalizeRouteIntent(rawIntentParam, rawModeParam, rawLayerParam, studioTab);
  const explicitSheet = g("sheet").toLowerCase();
  const explicitSubtab = g("subtab").toLowerCase();
  const mappedSheet = explicitSheet
    ? (explicitSheet === "improve" || explicitSheet === "workshop"
      ? "field"
      : explicitSheet === "vault" || explicitSheet === "boveda" || explicitSheet === "bóveda"
        ? "offline"
        : explicitSheet === "dosis"
          ? "share"
          : explicitSheet)
    : rawLayerParam === "studio"
      ? null
      : intentToSheetId(rawIntent);
  const sheet = mappedSheet === "share" && explicitSubtab === "mesh" ? "offline" : mappedSheet;
  const authRequested = mappedSheet === "share" && explicitSubtab === "graphics";
  const subtab = explicitSubtab || null;
  const intent = rawIntent || (sheet === "field" ? "workshop" : sheet || "read");
  const layer =
    rawLayerParam === "studio" || rawLayerParam === "study" || rawLayerParam === "workshop"
      ? rawLayerParam
      : rawModeParam === "studio" || intent === "study"
        ? "study"
        : intent === "workshop"
          ? "workshop"
          : null;
  const dose = normalizeRouteDose(g("dose"));
  const bridge = g("bridge") || g("bridgeLang") || null;
  const rawEdition = g("edition");
  const rawProfile = g("profile");
  const isPrintEditionId = (v) => /^(?:0[1-9]|1[0-4])_/.test(v);
  const edition = rawEdition || (isPrintEditionId(rawProfile) ? rawProfile : null);
  const profile = edition || rawProfile || null;

  return {
    work,
    blockedDraftWork,
    degradedWeek,
    previewWorks,
    previewParam,
    ui,
    lang,
    ref: resolvedRef || (pC ? `${pC.book}.${pC.chapter}.${pC.verse}` : evFallbackRef || "JHN.1.1"),
    refExplicit: !!resolvedRef,
    plate,
    dicha,
    week: effectiveWeek,
    encounterId: work === "evangelios" ? encounterId : null,
    reg: g("reg").toLowerCase() || g("register").toLowerCase() || null,
    ortho: g("ortho") || (!isPrintEditionId(rawProfile) && rawProfile ? rawProfile : null),
    sheet,
    subtab,
    authRequested,
    intent,
    layer,
    studioTab: studioTab || null,
    dose,
    bridge,
    edition,
    profile,
    format: g("format").toLowerCase() === "letter" ? "letter" : "a4",
  };
}

export function serializeMostradorRouteQuery(st = {}, fallbackPlate = 24) {
  const previewWorks = Array.isArray(st.previewWorks)
    ? st.previewWorks
    : parsePreviewWorksParam(st.preview || st.previewParam || "");
  const rW = trimStr(st.work || st.activeWork || "biblia").toLowerCase();
  const work = Object.prototype.hasOwnProperty.call(WORK_LIFECYCLE, rW) && isWorkVisible(rW, previewWorks) ? rW : "biblia";
  const ui = trimStr(st.ui || st.uiLocale, "en");
  const q = new URLSearchParams({
    work,
    ui,
    lang: trimStr(st.lang, resolveDefaultCorpusLangForUi(ui)),
    ref: trimStr(
      st.ref,
      `${trimStr(st.book, "JHN").toUpperCase()}.${clampNum(st.chapter, 999)}.${clampNum(st.verse, 999)}`,
    ),
  });
  if (previewWorks.length > 0) {
    q.set("preview", trimStr(st.previewParam, previewWorks.length === 1 ? previewWorks[0] : "1"));
  }
  if (work === "felices") {
    q.set("plate", String(clampNum(st.plate ?? st.activePlateIndex ?? fallbackPlate, FELICES_N, 24)));
    const d = Number(st.dicha ?? st.activeDichaIndex ?? st.felicesDicha);
    if (d >= 1 && d <= 12) q.set("dicha", String(Math.round(d)));
  } else if (work === "evangelios") {
    const wkSlug = parseWeekSlug27(st.week || st.evangeliosWeekId);
    if (wkSlug) q.set("week", wkSlug);
    const encSlug = parseEncounterSlugV2(st.encounterId || st.evangeliosEncounterId);
    if (encSlug) q.set("enc", encSlug);
  }
  const sheetVal = trimStr(st.sheet || st.activeSheet).toLowerCase();
  const studioTabVal = trimStr(st.studioTab || st.activeStudioTab).toLowerCase();
  const rawLayerVal = trimStr(st.layer || st.activeLayer).toLowerCase();
  const layerVal = rawLayerVal === "studio" || rawLayerVal === "study" || rawLayerVal === "workshop" ? rawLayerVal : "";
  const intentVal = normalizeRouteIntent(st.intent || st.activeIntent, "", layerVal, studioTabVal);
  if (st && typeof st === "object" && "primaryIntentGroup" in st) {
    st.primaryIntentGroup = resolvePrimaryUiIntent(intentVal);
  }
  const doseVal = normalizeRouteDose(st.dose ?? st.activeDose ?? st.activeDoseScope);
  const subtabVal = trimStr(st.subtab || (sheetVal === "share" ? st.activeSubtabBySheet?.share : ""));
  const bridgeVal = trimStr(st.bridge || st.bridgeLang);
  const editionVal = trimStr(st.edition);
  const profileVal = editionVal ? "" : trimStr(st.profile);
  for (const [k, v] of [
    ["reg", trimStr(st.reg || st.register).toLowerCase()],
    ["ortho", trimStr(st.ortho || st.orthographyProfile)],
    ["sheet", sheetVal],
    ["subtab", sheetVal === "field" && subtabVal ? subtabVal : ""],
    ["intent", intentVal && intentVal !== "read" ? intentVal : ""],
    ["layer", layerVal],
    ["tab", layerVal === "studio" && studioTabVal && studioTabVal !== "exegesis" ? studioTabVal : ""],
    ["dose", doseVal ? String(doseVal) : ""],
    ["bridge", bridgeVal],
    ["edition", editionVal && editionVal !== "02_2col_pastoral" ? editionVal : ""],
    ["profile", profileVal && profileVal !== "02_2col_pastoral" ? profileVal : ""],
    ["format", trimStr(st.format || st.paperFormat).toLowerCase()],
  ]) {
    if (v && v !== "intergeneracional" && v !== "a4") q.set(k, v);
  }
  return `?${q}`;
}

// --- [felices_stage_controller.js] ---
// ============================================================================
// web/mostrador/felices_stage_controller.js — Escenario Focal de Los Felices
// Extraído desde costura LCOM4 ∂(C)=0 (`D8-R3` + `D6-R3`):
// - `bindFelicesStageEvents` sin listener legado duplicado en `#footerContactBtn`.
// - `renderLocalizedFelicesPlateCardHtml` para láminas tipográficas multilingües (`bn-BD`, `ar`, etc.).
// ============================================================================

/**
 * Compone una lámina tipográfica SVG/HTML nativa para idiomas distintos de `es` (`bn-BD`, `ar`, `hi`, `stp`, `en`)
 * evitando mostrar JPGs con tipografía española quemada dentro de la cuota de 403 KB en `web/`.
 */
export function renderLocalizedFelicesPlateCardHtml({
  plateIndex = 1,
  totalPlates = 27,
  lang = "en",
  uiLocale = "es",
  verseText = "",
  refLabel = "",
  dir = "ltr",
} = {}) {
  const cleanLang = String(lang || "en").trim();
  const cleanUi = String(uiLocale || cleanLang || "es").trim().toLowerCase();
  const baseUi = cleanUi.split("-")[0];
  const cleanDir = dir === "rtl" ? "rtl" : "ltr";
  const PLATE_WORDS = {
    es: "Lámina", pt: "Lâmina", fr: "Planche", it: "Tavola", tr: "Levha", id: "Lembar",
    ar: "لوحة", fa: "لوحه", ur: "لوح", bn: "পাতা", hi: "पत्र", npi: "पत्र",
    ja: "図版", ko: "도판", zh: "图版", ru: "Лист", mya: "ပုံ", lao: "ຮູບ", vie: "Tranh", sw: "Ukurasa", hau: "Shafi",
  };
  const plateWord = (cleanLang.toLowerCase().startsWith("bn") || baseUi === "bn")
    ? "পাতা"
    : (PLATE_WORDS[cleanUi] || PLATE_WORDS[baseUi] || "Plate");
  const badgeLang = cleanLang.toUpperCase();
  return (
    `<article class="felices-localized-plate-card is-unoccluded" data-hides-overlay-duplicate="true" lang="${escapeHtml(cleanLang)}" dir="${cleanDir}" data-localized-plate="${Number(plateIndex) || 1}" data-plate-lang="${escapeHtml(cleanLang)}">` +
    `<div class="felices-localized-plate-top">` +
    `<svg class="felices-localized-crest" viewBox="0 0 64 20" aria-hidden="true">` +
    `<line x1="2" y1="10" x2="22" y2="10" stroke="currentColor" stroke-width="1.2" />` +
    `<circle cx="32" cy="10" r="4" fill="none" stroke="currentColor" stroke-width="1.4" />` +
    `<line x1="42" y1="10" x2="62" y2="10" stroke="currentColor" stroke-width="1.2" />` +
    `</svg>` +
    `<span class="felices-localized-plate-meta uls-badge is-active-lang" data-active-lang-pill="true"><bdi>${escapeHtml(plateWord)} ${Number(plateIndex) || 1} / ${Number(totalPlates) || 27} · ${escapeHtml(badgeLang)}</bdi></span>` +
    `</div>` +
    `<blockquote class="felices-localized-plate-verse">${escapeHtml(verseText || "")}</blockquote>` +
    `<footer class="felices-localized-plate-ref">${escapeHtml(refLabel || "")}</footer>` +
    `</article>`
  );
}

/**
 * Enlaza el visor focal de *Los Felices* (27 láminas, 12 dichas, carrusel, modales y puente a La Biblia).
 */
export function bindFelicesStageEvents(ctx = {}) {
  const {
    state,
    targetDoc,
    getEl,
    navigate,
    switchWork,
    transitionSheet,
    hydrateBookAndChapterSelectors,
    updateCompassTriggerDom,
    syncLifeTrailsActiveState,
    syncUrlFromState,
    hydrateStudyDrawer,
    hydrateImproveDrawer,
    hydratePrintDrawerPanels,
    hydrateShareAndAuditDrawer,
  } = ctx;

  const syncFelicesCoverAndCtaContext = (coordPlateIndex) => {
    const plateIdx = Number(coordPlateIndex ?? state.activePlateIndex ?? 1);
    const baseLang = String(state.lang || "es").split("-")[0].toLowerCase();
    const isCoverPlate = plateIdx === 1 && baseLang === "es";
    const hideSpanishCoverImg = plateIdx === 1 && baseLang !== "es";
    const felicesSec = getEl("felicesSovereignSection", targetDoc);
    if (felicesSec && state.activeWork === "felices") {
      felicesSec.hidden = false;
      felicesSec.removeAttribute?.("hidden");
    }
    const frame = getEl("focalPlateFrame", targetDoc);
    const img = getEl("focalPlateImg", targetDoc);
    const locArt = getEl("focalPlateLocalizedArt", targetDoc);
    const locCard = getEl("focalLocalizedPlateCard", targetDoc);
    if (frame) {
      frame.hidden = false;
      frame.removeAttribute?.("hidden");
    }
    if (img) {
      if (hideSpanishCoverImg) {
        img.hidden = true;
        img.setAttribute?.("hidden", "");
      } else {
        img.hidden = false;
        img.removeAttribute?.("hidden");
        img.src = `assets/felices/plates/${String(plateIdx).padStart(2, "0")}.jpg`;
      }
    }
    for (const el of [frame, img]) {
      if (!el?.setAttribute || !el?.removeAttribute) continue;
      if (isCoverPlate) el.setAttribute("data-plate-cover", "true");
      else el.removeAttribute("data-plate-cover");
    }
    for (const dlId of ["linkSheets", "linkBooklet"]) {
      getEl(dlId, targetDoc)?.setAttribute?.("data-cta-balanced", "true");
    }
    const targetLocHost = locArt || locCard;
    if (targetLocHost) {
      if (hideSpanishCoverImg) {
        const dir = /^(ar|fa|ur|he|syc)$/i.test(baseLang) ? "rtl" : "ltr";
        targetLocHost.innerHTML = renderLocalizedFelicesPlateCardHtml({
          plateIndex: plateIdx,
          totalPlates: Number(BIBLE_CONSTANTS?.FELICES_PLATES_COUNT) || 27,
          lang: state.lang || baseLang,
          uiLocale: state.uiLocale || baseLang,
          dir,
        });
        targetLocHost.hidden = false;
        targetLocHost.removeAttribute?.("hidden");
      } else {
        targetLocHost.hidden = true;
        targetLocHost.setAttribute?.("hidden", "");
      }
    }
    if (locCard && locArt && locCard !== targetLocHost) {
      locCard.hidden = true;
      locCard.setAttribute?.("hidden", "");
    }
    const drawersHost = getEl("sovereignGlobalDrawersHost", targetDoc);
    if (drawersHost?.setAttribute && drawersHost?.removeAttribute) {
      if (state.activeWork === "felices") drawersHost.setAttribute("data-work-context", "felices");
      else drawersHost.removeAttribute("data-work-context");
    }
  };
  const felicesSec = getEl("felicesSovereignSection", targetDoc);
  if (felicesSec) {
    felicesSec.setAttribute?.("data-desktop-fold-compact", "true");
    felicesSec.setAttribute?.("data-pdf-above-fold", "true");
    felicesSec.removeAttribute?.("data-pdf-routed-to-print");
  }
  const pdfGrp = felicesSec?.querySelector?.(".felices-pdf-download-group");
  if (pdfGrp) {
    pdfGrp.hidden = false;
    pdfGrp.removeAttribute?.("hidden");
    pdfGrp.removeAttribute?.("data-routed-to-print");
  }
  syncFelicesCoverAndCtaContext(state.activePlateIndex);

  registerPlateCoordinateListener(async (coord) => {
    if (!coord) return;
    state.activePlateIndex = coord.plateIndex;
    syncFelicesCoverAndCtaContext(coord.plateIndex);
    if (coord.dichaIndex) state.activeDichaIndex = coord.dichaIndex;
    if (state.activeWork === "felices") {
      if (coord.book) state.book = coord.book;
      if (coord.chapter) state.chapter = coord.chapter;
      if (coord.verse) state.verse = coord.verse;
    }
    hydrateBookAndChapterSelectors(targetDoc);
    updateCompassTriggerDom(targetDoc);
    syncLifeTrailsActiveState(targetDoc);
    syncUrlFromState(targetDoc, { push: false });
    if (state.activeSheet === "study") {
      await hydrateStudyDrawer(targetDoc);
    } else if (state.activeSheet === "field") {
      await hydrateImproveDrawer(targetDoc);
    } else if (state.activeSheet === "print") {
      hydratePrintDrawerPanels(targetDoc);
    } else if (state.activeSheet === "share") {
      hydrateShareAndAuditDrawer(targetDoc);
    }
  });

  const focalFrame = getEl("focalPlateFrame", targetDoc);
  if (focalFrame && typeof focalFrame.addEventListener === "function") {
    focalFrame.addEventListener("click", () => openActivePlateZoom(targetDoc));
  }
  const btnOpenPreview = getEl("btnOpenPreviewCarousel", targetDoc);
  if (btnOpenPreview && typeof btnOpenPreview.addEventListener === "function") {
    btnOpenPreview.addEventListener("click", () => openModal("previewModal", targetDoc));
  }
  const btnPrevP = getEl("btnPrevPlate", targetDoc);
  if (btnPrevP && typeof btnPrevP.addEventListener === "function") {
    btnPrevP.addEventListener("click", () => prevPlate(targetDoc));
  }
  const btnNextP = getEl("btnNextPlate", targetDoc);
  if (btnNextP && typeof btnNextP.addEventListener === "function") {
    btnNextP.addEventListener("click", () => nextPlate(targetDoc));
  }
  const btnPrintP = getEl("btnPrintPlate", targetDoc);
  if (btnPrintP && typeof btnPrintP.addEventListener === "function") {
    btnPrintP.addEventListener("click", () => printActivePlate());
  }
  for (const dlId of ["linkSheets", "linkBooklet"]) {
    const dlLink = getEl(dlId, targetDoc);
    if (dlLink && typeof dlLink.addEventListener === "function") {
      dlLink.addEventListener("click", async (e) => {
        const mode = dlId === "linkBooklet" ? "booklet" : "sheets";
        const paper = String(state?.paperFormat || "a4").toLowerCase() === "letter" ? "letter" : "a4";
        const curLang = String(state?.lang || dlLink.getAttribute?.("data-felices-lang") || "es").trim() || "es";
        const dl = state?.dataLayer || globalThis.window?.EkovozMostrador?.dataLayer || null;
        if (typeof globalThis.fetch !== "function" && typeof state?.felicesWorkerRunner !== "function") return;
        e.preventDefault?.();
        const toastEl = getEl("toastNotification", targetDoc);
        const isEn = String(state?.uiLocale || curLang).toLowerCase().startsWith("en");
        if (toastEl) {
          toastEl.textContent = isEn ? `Generating ${curLang} PDF locally…` : `Generando PDF local (${curLang})…`;
          toastEl.classList?.add?.("show");
        }
        try {
          const res = await compileFelicesPdfInBrowser({
            lang: curLang,
            uiLocale: state?.uiLocale || "es",
            paperFormat: paper,
            mode,
            dataLayer: dl,
            catalog: state?.catalog || null,
            workerRunner: state?.felicesWorkerRunner || null,
          });
          if (res?.pdfBytes instanceof Uint8Array && res.pdfBytes.byteLength > 0 && typeof Blob === "function" && typeof URL?.createObjectURL === "function") {
            const blobUrl = URL.createObjectURL(new Blob([res.pdfBytes], { type: "application/pdf" }));
            const a = targetDoc.createElement?.("a");
            if (a) {
              a.href = blobUrl;
              a.download = `felices-${curLang}-v2-${mode}-${paper}.pdf`;
              a.click?.();
              setTimeout(() => URL.revokeObjectURL?.(blobUrl), 60_000);
              return;
            }
          }
        } catch {
          // Fallback to Archive mirror or browser print below
        }
        const mirrorUrl = String(dlLink.getAttribute?.("data-archive-mirror") || "").trim();
        if (mirrorUrl && typeof globalThis.window?.open === "function") {
          globalThis.window.open(mirrorUrl, "_blank", "noopener");
          return;
        }
        printActivePlate();
      });
    }
  }
  const foldTrig = getEl("foldGuideTrigger", targetDoc);
  if (foldTrig && typeof foldTrig.addEventListener === "function") {
    foldTrig.addEventListener("click", () => {
      const isEnFold = String(state?.uiLocale || state?.lang || "es").toLowerCase().startsWith("en");
      let foldDlg = getEl("felicesFoldGuideDialog", targetDoc);
      if (!foldDlg && targetDoc?.createElement && targetDoc?.body?.appendChild) {
        foldDlg = targetDoc.createElement("dialog");
        foldDlg.id = "felicesFoldGuideDialog";
        foldDlg.setAttribute("aria-label", isEnFold ? "How to Print and Fold" : "Cómo Imprimir y Doblar");
        foldDlg.innerHTML =
          `<div class="modal-header">` +
          `<h3 class="modal-title">${isEnFold ? "How to Print and Fold" : "Cómo Imprimir y Doblar"}</h3>` +
          `<button type="button" class="modal-close" id="btnCloseFelicesFoldDialog" aria-label="${isEnFold ? "Close" : "Cerrar"}">✕</button>` +
          `</div>` +
          `<div class="support-dialog-body ek-stack-sm">` +
          `<p><strong>${isEnFold ? "1. Print double-sided" : "1. Imprime frente y vuelta"}</strong><br>${isEnFold ? "In your printer settings, select Double-sided flipping on the short edge." : "En tu impresora, activa «Doble cara» volteando por el borde corto."}</p>` +
          `<p><strong>${isEnFold ? "2. Fold in half" : "2. Dobla a la mitad"}</strong><br>${isEnFold ? "Stack all printed pages in order and fold them together along the center." : "Junta todas las hojas impresas en orden y pliégalas juntas por el centro."}</p>` +
          `<p><strong>${isEnFold ? "3. Staple on spine" : "3. Engrapa en el lomo"}</strong><br>${isEnFold ? "Apply 2 staples along the center fold. Ready to color!" : "Aplica 2 grapas en el pliegue central. ¡Listo para colorear!"}</p>` +
          `<button type="button" class="btn-modal-action" id="btnDismissFelicesFoldDialog">${isEnFold ? "Got it" : "Entendido"}</button>` +
          `</div>`;
        targetDoc.body.appendChild(foldDlg);
        const closeFold = () => {
          if (typeof foldDlg.close === "function") foldDlg.close();
          else foldDlg.open = false;
        };
        getEl("btnCloseFelicesFoldDialog", targetDoc)?.addEventListener?.("click", closeFold);
        getEl("btnDismissFelicesFoldDialog", targetDoc)?.addEventListener?.("click", closeFold);
      }
      if (foldDlg) {
        if (typeof foldDlg.showModal === "function") {
          try { if (!foldDlg.open) foldDlg.showModal(); } catch { foldDlg.open = true; }
        } else {
          foldDlg.open = true;
        }
      }
    });
  }
  const felPlateSel = getEl("felicesPlateSelect", targetDoc);
  const felDichaSel = getEl("felicesDichaSelect", targetDoc);
  felPlateSel?.setAttribute?.("data-selector-unified", "true");
  felDichaSel?.setAttribute?.("data-selector-unified", "true");
  if (felPlateSel && typeof felPlateSel.addEventListener === "function") {
    felPlateSel.addEventListener("change", (e) => {
      const maxPlates = Number(BIBLE_CONSTANTS?.FELICES_PLATES_COUNT) || 27;
      const pIdx = Math.max(1, Math.min(maxPlates, Number(e?.target?.value || felPlateSel.value) || 24));
      setActivePlateIndex(pIdx, targetDoc);
      if (felDichaSel && felDichaSel.value) state.activeDichaIndex = Number(felDichaSel.value) || state.activeDichaIndex || 1;
    });
  }
  if (felDichaSel && typeof felDichaSel.addEventListener === "function") {
    felDichaSel.addEventListener("change", (e) => {
      const dIdx = Math.max(1, Math.min(12, Number(e?.target?.value || felDichaSel.value) || 1));
      state.explicitPlateRequested = false;
      state.activeDichaIndex = dIdx;
      const dCoord = resolveFelicesDichaCoordinate(dIdx);
      if (dCoord) {
        state.book = dCoord.book;
        state.chapter = dCoord.chapter;
        state.verse = dCoord.verse;
        const pIdx = resolvePlateForBibleCoordinate(dCoord.book, dCoord.chapter, dCoord.verse);
        setActivePlateIndex(pIdx, targetDoc);
      }
    });
  }
  const btnFelOpenBib = getEl("btnFelicesOpenInBible", targetDoc);
  if (btnFelOpenBib && typeof btnFelOpenBib.addEventListener === "function") {
    btnFelOpenBib.addEventListener("click", async () => {
      const rawOsis =
        btnFelOpenBib.getAttribute?.("data-felices-osis") ||
        `${state.book}.${state.chapter}.${state.verse}`;
      const parsed = parseBiblicalCoordinateReference(rawOsis);
      await switchWork("biblia", targetDoc);
      if (parsed && parsed.bookCode) {
        await navigate(
          {
            book: parsed.bookCode,
            chapter: parsed.chapter || 1,
            verse: parsed.verse || 1,
          },
          targetDoc,
        );
        hydrateBookAndChapterSelectors(targetDoc);
      }
    });
  }
  for (const [closeBtnId, modalId] of [
    ["previewModalCloseBtn", "previewModal"],
    ["btnPreviewClose", "previewModal"],
    ["plateModalCloseBtn", "plateModal"],
    ["btnPlateClose", "plateModal"],
  ]) {
    const cBtn = getEl(closeBtnId, targetDoc);
    if (cBtn && typeof cBtn.addEventListener === "function") {
      cBtn.addEventListener("click", () => closeModal(modalId, targetDoc));
    }
  }
  const cPrev = getEl("carouselPrevBtn", targetDoc);
  if (cPrev && typeof cPrev.addEventListener === "function") {
    cPrev.addEventListener("click", () => prevSlide(targetDoc));
  }
  const cNext = getEl("carouselNextBtn", targetDoc);
  if (cNext && typeof cNext.addEventListener === "function") {
    cNext.addEventListener("click", () => nextSlide(targetDoc));
  }
  for (const [pillId, slideIdx] of [
    ["termPill_1", 0],
    ["termPill_2", 1],
    ["termPill_3", 2],
  ]) {
    const pEl = getEl(pillId, targetDoc);
    if (pEl && typeof pEl.addEventListener === "function") {
      pEl.addEventListener("click", () => setSlide(slideIdx, targetDoc));
    }
  }
}

// --- [boot.js] ---
// ============================================================================
// web/mostrador/boot.js — Arranque soberano del Mostrador y registro SW (SLICE-HRV-EKO-07)
// Extraído desde la costura L928-L1188 de web/mostrador.js manteniendo controlador C1 acíclico.
// ============================================================================

export function createMostradorBootstrap({ createMostradorController }) {
  function registerSovereignServiceWorker(win = typeof window !== "undefined" ? window : null) {
    try {
      const swApi = win?.navigator?.serviceWorker;
      const proto = String(win?.location?.protocol || "").toLowerCase();
      if (
        swApi &&
        typeof swApi.register === "function" &&
        (proto === "https:" || proto === "http:")
      ) {
        return swApi.register("/sw.js", { scope: "/" }).catch(() => null);
      }
    } catch {
      // Registro SW omitido en entornos sin origen HTTP(S)
    }
    return Promise.resolve(null);
  }

  /**
   * Browser bootstrap when running in a real window environment.
   */
  async function bootBrowserMostrador(
    win = typeof window !== "undefined" ? window : null,
    options = {},
  ) {
    if (!win || !win.document) return null;
    registerSovereignServiceWorker(win);
    ensureVaultHydrated().catch(() => { });
    try {
      const EPOCH = "ekovoz-r41";
      if (win.localStorage && win.localStorage.getItem("ekovoz_cache_epoch") !== EPOCH) {
        win.localStorage.setItem("ekovoz_cache_epoch", EPOCH);
        if (win.caches && typeof win.caches.keys === "function") {
          win.caches.keys().then((ks) => ks.forEach((k) => win.caches.delete(k))).catch(() => { });
        }
      }
    } catch {
      // Ignore storage/cache access restrictions in private contexts
    }
    const doc = win.document;
    doc.documentElement?.setAttribute?.("data-ekovoz-ready", "false");
    doc.body?.setAttribute?.("data-ekovoz-ready", "false");
    let savedUi = null;
    try { savedUi = win.localStorage?.getItem?.("ekovoz_ui_locale") || null; } catch { savedUi = null; }
    const navLangs = Array.isArray(win.navigator?.languages) && win.navigator.languages.length
      ? win.navigator.languages
      : (win.navigator?.language ? [win.navigator.language] : []);
    const INITIAL_UI_LOCALES = ["en", "es", "fr", "pt", "it", "id", "tr", "ru", "zh-Hans", "ja", "ko", "hi", "bn", "bn-BD", "bn-IN", "ar", "ur", "fa", "vie", "mya", "npi", "lao", "sw", "hau"];
    const negotiatedUi = negotiate(
      requestedUiLocales({ search: win.location?.search || "", savedPreference: savedUi, navigatorLanguages: navLangs }),
      INITIAL_UI_LOCALES,
      DEFAULT_LOCALE,
    );
    const route = parseInitialRouteAndLocale({
      search: win.location?.search || "",
      pathname: win.location?.pathname || "",
      defaultUi: negotiatedUi,
    });
    const initialCompassTab = String(new URLSearchParams(String(win.location?.search || "").replace(/^\?/, "")).get("compass") || "").trim().toLowerCase();
    let effectiveRefStr = route.ref;
    if (!route.refExplicit && (route.work === "evangelios" || route.blockedDraftWork === "evangelios")) {
      const bridgeWeek = route.week || route.degradedWeek;
      if (bridgeWeek) {
        const projected = projectCrossWorkCoordinate({
          fromWork: "evangelios",
          toWork: "biblia",
          weekId: bridgeWeek,
        });
        if (projected?.book) {
          effectiveRefStr = `${projected.book}.${projected.chapter || 1}.${projected.verse || 1}`;
        }
      }
    }
    const parsedRef = parseBiblicalCoordinateReference(effectiveRefStr) || {
      bookCode: "JHN",
      chapter: 1,
      verse: 1,
    };

    const controller = createMostradorController({
      doc,
      win,
      source: options.source || win.ekovozSource,
      uiLocale: route.ui,
      lang: route.lang,
      book: parsedRef.bookCode,
      chapter: parsedRef.chapter || 1,
      verse: parsedRef.verse || 1,
      edition: route.profile || "02_2col_pastoral",
      paperFormat: route.format || "a4",
      activeIntent: route.intent || options.activeIntent || "read",
      surfaceMode: options.surfaceMode || "reader",
    });
    if (route.layer) controller.state.activeLayer = route.layer;
    if (route.studioTab) controller.state.activeStudioTab = route.studioTab;
    controller.state.openStudioLayer = createLazyStudioOpener({
      state: controller.state,
      store: controller.store,
      dataLayer: controller.dataLayer,
      doc,
      transitionSheet: (...a) => controller.transitionSheet(...a),
    });

    controller.state.previewWorks = Array.isArray(route.previewWorks) ? route.previewWorks : [];
    controller.state.previewParam = String(route.previewParam || "");
    controller.state.activeWork = route.work || "biblia";
    if (route.reg) controller.state.register = route.reg;
    if (route.ortho) controller.state.orthographyProfile = route.ortho;
    if (route.format) controller.state.paperFormat = route.format;
    if (route.dose) {
      controller.state.activeDose = route.dose;
      controller.state.activeDoseScope = String(route.dose);
    }
    if (route.subtab && (route.sheet === "field" || route.sheet === "study" || route.sheet === "print")) {
      controller.state.activeSubtabBySheet = { ...(controller.state.activeSubtabBySheet || {}), [route.sheet]: route.subtab };
    }
    if (route.bridge) controller.state.bridgeLang = route.bridge;
    controller.state.explicitPlateRequested = route.plate !== null;
    if (route.plate !== null) {
      controller.state.activePlateIndex = route.plate;
      setActivePlateIndex(route.plate, doc);
    }
    if (route.dicha !== null) {
      controller.state.activeDichaIndex = route.dicha;
    }
    if (route.encounterId) controller.state.evangeliosEncounterId = route.encounterId;
    if (route.week !== null) {
      controller.state.evangeliosWeekId = route.week;
      const wkMatch = String(route.week).match(/^s?0*(\d{1,2})$/);
      const wkNum = wkMatch ? Number(wkMatch[1]) || 1 : 1;
      controller.state.evangeliosQuarter = wkNum <= 13 ? "T1" : wkNum <= 26 ? "T2" : wkNum <= 39 ? "T3" : "T4";
    }

    win.EkovozMostrador = controller;
    win.EkovozStore = {
      get activeSheet() { return controller.state.activeSheet; },
      get activeModal() { return controller.state.activeModal; },
      get activeIntent() { return controller.state.activeIntent; },
      get appearanceTheme() { return controller.state.appearanceTheme; },
      get fontFamily() { return controller.state.fontFamily; },
      get fontScale() { return controller.state.fontScale; },
      get stealthMode() { return controller.state.stealthMode; },
      ...controller.store,
      setActiveIntent: controller.setActiveIntent, setAppearanceTheme: controller.setAppearanceTheme, setStealthMode: controller.setStealthMode,
      transitionSheet: (s) => controller.transitionSheet(s, doc), countVisibleSheets: () => controller.countVisibleSheets(doc),
    };
    win.selectSovereignBibleLang = async function selectSovereignBibleLang(langCode) { await controller.navigate({ lang: langCode }, doc); };

    applyInitialSurfaceModeFromUrl({ store: controller.store, state: controller.state, search: win.location?.search || "", doc, getEl: (id, d) => (d || doc)?.getElementById?.(id) || null });
    controller.bindDomEvents(doc);
    doc.documentElement?.setAttribute?.("data-ekovoz-boot-listeners", "ready");
    if (!controller.state.userTouchedSheet && route.authRequested) {
      controller.hydrateShareAndAuditDrawer?.(doc);
      const earlyAboutBtn = doc?.getElementById?.("btnOpenAboutGuidesVerify");
      if (typeof controller.state.openAuthenticityAuditModal === "function") controller.state.openAuthenticityAuditModal(earlyAboutBtn);
    }
    try {
    controller.state._evangeliosBootDefer = route.work === "evangelios";
    await controller.setUiLocale(route.ui, doc);
    controller.state._evangeliosBootDefer = false;
    if (route.work === "evangelios" && typeof controller.state.switchWork === "function") {
      controller.state.lang = route.lang; controller.state.evangeliosLang = route.lang;
      if (route.reg) controller.state.register = route.reg;
      if (route.ortho) controller.state.orthographyProfile = route.ortho;
      if (route.format) controller.state.paperFormat = route.format;
      await controller.dataLayer?.loadCatalog?.().catch(() => null);
      controller.renderStateToDom(doc, { syncUrl: false, pushUrl: false });
      await controller.state.switchWork("evangelios", doc, { pushHistory: false });
    } else {
      const earlySheetHydration = (!controller.state.userTouchedSheet && route.sheet && route.layer !== "studio" && !route.authRequested && !initialCompassTab)
        ? controller.transitionSheet(route.sheet, doc, { mode: "open", source: "boot", expectedIntentSeq: Number(controller.state.intentSeq || 0) }).catch(() => { })
        : null;
      if (route.work && route.work !== "biblia" && typeof controller.state.switchWork === "function") await controller.state.switchWork(route.work, doc, { pushHistory: false });
      await controller.navigate({
        lang: route.lang, book: parsedRef.bookCode, chapter: parsedRef.chapter || 1, verse: parsedRef.verse || 1,
        register: route.reg || undefined, orthographyProfile: route.ortho || undefined, paperFormat: route.format || "a4",
      }, doc);
      if (earlySheetHydration) await earlySheetHydration;
      if (route.blockedDraftWork) controller.syncUrlFromState(doc, { push: false });
    }

    if (!controller.state.userTouchedSheet) {
      applyInitialSurfaceModeFromUrl({ store: controller.store, state: controller.state, search: win.location?.search || "", doc, getEl: (id, d) => (d || doc)?.getElementById?.(id) || null });
      const currentBootSeq = Number(controller.state.intentSeq || 0);
      const explicitReadIntent = new URLSearchParams(String(win.location?.search || "").replace(/^\?/, "")).get("intent") === "read";
      const bootTargetSheet = route.sheet || (controller.state.activeIntent !== "read" && !explicitReadIntent && route.layer !== "studio" ? controller.state.activeIntent : null);
      controller.state._capabilityOwners = SINGLE_OWNER_CAPABILITY_MAP;
      const intentLayer = resolveCapabilityIntentLayer(controller.state.activeIntent || "read");
      doc?.body?.setAttribute?.("data-capability-intent-hops", String(intentLayer.maxHops));
      if (route.layer === "studio" && typeof controller.state.openStudioLayer === "function") {
        await controller.state.openStudioLayer({ activeTab: route.studioTab || "observatory", redirect: true });
      } else if (route.authRequested) {
        controller.hydrateShareAndAuditDrawer?.(doc);
        const aboutBtn = doc?.getElementById?.("btnOpenAboutGuidesVerify");
        if (!doc?.getElementById?.("authenticityAuditDialog")?.open) {
          if (typeof controller.state.openAuthenticityAuditModal === "function") {
            controller.state.openAuthenticityAuditModal(aboutBtn);
          } else {
            aboutBtn?.click?.();
          }
        }
      } else if (initialCompassTab) {
        if (!doc?.getElementById?.("bibleCoordinateCompassModal")?.open) {
          doc?.getElementById?.("btnOpenCompass")?.click?.();
        }
        if (initialCompassTab === "concordance") doc?.getElementById?.("btnCompassTabConcordance")?.click?.();
        else if (initialCompassTab === "trails") doc?.getElementById?.("btnCompassTabTrails")?.click?.();
      } else if (bootTargetSheet) {
        await controller.transitionSheet(bootTargetSheet, doc, {
          mode: "open",
          source: "boot",
          expectedIntentSeq: currentBootSeq,
        });
      }
    }

    if (typeof win.addEventListener === "function") {
      win.addEventListener("popstate", async () => {
        const popRoute = parseInitialRouteAndLocale({
          search: win.location?.search || "",
          pathname: win.location?.pathname || "",
          defaultUi: controller.state.uiLocale || "en",
          defaultLang: controller.state.lang || resolveDefaultCorpusLangForUi(controller.state.uiLocale || "en"),
        });
        controller.state.previewWorks = Array.isArray(popRoute.previewWorks) ? popRoute.previewWorks : [];
        controller.state.previewParam = String(popRoute.previewParam || "");
        const popRef = parseBiblicalCoordinateReference(popRoute.ref) || {
          bookCode: controller.state.book,
          chapter: controller.state.chapter,
          verse: controller.state.verse,
        };
        controller.state.explicitPlateRequested = popRoute.plate !== null;
        if (popRoute.plate !== null) controller.state.activePlateIndex = popRoute.plate;
        if (popRoute.dicha !== null) controller.state.activeDichaIndex = popRoute.dicha;
        controller.state.evangeliosEncounterId = popRoute.encounterId || "";
        controller.state.evangeliosWeekId = popRoute.week || "";
        if (popRoute.format) controller.state.paperFormat = popRoute.format;
        if (popRoute.work === "evangelios") {
          controller.state.lang = popRoute.lang;
          controller.state.evangeliosLang = popRoute.lang;
          if (popRoute.reg) controller.state.register = popRoute.reg;
          if (popRoute.ortho) controller.state.orthographyProfile = popRoute.ortho;
          controller.renderStateToDom(doc, { syncUrl: false, pushUrl: false });
          if (controller.state.activeWork === "evangelios" && typeof controller.state.hydrateEvangeliosSection === "function") {
            await controller.state.hydrateEvangeliosSection("", popRoute.encounterId || popRoute.week || "");
          } else if (typeof controller.state.switchWork === "function") {
            await controller.state.switchWork("evangelios", doc, { pushHistory: false });
          }
        } else {
          await controller.navigate(
            {
              lang: popRoute.lang,
              book: popRef.bookCode,
              chapter: popRef.chapter || 1,
              verse: popRef.verse || 1,
              register: popRoute.reg || undefined,
              orthographyProfile: popRoute.ortho || undefined,
              paperFormat: popRoute.format || "a4",
              pushHistory: false,
            },
            doc,
          );
          if (popRoute.work && typeof controller.state.switchWork === "function") {
            await controller.state.switchWork(popRoute.work, doc, { pushHistory: false });
          }
        }
      });
    }

    } finally {
      doc.documentElement?.setAttribute?.("data-ekovoz-ready", "true");
      doc.body?.setAttribute?.("data-ekovoz-ready", "true");
    }

    return controller;
  }

  return { registerSovereignServiceWorker, bootBrowserMostrador };
}

export async function bootBrowserMostrador(win = typeof window !== "undefined" ? window : null, options = {}) {
  return createMostradorBootstrap(options).bootBrowserMostrador(win, options);
}
