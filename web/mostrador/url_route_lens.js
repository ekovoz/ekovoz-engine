// ============================================================================
// web/mostrador/url_route_lens.js — Bidirectional URL <-> Store Route Lens
// Implements GetPut/PutGet projection for work, coordinate, intent, dose,
// bilingual bridge pair, print profile, and R11 draft preview gate (`GOLD-634`).
// ============================================================================

import { UI_CATALOG_LANGUAGE_ALIASES } from "./i18n.js";
import { isWorkVisible, parsePreviewWorksParam, resolveStudioTabFromSearch, WORK_LIFECYCLE } from "./projection_contract.js";

const FELICES_N = 27;
const REGISTERED_WORK_IDS = Object.freeze(Object.keys(WORK_LIFECYCLE));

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
  const rW = g("work").toLowerCase();
  const requestedWork = REGISTERED_WORK_IDS.includes(rW)
    ? rW
    : plate || dicha
      ? "felices"
      : week || encounterId
        ? "evangelios"
        : REGISTERED_WORK_IDS.find((w) => pL.includes(w)) || "biblia";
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
  const work = REGISTERED_WORK_IDS.includes(rW) && isWorkVisible(rW, previewWorks) ? rW : "biblia";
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
