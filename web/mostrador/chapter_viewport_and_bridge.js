import { FELICES_PLATE_TO_BIBLE_COORDINATE, getActivePlateIndex, resolvePlateForBibleCoordinate } from "../i18n_ui.js";
import {
  escapeHtml,
  isBookHumanVerifiedByEpistemicTier,
  isStpAtAbstentionVerse,
  renderStpAbstentionPillHtml,
  resolveRegionalBridgeLanguage21,
  renderChapterPreviewHtml,
  unpackBookEpistemicTier2Bit,
} from "./bridge_and_chapter.js";
import { STATUS } from "./data_layer.js";
import { renderAnalyticalThermometerHtml } from "./diachronic_register.js";
import { countPdfPages, extractPdfPages } from "./dosis_profiles_and_fonts.js";
import {
  resolveFontFileForLangOrScript,
  dispatchTandaWorkerJob,
  doseFilename,
  effectiveThreatClassWeb,
  locateVersePage,
  ordinalOf,
  planBimodalClientPrint,
  planDose1,
  syncDose2AndDose3LinksForActiveLang,
} from "./dosis.js";
import { decodeRfc8878RawZstdFrameJs } from "./ekpack_binary_codec.js";
import {
  FELICES_12_DICHAS_COORDINATE_MAP,
  FELICES_28_PLATES_MAP,
  parseCanonicalOtEchoRef,
  renderChapterPericopesRibbonHtml,
} from "./evangelios.js";
import { humanizeUiCopy, isRtlLocale } from "./i18n.js";
import { lookupIso639MacroRegionO1 } from "./lang_funnel.js";
import { projectChapterWithLiveOverlays } from "./mejorar.js";
import { ReverseOrthographyMap } from "./orthography_wfst.js";

// --- [cross_work_bridge.js] ---
// ============================================================================
// web/mostrador/cross_work_bridge.js — Pure Cross-Work Coordinate Bridge (C2)
// Extracted from bridge_and_chapter.js (SLICE-EKO-V3UX-17 · 0 ciclos TDZ)
// ============================================================================

const EVA_V2_ENC_COORDS = {
  "mrk-01": "MRK.1.1", "mrk-05": "MRK.4.21", "mrk-16": "MRK.10.32", "mrk-23": "MRK.15.21",
  "mat-01": "MAT.1.1", "mat-03": "MAT.5.1", "mat-09": "MAT.11.1", "mat-28": "MAT.28.1",
  "luk-01": "LUK.1.39", "luk-03": "LUK.4.1", "luk-19": "LUK.15.1", "luk-28": "LUK.24.1",
  "jhn-01": "JHN.1.1", "jhn-23": "JHN.20.1",
};
const LEGACY_WEEK_TO_ENC = {
  s01: "mrk-01", s03: "mrk-05", s06: "mrk-16", s08: "mat-03", s09: "mrk-23",
  s10: "mat-01", s11: "mat-03", s14: "mat-09", s24: "mat-28", s25: "luk-01",
  s27: "luk-03", s34: "luk-19", s40: "luk-28", s41: "jhn-01", s52: "jhn-23",
};

/**
 * Tabla biyectiva entre las 3 Obras Soberanas (`biblia`, `felices`, `evangelios`, `D5-E+` · `ARB-EKOVOZ-61`).
 */
export const CROSS_WORK_BRIDGE_TABLE = {
  beatitudesToBible: [
    { beatitudeIndex: 0, plateIndex: 1, book: "MAT", chapter: 5, verse: 3, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 1, plateIndex: 3, book: "MAT", chapter: 5, verse: 3, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 2, plateIndex: 5, book: "MAT", chapter: 5, verse: 4, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 3, plateIndex: 7, book: "MAT", chapter: 5, verse: 5, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 4, plateIndex: 9, book: "MAT", chapter: 5, verse: 6, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 5, plateIndex: 11, book: "MAT", chapter: 5, verse: 7, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 6, plateIndex: 13, book: "MAT", chapter: 5, verse: 8, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 7, plateIndex: 15, book: "MAT", chapter: 5, verse: 9, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 8, plateIndex: 17, book: "MAT", chapter: 5, verse: 10, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 9, plateIndex: 19, book: "MAT", chapter: 5, verse: 11, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 10, plateIndex: 24, book: "MAT", chapter: 5, verse: 12, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
    { beatitudeIndex: 11, plateIndex: 25, book: "MAT", chapter: 5, verse: 1, evangeliosEncounterId: "mat-03", evangeliosWeek: "s08", evangeliosQuarter: "T1" },
  ],
  evangeliosAnchors: {
    "MRK.1": { encId: "mrk-01", weekId: "s01", quarter: "T1", book: "MRK", chapter: 1, verse: 1 },
    "MRK.4": { encId: "mrk-05", weekId: "s03", quarter: "T1", book: "MRK", chapter: 4, verse: 21 },
    "MAT.5": { encId: "mat-03", weekId: "s11", quarter: "T1", book: "MAT", chapter: 5, verse: 1 },
    "LUK.15": { encId: "luk-19", weekId: "s34", quarter: "T3", book: "LUK", chapter: 15, verse: 11 },
    "JHN.1": { encId: "jhn-01", weekId: "s41", quarter: "T4", book: "JHN", chapter: 1, verse: 1 },
    "JHN.20": { encId: "jhn-23", weekId: "s52", quarter: "T4", book: "JHN", chapter: 20, verse: 19 },
  },
};

/**
 * Proyecta sin pérdida la coordenada activa al conmutar entre `biblia`, `felices` y `evangelios`
 * aceptando tanto firma de objeto único como firma posicional de 3 argumentos (`D52 / 1C+` · `ARB-EKOVOZ-64`).
 */
export function projectCrossWorkCoordinate(
  fromWorkOrObj = "biblia",
  toWorkArg = "biblia",
  currentStateArg = {},
) {
  const isObjCall =
    fromWorkOrObj !== null &&
    typeof fromWorkOrObj === "object" &&
    !Array.isArray(fromWorkOrObj);
  const currentState = isObjCall ? fromWorkOrObj : currentStateArg || {};
  const rawFrom = isObjCall ? fromWorkOrObj.fromWork : fromWorkOrObj;
  const rawTo = isObjCall ? fromWorkOrObj.toWork : toWorkArg;

  const src = ["biblia", "felices", "evangelios"].includes(String(rawFrom || "").toLowerCase())
    ? String(rawFrom).toLowerCase()
    : "biblia";
  const dst = ["biblia", "felices", "evangelios"].includes(String(rawTo || "").toLowerCase())
    ? String(rawTo).toLowerCase()
    : "biblia";

  let book = String(currentState.book || "JHN").toUpperCase();
  let chapter = Math.max(1, Number(currentState.chapter) || 1);
  let verse = Math.max(1, Number(currentState.verse) || 1);
  let plateIndex = Math.max(
    1,
    Math.min(
      28,
      Number(
        currentState.plateIndex ??
        currentState.felicesPlate ??
        getActivePlateIndex() ??
        24,
      ) || 24,
    ),
  );
  let felicesDicha = Math.max(
    1,
    Math.min(12, Number(currentState.dichaIndex ?? currentState.felicesDicha) || 11),
  );
  const rawEncInput = String(
    currentState.evangeliosEncounterId || currentState.encounterId || currentState.enc || "",
  ).trim().toLowerCase();
  const rawWeekInput = String(
    currentState.evangeliosWeekId || currentState.weekId || "",
  ).trim().toLowerCase();
  const weekNumMatch = rawWeekInput.match(/^s?0*(\d{1,2})$/);
  let evangeliosWeek = weekNumMatch
    ? `s${String(Math.max(1, Math.min(52, Number(weekNumMatch[1]) || 1))).padStart(2, "0")}`
    : "s01";
  let evangeliosEncounterId = /^(mrk|mat|luk|jhn)-\d{2}$/.test(rawEncInput)
    ? rawEncInput
    : (LEGACY_WEEK_TO_ENC[evangeliosWeek] || "mrk-01");

  const deriveQuarterForEnc = (encId, wId) => {
    if (encId.startsWith("mrk-") || encId.startsWith("mat-")) return encId.startsWith("mat-2") ? "T2" : "T1";
    if (encId.startsWith("luk-")) return "T3";
    if (encId.startsWith("jhn-")) return "T4";
    const m = String(wId || "s01").match(/^s?0*(\d{1,2})$/);
    const n = m ? Number(m[1]) || 1 : 1;
    if (n <= 13) return "T1";
    if (n <= 26) return "T2";
    if (n <= 39) return "T3";
    return "T4";
  };
  let evangeliosQuarter = String(
    currentState.evangeliosQuarter || deriveQuarterForEnc(evangeliosEncounterId, evangeliosWeek),
  );

  if (src === "felices") {
    if (currentState.dichaIndex !== undefined || currentState.felicesDicha !== undefined) {
      const dCoord = FELICES_12_DICHAS_COORDINATE_MAP[felicesDicha];
      if (dCoord) {
        book = dCoord.book;
        chapter = dCoord.chapter;
        verse = dCoord.verse;
        plateIndex = resolvePlateForBibleCoordinate(book, chapter, verse);
      }
    } else if (currentState.beatitudeIndex !== undefined) {
      const bRow = CROSS_WORK_BRIDGE_TABLE.beatitudesToBible.find(
        (r) => r.beatitudeIndex === Number(currentState.beatitudeIndex),
      );
      if (bRow) {
        book = bRow.book;
        chapter = bRow.chapter;
        verse = bRow.verse;
        plateIndex = bRow.plateIndex;
        evangeliosEncounterId = bRow.evangeliosEncounterId;
        evangeliosWeek = bRow.evangeliosWeek;
        evangeliosQuarter = bRow.evangeliosQuarter;
        felicesDicha = Math.max(1, Math.min(12, bRow.beatitudeIndex + 1));
      }
    } else {
      const compiledPlate = FELICES_28_PLATES_MAP[plateIndex];
      const pCoord = FELICES_PLATE_TO_BIBLE_COORDINATE[plateIndex];
      if (compiledPlate && (compiledPlate.anchorRef || compiledPlate.book)) {
        const parsedP = parseCanonicalOtEchoRef(
          compiledPlate.anchorRef || `${compiledPlate.book}.${compiledPlate.chapter || 1}.${compiledPlate.verse || 1}`,
        );
        book = parsedP.book;
        chapter = parsedP.chapter;
        verse = parsedP.verse;
      } else if (pCoord) {
        book = pCoord.book;
        chapter = pCoord.chapter;
        verse = pCoord.verse;
        felicesDicha = Math.max(1, Math.min(12, (Number(pCoord.beatitudeIndex) || 0) + 1));
      }
    }
    const evAnchorFel = CROSS_WORK_BRIDGE_TABLE.evangeliosAnchors[`${book}.${chapter}`];
    if (evAnchorFel) {
      evangeliosEncounterId = evAnchorFel.encId;
      evangeliosWeek = evAnchorFel.weekId;
      evangeliosQuarter = evAnchorFel.quarter;
    }
  } else if (src === "biblia") {
    if ((book === "MAT" && chapter === 5) || (book === "PSA" && chapter === 1)) {
      plateIndex = resolvePlateForBibleCoordinate(book, chapter, verse);
      const pCoord = FELICES_PLATE_TO_BIBLE_COORDINATE[plateIndex];
      if (pCoord) {
        felicesDicha = Math.max(1, Math.min(12, (Number(pCoord.beatitudeIndex) || 0) + 1));
      }
    } else {
      const matchedDicha = Object.entries(FELICES_12_DICHAS_COORDINATE_MAP).find(
        ([, d]) => d.book === book && Number(d.chapter) === chapter,
      );
      if (matchedDicha) {
        felicesDicha = Number(matchedDicha[0]) || 1;
      } else if (dst === "felices") {
        const pCoord = FELICES_PLATE_TO_BIBLE_COORDINATE[plateIndex] || {
          book: "MAT",
          chapter: 5,
          verse: 3,
          beatitudeIndex: 1,
        };
        book = pCoord.book;
        chapter = pCoord.chapter;
        verse = pCoord.verse;
        felicesDicha = Math.max(1, Math.min(12, (Number(pCoord.beatitudeIndex) || 0) + 1));
      }
    }
    const evAnchor = CROSS_WORK_BRIDGE_TABLE.evangeliosAnchors[`${book}.${chapter}`];
    if (evAnchor) {
      evangeliosEncounterId = evAnchor.encId;
      evangeliosWeek = evAnchor.weekId;
      evangeliosQuarter = evAnchor.quarter;
    } else {
      const encMatch = Object.entries(EVA_V2_ENC_COORDS).find(([, osis]) => osis.startsWith(`${book}.${chapter}.`));
      if (encMatch) {
        evangeliosEncounterId = encMatch[0];
        evangeliosQuarter = deriveQuarterForEnc(evangeliosEncounterId, evangeliosWeek);
      }
    }
  } else if (src === "evangelios") {
    const matchAnchor =
      Object.values(CROSS_WORK_BRIDGE_TABLE.evangeliosAnchors).find((a) => a.encId === evangeliosEncounterId) ||
      (!rawEncInput ? Object.values(CROSS_WORK_BRIDGE_TABLE.evangeliosAnchors).find((a) => a.weekId === evangeliosWeek) : null);
    const encOsis = EVA_V2_ENC_COORDS[evangeliosEncounterId];
    if (matchAnchor) {
      book = matchAnchor.book;
      chapter = matchAnchor.chapter;
      verse = matchAnchor.verse;
      evangeliosEncounterId = matchAnchor.encId;
      evangeliosWeek = matchAnchor.weekId;
      evangeliosQuarter = matchAnchor.quarter;
    } else if (encOsis) {
      const parsedW = parseCanonicalOtEchoRef(encOsis);
      book = parsedW.book;
      chapter = parsedW.chapter;
      verse = parsedW.verse;
      evangeliosQuarter = deriveQuarterForEnc(evangeliosEncounterId, evangeliosWeek);
    } else {
      const parsedM = parseCanonicalOtEchoRef("MRK.1.1");
      book = parsedM.book;
      chapter = parsedM.chapter;
      verse = parsedM.verse;
      evangeliosQuarter = deriveQuarterForEnc(evangeliosEncounterId, evangeliosWeek);
    }
    if (dst === "felices") {
      plateIndex = resolvePlateForBibleCoordinate(book, chapter, verse);
      const pCoord = FELICES_PLATE_TO_BIBLE_COORDINATE[plateIndex];
      if (pCoord) {
        felicesDicha = Math.max(1, Math.min(12, (Number(pCoord.beatitudeIndex) || 0) + 1));
      }
    }
  }

  return {
    fromWork: src,
    toWork: dst,
    book,
    chapter,
    verse,
    plateIndex,
    felicesPlate: plateIndex,
    felicesDicha,
    evangeliosEncounterId,
    evangeliosWeekId: evangeliosWeek,
    weekId: evangeliosWeek,
    evangeliosQuarter,
  };
}

// --- [diglossic_chapter_renderer.js] ---
// ============================================================================
// web/mostrador/diglossic_chapter_renderer.js — Costura Limpia ∂(C) = 0 (SLICE-EKO-V2G-06 / 11 / 20)
// Proyección Diglósica de 2 Estratos Progresivos (D8-V2G / ARB-EKOVOZ-97) y Clasificador Honesto Tier 0/1/2/3/4 (D2-V2G).
// - Elimina `rawMatrixRows.slice(0, 64)` (`DEBRIS-V2G-16` erradicado): proyecta el 100% de los versículos (ej. 176 en Salmo 119).
// - Elimina el disfraz `TIER_4_GMIS_CELF250` para lenguas abiertas Tier 1 (`DEBRIS-V2G-03` erradicado).
// - Garantiza 1 sola pasada DOM canónica por navegación mediante firma determinista `computeViewportRenderSignature`.
// ============================================================================

const TIER0_AUTOGRAPH_LANGS = new Set(["he", "hbo", "heb", "grc", "el"]);
const OPEN_PORTION_TIER3_LANGS = new Set(["arp", "bre", "cha"]);

const OPEN_CANONICAL_TIER1_LANGS = new Set([
  "es",
  "es-1909",
  "en",
  "ar",
  "zh-hans",
  "zh",
  "fr",
  "pt",
  "ru",
  "hi",
  "bn",
  "ur",
  "fa",
  "id",
  "tr",
  "it",
  "ja",
  "ko",
  "sw",
  "de",
]);

/**
 * Determina con honestidad epistémica si el capítulo cargado pertenece a un testigo `Tier 0` o Biblia humana abierta `Tier 1` (`D2-V2G`).
 */
export function isVerifiedCanonicalTier0Or1(langCode, navResult = null) {
  const norm = String(langCode || "").trim().toLowerCase();
  if (TIER0_AUTOGRAPH_LANGS.has(norm)) return true;
  const provTier = String(navResult?.chapter?.provenance?.sovereign_tier || "");
  if (
    navResult?.status === STATUS.READY &&
    (provTier === "tier0_autograph_witness" || provTier === "tier1_canonical_human_66")
  ) {
    return true;
  }
  return navResult?.status === STATUS.READY && OPEN_CANONICAL_TIER1_LANGS.has(norm);
}

/**
 * Resuelve la lengua puente para lectura bilingüe `62/38` o andamiaje `Tiers 2–4` (`D6-V3HIG`).
 * Respeta cualquier `.ekpack` elegido en `state.bridgeLang`/`bridgeLang` y cae a la lengua puente regional (`R01..R12`).
 */
export function resolveSelectableBridgeLang({ state = null, curLang = "es", bridgeLang = "", macroRegion = 0 } = {}) {
  const srcLower = String(curLang || state?.lang || "es").trim().toLowerCase();
  const rawOverride = String(bridgeLang || state?.bridgeLang || state?.lastBridgeLang || "").trim();
  const normOverride = rawOverride.toLowerCase() === "zh" || rawOverride.toLowerCase() === "zh-hans" || rawOverride.toLowerCase() === "cmn"
    ? "zh-Hans"
    : rawOverride;
  if (normOverride && normOverride.toLowerCase() !== srcLower) {
    return normOverride;
  }
  const o1 = lookupIso639MacroRegionO1(srcLower);
  const regional = resolveRegionalBridgeLanguage21({
    macroRegion: Number(macroRegion) || o1.macroRegionId || 1,
    lang: srcLower,
  });
  if (regional?.code && regional.code.toLowerCase() !== srcLower) {
    return regional.code;
  }
  return srcLower === "es" || srcLower === "es-1909" ? "en" : "es";
}

/**
 * Clasifica el nivel soberano real prohibiendo disfrazar lenguas humanas `Tier 1` como `TIER_4_GMIS_CELF250` (`DEBRIS-V2G-03`).
 */
export function resolveHonestSovereignTier({
  lang = "es",
  navStatus = STATUS.READY,
  provenance = null,
  catalogEntry = null,
} = {}) {
  const norm = String(lang || "").trim().toLowerCase();
  if (TIER0_AUTOGRAPH_LANGS.has(norm)) {
    return "TIER_0_AUTOGRAPH_WITNESS";
  }
  const provTier = String(provenance?.sovereign_tier || "");
  if (provTier === "tier1_canonical_human_66") {
    return "TIER_1_OPEN_CANONICAL_66";
  }
  if (provTier === "tier2_nt_human_ot_synthesized" || norm === "stp") {
    return "TIER_2_NT_PLUS_OT_SYNTH";
  }
  if (
    provTier === "tier_3_portion_ladder" ||
    provTier === "tier3a_dialectal_wfst_projection" ||
    provTier === "tier3b_mdl_atomic_batch_assisted" ||
    OPEN_PORTION_TIER3_LANGS.has(norm)
  ) {
    return "TIER_3_PORTION_LADDER";
  }
  if (OPEN_CANONICAL_TIER1_LANGS.has(norm)) {
    return navStatus === STATUS.READY
      ? "TIER_1_OPEN_CANONICAL_66"
      : "TIER_1_PACK_UNREACHABLE";
  }
  const catTier = String(catalogEntry?.sovereign_tier || "");
  if (catTier === "TIER_1_OPEN_CANONICAL_66") {
    return navStatus === STATUS.READY
      ? "TIER_1_OPEN_CANONICAL_66"
      : "TIER_1_PACK_UNREACHABLE";
  }
  if (navStatus === STATUS.UNAVAILABLE) {
    return "TIER_4_GMIS_CELF250";
  }
  return catTier || "TIER_3_PORTION_LADDER";
}

/**
 * Mapea el 100% de las filas morfosemánticas del capítulo sin truncamiento (`0` `.slice(0, 64)` — cubre 1..176 en Salmo 119).
 */
export function mapFullChapterGmisRows(rawMatrixRows = []) {
  if (!Array.isArray(rawMatrixRows) || rawMatrixRows.length === 0) return [];
  const out = new Array(rawMatrixRows.length);
  for (let i = 0; i < rawMatrixRows.length; i += 1) {
    const r = rawMatrixRows[i];
    out[i] = Array.isArray(r)
      ? {
          verse: Number(r[0]) || 1,
          c05_orig_text: r[1] ?? "∅",
          c08_morph_code: r[4] ?? "∅",
          c13_nsm_65: r[11] ?? "∅",
        }
      : r;
  }
  return out;
}

/**
 * Renderiza el Puente Diglósico en 2 estratos progresivos (`D8-V2G` / `ARB-EKOVOZ-97`, ventana sacádica de Rayner 1998 `< 8 ms`):
 * - Estrato 1 (Foveal por defecto, 2 líneas con `content-visibility: auto`): lectura limpia sin sobrecarga cognitiva.
 * - Estrato 2 (Morfológico Leipzig de 4 líneas `L1..L4` bajo demanda): expandido automáticamente en el versículo seleccionado o en `register === "estudio"`.
 */
function normalizeVersesToKeyMap(rawVerses) {
  if (!rawVerses) return {};
  if (Array.isArray(rawVerses)) {
    const out = {};
    for (let i = 0; i < rawVerses.length; i += 1) {
      const item = rawVerses[i];
      if (item && typeof item === "object") {
        const vn = Number(item.start ?? item.verse ?? i + 1);
        if (vn > 0 && item.text !== undefined) out[String(vn)] = String(item.text);
      } else if (typeof item === "string") {
        out[String(i + 1)] = item;
      }
    }
    return out;
  }
  if (typeof rawVerses === "object") return rawVerses;
  return {};
}

function formatHumanFovealGloss(rawNsm, uiLocale = "es") {
  const raw = String(rawNsm || "").trim();
  if (!raw || raw === "∅") return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const stripped = raw
    .replace(/\[[HG]\d{3,5}(?:\+[HG]\d{3,5})*\]/gi, " ")
    .replace(/(?:^|[|;]\s*)(?:CLICS3|CONCEPTICON|FUNC|SDBH|LN|MACULA|EVID|VOICE|UNIVERSAL_TRANSPARENT):[^|;]*/gi, " ")
    .replace(/\b(?:EVENT|OBJECT|STATE|RELATION|ENTITY|PROPERTY)[\s_]+[A-Z_]+\(\s*\)/gi, " ")
    .replace(/\b(?:NSM_65|PRIM):/gi, " ")
    .replace(/\b\d+(?:\.\d+|\.\.\d+|,\d+)*\b/g, " ");
  const seen = new Set();
  const cleanParts = [];
  for (const seg of stripped.split(/[|;+]+/)) {
    let piece = seg.replace(/_/g, " ").replace(/\s+/g, " ").trim();
    if (!piece || piece === "∅" || /^NONE$/i.test(piece)) continue;
    if (piece.length >= 4 && piece === piece.toUpperCase() && /[A-ZÁÉÍÓÚÜÑ]/.test(piece)) {
      piece = piece.charAt(0).toUpperCase() + piece.slice(1).toLowerCase();
    }
    const humanized = humanizeUiCopy(piece, isEn ? "en" : "es").trim();
    const key = humanized.toLowerCase();
    if (humanized && !seen.has(key)) {
      seen.add(key);
      cleanParts.push(humanized);
    }
  }
  return cleanParts.join(" · ");
}

export function renderProgressiveTwoStrataDiglossicBridge({
  lang = "stp",
  book = "GEN",
  chapter = 1,
  selectedVerse = 1,
  register = "intergeneracional",
  sovereignTier = "TIER_2_NT_PLUS_OT_SYNTH",
  macroRegion = 1,
  bridgeLang = "",
  uiLocale = "es",
  maternalVerses = {},
  bridgeVerses = {},
  gmisRows = [],
  celfPrompt = "",
} = {}) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const matMap = normalizeVersesToKeyMap(maternalVerses);
  const brMap = normalizeVersesToKeyMap(bridgeVerses);
  const cleanBook = String(book || "GEN").trim().toUpperCase();
  const cleanChap = Number(chapter) || 1;
  const selV = Math.max(1, Number(selectedVerse) || 1);
  const expandAllLeipzig = String(register || "").toLowerCase() === "estudio";
  const ntBooks = new Set([
    "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL",
    "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
  ]);
  const isNt = ntBooks.has(cleanBook);
  const o1Region = lookupIso639MacroRegionO1(lang);
  const resolvedMacroRegion =
    Number(macroRegion) >= 1 && Number(macroRegion) <= 12 && (Number(macroRegion) !== 1 || !o1Region.found)
      ? Number(macroRegion)
      : o1Region.macroRegionId;
  const explicitBridge = String(bridgeLang || "").trim();
  const bridgeSpec = resolveRegionalBridgeLanguage21({
    macroRegion: resolvedMacroRegion,
    bridgeLang: explicitBridge || (o1Region.isLusophone ? "pt" : ""),
    lang,
  });

  const gmisByVerse = new Map();
  for (const r of Array.isArray(gmisRows) ? gmisRows : []) {
    const vn = Number(r?.verse) || 1;
    if (!gmisByVerse.has(vn)) gmisByVerse.set(vn, []);
    gmisByVerse.get(vn).push(r);
  }

  const verseSet = new Set([
    ...Object.keys(matMap).map((k) => Number(k)),
    ...Object.keys(brMap).map((k) => Number(k)),
    ...Array.from(gmisByVerse.keys()),
  ]);
  const verseNums = Array.from(verseSet)
    .filter((n) => Number.isFinite(n) && n > 0)
    .sort((a, b) => a - b);
  if (verseNums.length === 0) verseNums.push(1);

  const isHumanMaternalPortion =
    sovereignTier === "TIER_0_AUTOGRAPH_WITNESS" ||
    sovereignTier === "TIER_1_OPEN_CANONICAL_66" ||
    (sovereignTier === "TIER_2_NT_PLUS_OT_SYNTH" &&
      (isNt || isBookHumanVerifiedByEpistemicTier(cleanBook, { lang, book: cleanBook }))) ||
    (sovereignTier === "TIER_3_PORTION_LADDER" && Object.keys(matMap).length > 0);

  const sealCode = isHumanMaternalPortion
    ? "VERIFIED_MATERNAL_PORTION_PLUS_BRIDGE_21"
    : sovereignTier === "TIER_4_GMIS_CELF250"
      ? "GMIS_4LINE_CELF250_SCAFFOLD_PLUS_BRIDGE_21"
      : sovereignTier === "TIER_1_PACK_UNREACHABLE"
        ? "TIER1_OPEN_PACK_OFFLINE_NOTICE"
        : "OT_INTERLINEAR_SCAFFOLD_PLUS_BRIDGE_21";

  const rowsHtml = new Array(verseNums.length);
  for (let i = 0; i < verseNums.length; i += 1) {
    const vNum = verseNums[i];
    const osis = `${cleanBook}.${cleanChap}.${vNum}`;
    const matTxt = String(matMap[String(vNum)] || "").trim();
    const brTxt = String(brMap[String(vNum)] || "").trim();
    const isExpanded = Boolean(expandAllLeipzig);

    const isSelected = vNum === selV;
    let leftCellHtml = "";
    if (String(lang || "").toLowerCase() === "stp" && !isNt && isStpAtAbstentionVerse(matTxt)) {
      leftCellHtml = `<div class="mostrador-verse bible-verse-line${isSelected ? " is-selected" : ""} diglossic-maternal-abstention" data-verse="${vNum}" data-osis="${escapeHtml(osis)}" data-maternal-stratum="ABSTENTION_ZERO_ROOTS" data-stratum="1-foveal"><sup class="diglossic-verse-sup">${vNum}</sup>&#160;${renderStpAbstentionPillHtml(osis, bridgeSpec.code)}</div>`;
    } else if (isHumanMaternalPortion && matTxt) {
      leftCellHtml = `<div class="mostrador-verse bible-verse-line${isSelected ? " is-selected" : ""} diglossic-maternal-human" data-verse="${vNum}" data-osis="${escapeHtml(osis)}" data-maternal-stratum="HUMAN_VERIFIED" data-stratum="1-foveal"><sup class="diglossic-verse-sup">${vNum}</sup>&#160;${escapeHtml(matTxt)}</div>`;
    } else {
      const vRows = gmisByVerse.get(vNum) || [];
      const l1 =
        vRows.map((x) => escapeHtml(x.c05_orig_text || x.morph || "—")).join(" · ") ||
        escapeHtml(matTxt || `— (${osis})`);
      const l2Human = humanizeUiCopy("L2 Glosa lingüística", uiLocale);
      const glossList = [];
      for (const x of vRows) {
        const cleaned = formatHumanFovealGloss(x.c13_nsm_65, uiLocale);
        if (cleaned) glossList.push(cleaned);
      }
      const fallbackGloss = isEn ? "Community translation draft" : "Borrador comunitario";
      const l3Full = glossList.join(" · ") || fallbackGloss;
      const summaryGloss =
        l3Full.length > 140
          ? `${l3Full.slice(0, 137).trimEnd()}…`
          : l3Full;
      const l3 = escapeHtml(l3Full);
      const openAttr = isExpanded ? " open" : "";
      leftCellHtml =
        `<details class="diglossic-gmis-4line" data-maternal-stratum="GMIS_SCAFFOLD" data-gmis-lines="4" data-stratum="2-leipzig"${openAttr}>` +
        `<summary class="mostrador-verse bible-verse-line${isSelected ? " is-selected" : ""} diglossic-foveal-summary" data-verse="${vNum}" data-osis="${escapeHtml(osis)}" data-stratum="1-foveal"><sup class="diglossic-verse-sup">${vNum}</sup>&#160;${escapeHtml(matTxt || summaryGloss || `[Semilla ${osis}]`)}</summary>` +
        `<div data-gmis-line="1"><strong>L1 Palabra original:</strong> ${l1}</div>` +
        `<div data-gmis-line="2"><strong>${escapeHtml(l2Human)}:</strong> Ver análisis completo en Estudio (${escapeHtml(osis)})</div>` +
        `<div data-gmis-line="3"><strong>L3 Sentido universal:</strong> ${l3}</div>` +
        `<div data-gmis-line="4"><strong>L4 Revisión comunitaria (${escapeHtml(lang)}):</strong> ${escapeHtml(celfPrompt || `Semilla de traducción para ${osis}`)}</div>` +
        `</details>`;
    }

    const rightCellHtml =
      `<div class="diglossic-bridge-21" data-bridge-lang="${escapeHtml(bridgeSpec.code)}" data-stratum="1-foveal">` +
      `<sup class="diglossic-verse-sup">${vNum}</sup>&#160;${escapeHtml(brTxt || `[Puente ${bridgeSpec.code.toUpperCase()} ${osis}]`)}` +
      `</div>`;

    rowsHtml[i] =
      `<div class="diglossic-parallel-row" data-mobile-stack="full-width" data-verse="${vNum}" data-osis="${escapeHtml(osis)}">` +
      leftCellHtml +
      rightCellHtml +
      `</div>`;
  }

  const gmisScaffoldAttr = sovereignTier === "TIER_4_GMIS_CELF250" ? ' data-gmis-scaffold="true"' : "";
  return (
    `<section class="diglossic-parallel-bridge" data-diglossic-bridge="true"${gmisScaffoldAttr} data-mobile-layout="stacked-verse-pair" data-min-cpl="38" data-progressive-strata="2" data-total-verses="${verseNums.length}" data-lang="${escapeHtml(lang)}" data-bridge-lang="${escapeHtml(bridgeSpec.code)}" data-sovereign-tier="${escapeHtml(sovereignTier)}" data-epistemic-seal="${sealCode}" data-epistemic-honesty="ZERO_SYNTHETIC_BIBLE">` +
    `<header class="diglossic-bridge-header">` +
    `<span><strong>${escapeHtml(lang.toUpperCase())}:</strong> ${isHumanMaternalPortion ? (isEn ? "Reading edition" : "Edición de lectura") : `<span data-technical-plane="true">${isEn ? "Community portion & gloss" : "Porción comunitaria y glosa"}</span>`}</span>` +
    `<span><strong>${isEn ? "Reference" : "Referencia"} (<bdi>${escapeHtml(bridgeSpec.code.toUpperCase())}</bdi>):</strong> <span data-technical-plane="true">${escapeHtml(bridgeSpec.label)}</span></span>` +
    `</header>` +
    rowsHtml.join("\n") +
    `</section>`
  );
}

/**
 * Firma determinista del estado visual del lienzo para garantizar una única escritura DOM por navegación (`D8-V2G`).
 */
export function computeViewportRenderSignature(state, effectiveLang) {
  const res = state?.lastNavResult;
  const verifiedOverlayCount =
    state?.verifiedOverlaysByOsis && typeof state.verifiedOverlaysByOsis === "object"
      ? Object.keys(state.verifiedOverlaysByOsis).length
      : 0;
  return [
    state?.book || "",
    state?.chapter || 0,
    state?.verse || 1,
    effectiveLang || "",
    state?.lang || "",
    state?.register || "",
    state?.rollMode || "",
    state?.orthographyProfile || "",
    state?.oralPorticoActive ? "1" : "0",
    state?.uiLocale || "",
    res?.status || "",
    res?.corpusRev || res?.chapter?.corpusRev || "",
    (state?.lastDiglossicBridgeHtml || "").length,
    (state?.lastMatrixFallbackHtml || "").length,
    verifiedOverlayCount,
    state?.overlayRevision || 0,
  ].join("|");
}

// --- [mostrador_viewport_dose1.js] ---
// ============================================================================
// web/mostrador/mostrador_viewport_dose1.js — Costura Limpia ∂_mut(C) = 0 (SLICE-V2D-11)
// Proyección del lienzo de lectura (#bibleVerseViewport, cintillo de perícopas, termómetro analítico,
// Pórtico Oral WASM) y dispensación de Dosis 1/2/3 extraída de web/mostrador.js (GOLD-696).
// ============================================================================

function scrollSelectedVerseIntoViewLazy(selectedEl) {
  if (!selectedEl || typeof selectedEl.scrollIntoView !== "function") return;
  const scrollSafe = () => {
    try {
      selectedEl.scrollIntoView({ block: "center", inline: "nearest", behavior: "auto" });
    } catch {
      selectedEl.scrollIntoView();
    }
  };
  if (typeof globalThis.IntersectionObserver === "function") {
    try {
      const io = new globalThis.IntersectionObserver(
        (entries) => {
          io.disconnect();
          if (entries.some((e) => !e.isIntersecting)) {
            scrollSafe();
          }
        },
        { rootMargin: "-64px 0px -60px 0px", threshold: 0.1 },
      );
      io.observe(selectedEl);
      return;
    } catch {
      // Fallback for synthetic DOM elements unsupported by native IntersectionObserver
    }
  }
  scrollSafe();
}

export function renderMostradorViewportFromState({
  state,
  dataLayer,
  i18nInstance,
  getEl,
  targetDoc,
  force = false,
}) {
  const viewport = getEl("bibleVerseViewport", targetDoc);
  if (!viewport || !state.lastNavResult) return;
  const res = state.lastNavResult;
  const effectiveLang = state.effectiveCorpusLang || state.lang;
  const renderSig = computeViewportRenderSignature(state, effectiveLang);
  const prevSig =
    typeof viewport.getAttribute === "function" ? viewport.getAttribute("data-render-sig") : "";
  if (!force && prevSig === renderSig && String(viewport.innerHTML || "").length > 0) {
    return;
  }
  const prevPasses = Number(
    (typeof viewport.getAttribute === "function" && viewport.getAttribute("data-render-pass-count")) || 0,
  );
  viewport.setAttribute("data-render-sig", renderSig);
  viewport.setAttribute("data-render-pass-count", String(prevPasses + 1));
  viewport.setAttribute("data-status", res.status);
  viewport.setAttribute("data-current-ref", `${state.book}.${state.chapter}`);
  viewport.setAttribute("data-selected-verse", String(state.verse));
  viewport.setAttribute("data-lang", effectiveLang);
  viewport.setAttribute("data-canonical-lang", state.lang);
  viewport.setAttribute("data-register", state.register);
  viewport.setAttribute("data-roll-mode", state.rollMode);

  const pericopesRibbon = getEl("bibleChapterPericopesRibbon", targetDoc);
  if (pericopesRibbon) {
    const rawRibbonHtml = String(renderChapterPericopesRibbonHtml(state.book, state.chapter, state.uiLocale || state.lang || "es") || "");
    const pericopeCount = (rawRibbonHtml.match(/data-pericope-verse=/g) || []).length;
    if (pericopeCount >= 2) {
      const isEnUi = String(state.uiLocale || state.lang || "es").toLowerCase().startsWith("en");
      pericopesRibbon.innerHTML =
        `<details class="r9-stratum-accordion">` +
        `<summary class="ek-title-sm">${isEnUi ? `Chapter sections (${pericopeCount})` : `Perícopas del capítulo (${pericopeCount})`}</summary>` +
        `<div class="ek-mt-xs">${rawRibbonHtml}</div>` +
        `</details>`;
      pericopesRibbon.hidden = false;
      pericopesRibbon.removeAttribute?.("hidden");
    } else {
      pericopesRibbon.innerHTML = "";
      pericopesRibbon.hidden = true;
    }
  }

  const packedBookTiers =
    res.provenance?.book_epistemic_tiers ||
    res.chapter?.provenance?.book_epistemic_tiers ||
    res.bookEpistemicTiers ||
    null;

  const reverseMap = new ReverseOrthographyMap(state.lang, state.orthographyProfile);
  const overlayProj =
    res.status === STATUS.READY && res.chapter
      ? projectChapterWithLiveOverlays(state, effectiveLang, res.chapter)
      : { chapterForRender: null, bannerHtml: "", activeAuthority: "" };
  viewport.setAttribute("data-active-overlay-authority", overlayProj.activeAuthority);
  state.reverseOrthoMap = reverseMap;

  // SLICE-EKO-V2H-20 + SLICE-EKO-V2I-20: Proyección XOR estricta de 1 sola vista por capítulo.
  // En `stp` (`Tier 2`), el NT humano verificado (`40_MAT..66_REV`, `book_epistemic_tiers == 0b01`)
  // se renderiza en mostrador monolingüe canónico con sello verificado; el AT (`01_GEN..39_MAL`, `0b10`)
  // se renderiza en Puente Diglósico de 2 columnas.
  const bookTierBits = unpackBookEpistemicTier2Bit(packedBookTiers, state.book);
  viewport.setAttribute(
    "data-book-epistemic-tier-bits",
    bookTierBits === null ? "auto" : String(bookTierBits),
  );
  const isHumanVerifiedBook =
    isBookHumanVerifiedByEpistemicTier(state.book, {
      ...res,
      book: state.book,
      lang: state.lang,
    }) &&
    (bookTierBits === 0 || bookTierBits === 1 || String(state.lang || "").toLowerCase() === "stp");
  let baseHtml = "";
  if (
    res.status === STATUS.READY &&
    state.lastDiglossicContext &&
    state.register !== "bilingue" &&
    !isHumanVerifiedBook
  ) {
    const dCtx = state.lastDiglossicContext;
    const diglossicOnly = renderProgressiveTwoStrataDiglossicBridge({
      lang: state.lang,
      book: state.book,
      chapter: state.chapter,
      selectedVerse: state.verse,
      register: state.register,
      sovereignTier: dCtx.sovereignTier,
      macroRegion: dCtx.macroRegion,
      bridgeLang: dCtx.bridgeCode,
      maternalVerses: overlayProj.chapterForRender?.verses || {},
      bridgeVerses: dCtx.bridgeVerses,
      gmisRows: dCtx.gmisRows,
    });
    baseHtml = `${overlayProj.bannerHtml || ""}<article class="bible-trimodal-chapter diglossic-xor-chapter" data-xor-view="diglossic" data-book="${escapeHtml(state.book)}" data-chapter="${Number(state.chapter)}" data-lang="${escapeHtml(effectiveLang)}">${diglossicOnly}</article>`;
  } else {
    baseHtml = renderChapterPreviewHtml(
      state.book,
      state.chapter,
      effectiveLang,
      overlayProj.chapterForRender,
      i18nInstance,
      {
        selectedVerse: state.verse,
        rollMode: state.rollMode,
        oralPorticoActive: state.oralPorticoActive,
        pausePeriodSelahMs: state.lastProsodyAlignment?.pausePeriodSelahMs || 650,
        register: state.register,
        bridgeChapterData: state.lastBridgeChapter,
        orthographyProfile: state.orthographyProfile,
        reverseMap,
        tokenStrongPairs: state.tokenStrongPairs || [],
        searchHighlight: state.activeSearchHighlight || "",
      },
    );
    if (overlayProj.bannerHtml) {
      baseHtml = `${overlayProj.bannerHtml}${baseHtml}`;
    }
    if (res.status !== STATUS.READY && state.lastSeBridgeBannerHtml) {
      baseHtml = `<section class="ek-se-reader-bridge" data-se-bridge-reader-banner="true">${state.lastSeBridgeBannerHtml}</section>${baseHtml}`;
    }
    if (res.status !== STATUS.READY && state.lastDiglossicBridgeHtml) {
      baseHtml += state.lastDiglossicBridgeHtml;
    }
    if (res.status === STATUS.UNAVAILABLE && state.lastMatrixFallbackHtml) {
      baseHtml += state.lastMatrixFallbackHtml;
    }
  }
  if (/data-book="(?:JOB|PSA|PRO|ECC|SNG|LAM)"/.test(baseHtml)) {
    baseHtml = baseHtml.replace(/(<\/sup>\s*)—(?=\s*<\/span>)/g, "$1").replace(/\s+—(?=\s*<\/span>)/g, "");
  }
  viewport.innerHTML = baseHtml;
  if (typeof viewport.querySelector === "function") {
    const selectedEl = viewport.querySelector(".mostrador-verse.is-selected");
    if (selectedEl) {
      scrollSelectedVerseIntoViewLazy(selectedEl);
    }
  }
}

export async function updateMostradorDoseLinks({ state, targetDoc, getEl }) {
  try {
    syncDose2AndDose3LinksForActiveLang({
      state,
      targetDoc,
      getEl,
    });
  } catch {
    // Non-fatal if DOM targets are absent in headless environment
  }
}

export async function dispenseMostradorDose1({ opts = {}, state, dataLayer }) {
  const sheets = Math.max(1, Math.min(3, Number(opts.sheets ?? state.sheets) || 1));
  const duplex = opts.duplex !== undefined ? Boolean(opts.duplex) : state.duplex;
  const edition = opts.edition || state.edition;

  const synthesizeLiveBimodalDose1 = async (blockIdHint = "bimodal-tanda-dose1", ordHint = 1) => {
    const chapterVerses = state.lastNavResult?.chapter?.verses || {};
    const dir = isRtlLocale(state.lang) ? "rtl" : "ltr";
    const maxPagesLaneA = Math.max(1, Math.min(6, sheets * (duplex ? 2 : 1)));
    const bimodal = planBimodalClientPrint({
      dose: 1,
      lang: state.lang,
      book: state.book,
      chapter: state.chapter,
      verse: state.verse,
      verses: chapterVerses,
      sheets,
      duplex,
      columns: state.columns,
      fontPt: state.fontSizePt,
      paper: state.paperFormat,
      dir,
    });
    let pdfBytes = bimodal.pdfBytes;
    try {
      const targetFontFile = resolveFontFileForLangOrScript(state.lang || "es", state.script || "");
      let wasmBytes = null;
      let fontBytes = null;
      if (typeof dataLayer?.loadBytes === "function") {
        const fontPromise =
          targetFontFile === "CharisSIL-Regular.ttf"
            ? dataLayer.loadBytes("assets/fonts/CharisSIL-Regular.ttf")
            : dataLayer.loadBytes(`packs/fonts/${targetFontFile}.zst`).then(async (zstBytes) => {
              if (!(zstBytes instanceof Uint8Array) || zstBytes.byteLength <= 16) return null;
              const playerWasm =
                dataLayer?.getHydratedWasmModule?.("ekovoz_player_wasm") ||
                (typeof dataLayer?.loadWasmModule === "function"
                  ? await dataLayer.loadWasmModule("ekovoz_player_wasm")
                  : null);
              return decodeRfc8878RawZstdFrameJs(zstBytes, playerWasm);
            });
        [wasmBytes, fontBytes] = await Promise.all([
          dataLayer.loadBytes("mostrador/ekovoz_typeset_worker.wasm"),
          fontPromise.catch(() => null),
        ]);
      }
      const workerRes = await dispatchTandaWorkerJob({
        lang: state.lang,
        script: state.script || "",
        book: state.book,
        chapter: state.chapter,
        verses: chapterVerses,
        columns: state.columns || 2,
        fontPt: state.fontSizePt || 9.5,
        paper: state.paperFormat || "a4",
        dir,
        maxPagesPerTanda: maxPagesLaneA,
        ...(wasmBytes instanceof Uint8Array ? { wasmBytes } : {}),
        ...(fontBytes instanceof Uint8Array ? { fontBytes } : {}),
      });
      if (workerRes?.pdfBytes instanceof Uint8Array && workerRes.pdfBytes.byteLength > 0) {
        pdfBytes = workerRes.pdfBytes;
      } else if (Array.isArray(workerRes?.blobParts) && workerRes.blobParts.length > 0) {
        const total = workerRes.blobParts.reduce((a, p) => a + p.byteLength, 0);
        const merged = new Uint8Array(total);
        let off = 0;
        for (const p of workerRes.blobParts) {
          merged.set(p, off);
          off += p.byteLength;
        }
        if (merged.byteLength > 0) pdfBytes = merged;
      }
    } catch {
      // Fallback to CSS Paged Media (@media print) when WASM Worker/font is unavailable (DEB-V2LB-04)
    }
    const threatClass = effectiveThreatClassWeb(state.countryIso2, state.lang);
    const filename = doseFilename({
      dose: 1,
      lang: state.lang,
      book: state.book,
      chapter: state.chapter,
      verse: state.verse,
      blockId: blockIdHint,
      blockNumber: ordHint,
      edition,
      threatClass,
      countryIso2: state.countryIso2,
      ordinal: ordHint,
    });
    const hasRealPdf = pdfBytes instanceof Uint8Array && pdfBytes.byteLength >= 8;
    const totalPages = hasRealPdf
      ? Math.max(1, countPdfPages(pdfBytes))
      : Math.max(1, Number(sheets) || 1);
    const strokeFallbackNote = hasRealPdf
      ? "Si la fuente física /F2 negrita no está embebida, /F1 aplica refuerzo vectorial PDF (q 2 Tr 0.28 w) sin degradar a latín."
      : "Impresión directa desde el navegador activa; el refuerzo vectorial /F1 aplica al exportar el PDF completo.";
    return {
      bytes: pdfBytes,
      printHtml: bimodal.printHtml,
      filename,
      threatClass,
      blockId: blockIdHint,
      pages: Array.from({ length: totalPages }, (_, i) => i + 1),
      sheetCount: sheets,
      pageCount: totalPages,
      availabilityMode: hasRealPdf ? "bimodal_client_print" : "css_paged_media_fallback",
      strokeFallbackNote,
    };
  };

  const catalog = await dataLayer.loadCatalog();
  if (!catalog || !catalog.verse_counts) {
    return synthesizeLiveBimodalDose1();
  }
  const pageIndex =
    typeof dataLayer.loadPageIndex === "function"
      ? await dataLayer.loadPageIndex(state.lang, edition)
      : null;
  if (!pageIndex) {
    return synthesizeLiveBimodalDose1();
  }

  const ordinal = ordinalOf(
    state.book,
    state.chapter,
    state.verse,
    catalog,
  );
  const loc = ordinal ? locateVersePage(pageIndex, ordinal) : null;
  if (!loc) {
    return synthesizeLiveBimodalDose1();
  }

  const blockBytes =
    typeof dataLayer.loadBlockPdf === "function"
      ? await dataLayer.loadBlockPdf(state.lang, edition, loc.blockId)
      : null;
  if (!blockBytes) {
    return synthesizeLiveBimodalDose1(loc.blockId, loc.blockIndex + 1);
  }
  const actualBlockPages = Math.max(1, countPdfPages(blockBytes));
  const clampedPageInBlock = Math.min(Math.max(1, Number(loc.pageInBlock) || 1), actualBlockPages);
  const plan = planDose1(clampedPageInBlock, sheets, duplex, actualBlockPages);

  const extractedBytes = extractPdfPages(blockBytes, plan.pages);
  const threatClass = effectiveThreatClassWeb(state.countryIso2, state.lang);
  const filename = doseFilename({
    dose: 1,
    lang: state.lang,
    book: state.book,
    chapter: state.chapter,
    verse: state.verse,
    blockId: loc.blockId,
    blockNumber: loc.blockIndex + 1,
    edition,
    threatClass,
    countryIso2: state.countryIso2,
    ordinal: loc.blockIndex,
  });

  return {
    bytes: extractedBytes,
    filename,
    threatClass,
    blockId: loc.blockId,
    pages: plan.pages,
    sheetCount: plan.sheetCount,
    pageCount: countPdfPages(extractedBytes),
    availabilityMode: "precompiled_pdf",
  };
}

export function resolveVerifiedBookCount(targetState = {}) {
  const packed =
    targetState?.lastNavResult?.provenance?.book_epistemic_tiers ||
    targetState?.lastNavResult?.chapter?.provenance?.book_epistemic_tiers ||
    targetState?.lastNavResult?.bookEpistemicTiers ||
    null;
  if (packed && typeof packed.length === "number" && packed.length >= 17) {
    let count = 0;
    for (let i = 0; i < 66; i += 1) {
      const bits = ((Number(packed[i >>> 2]) || 0) >>> ((i & 3) * 2)) & 0x03;
      if (bits === 0 || bits === 1) count += 1;
    }
    if (count > 0) return count;
  }
  const navCount = Number(
    targetState?.lastNavResult?.provenance?.canonical_books_present ||
    targetState?.lastNavResult?.chapter?.provenance?.canonical_books_present ||
    0,
  );
  if (navCount > 0 && navCount <= 66) return navCount;
  const catEntry = targetState?.activeCatalogEntry || null;
  const catCount = Number(catEntry?.canonical_books_present || catEntry?.canonicalBooksPresent || 0);
  if (catCount > 0 && catCount <= 66) return catCount;
  const sovereignTier = String(
    targetState?.lastNavResult?.provenance?.sovereign_tier ||
    targetState?.lastNavResult?.chapter?.provenance?.sovereign_tier ||
    "",
  ).toLowerCase();
  if (sovereignTier === "tier_1_canonical") {
    return 66;
  }
  return 0;
}

export function updateMostradorSealDom({ sealKey, state, i18nInstance, getEl, targetDoc }) {
  const effectiveSealKey = sealKey || state.seal || "seal.unavailable";
  state.seal = effectiveSealKey;
  const sealEl = getEl("epistemicStatusSeal", targetDoc);
  if (!sealEl) return;
  const corpusLang = String(state.effectiveCorpusLang || state.lang || "").trim().toLowerCase();
  const verifiedBookCount = resolveVerifiedBookCount(state);
  const isPartialVerified =
    effectiveSealKey === "seal.verified" &&
    verifiedBookCount > 0 &&
    verifiedBookCount < 66 &&
    !(verifiedBookCount === 27 && (corpusLang === "stp" || corpusLang === "st"));
  const displayKey =
    effectiveSealKey === "seal.verified" && (corpusLang === "stp" || corpusLang === "st")
      ? "seal.verified_nt"
      : isPartialVerified
        ? "seal.verified_portion"
        : effectiveSealKey;
  sealEl.setAttribute("data-seal", effectiveSealKey);
  sealEl.setAttribute("data-i18n", displayKey);
  if (verifiedBookCount > 0) {
    sealEl.setAttribute("data-verified-book-count", String(verifiedBookCount));
  } else if (typeof sealEl.removeAttribute === "function") {
    sealEl.removeAttribute("data-verified-book-count");
  }
  const rawLabel = i18nInstance ? i18nInstance.t(displayKey) : displayKey;
  const isEn = String(state.uiLocale || "en").toLowerCase().startsWith("en");
  const fallbackHuman =
    displayKey === "seal.verified_nt"
      ? isEn
        ? "Verified text · 27 New Testament Books"
        : "Texto verificado · 27 Libros del Nuevo Testamento"
      : isPartialVerified
        ? isEn
          ? `Verified portion · ${verifiedBookCount} Canonical ${verifiedBookCount === 1 ? "Book" : "Books"}`
          : `Porción verificada · ${verifiedBookCount} ${verifiedBookCount === 1 ? "Libro Canónico" : "Libros Canónicos"}`
        : effectiveSealKey === "seal.verified"
          ? isEn
            ? "Verified text · 66 Canonical Books"
            : "Texto verificado · 66 Libros Canónicos"
          : effectiveSealKey === "seal.draft_review"
            ? isEn
              ? "Workshop draft & verified portion · Tiers 2–4 (L1–L5 review)"
              : "Borrador de taller y porción verificada · Tiers 2–4 (revisión L1–L5)"
            : isEn
              ? "GMIS 4-line interlinear scaffold + 21st-Century Bridge"
              : "Andamiaje interlineal GMIS 4 líneas + Puente Siglo XXI";
  const hasLocalizedRawLabel =
    Boolean(rawLabel) &&
    rawLabel !== effectiveSealKey &&
    !rawLabel.startsWith("seal.");
  sealEl.textContent = isPartialVerified
    ? hasLocalizedRawLabel
      ? isEn
        ? `${rawLabel} · ${verifiedBookCount} Canonical ${verifiedBookCount === 1 ? "Book" : "Books"}`
        : `${rawLabel} · ${verifiedBookCount} ${verifiedBookCount === 1 ? "Libro Canónico" : "Libros Canónicos"}`
      : fallbackHuman
    : hasLocalizedRawLabel
      ? rawLabel
      : fallbackHuman;
  const previewHintEl = getEl("bibleLivePreviewHint", targetDoc);
  if (previewHintEl) {
    const isStpNt = verifiedBookCount === 27 || corpusLang === "stp" || corpusLang === "st";
    const effectiveBooks = isStpNt ? 27 : verifiedBookCount > 0 ? verifiedBookCount : 66;
    previewHintEl.textContent = isEn
      ? `${effectiveBooks} books · free reading & print`
      : `${effectiveBooks} libros · lectura e impresión libre`;
  }
}

export function bindBibleToyFirstInteractions({
  state,
  targetDoc,
  getEl,
  viewport,
  transitionSheet,
  navigate,
  hydrateBookAndChapterSelectors,
  books,
}) {
  const quickBar = getEl("verseQuickActionBar", targetDoc);
  const quickRefEl = getEl("verseQuickRefLabel", targetDoc);
  const hideQuickBar = () => { if (quickBar) quickBar.hidden = true; };
  if (quickBar && typeof quickBar.addEventListener === "function" && !quickBar._bound) {
    quickBar._bound = true;
    quickBar.addEventListener("click", async (ev) => {
      const btn = ev?.target?.closest ? ev.target.closest("[data-verse-quick]") : null;
      const action = btn?.getAttribute?.("data-verse-quick") || "";
      if (!action) return;
      hideQuickBar();
      if (action === "study" || action === "print" || action === "share") {
        await transitionSheet(action, targetDoc);
      }
    });
  }
  if (viewport && typeof viewport.addEventListener === "function" && !viewport._swipeBound) {
    viewport._swipeBound = true;
    let vpTouchX = 0, vpTouchY = 0;
    viewport.addEventListener("touchstart", (ev) => {
      const t = ev?.touches?.[0];
      if (!t) return;
      vpTouchX = t.clientX; vpTouchY = t.clientY;
    }, { passive: true });
    viewport.addEventListener("touchend", (ev) => {
      const t = ev?.changedTouches?.[0];
      if (!t || (!vpTouchX && !vpTouchY)) return;
      const dx = t.clientX - vpTouchX, dy = t.clientY - vpTouchY;
      vpTouchX = 0; vpTouchY = 0;
      const selText = targetDoc?.defaultView?.getSelection?.()?.toString?.() || "";
      if (selText.trim() || Math.abs(dx) < 56 || Math.abs(dx) <= Math.abs(dy) * 1.6) return;
      hideQuickBar();
      const isRtl = String(viewport.getAttribute?.("dir") || "").toLowerCase() === "rtl";
      getEl((isRtl ? dx > 0 : dx < 0) ? "btnNextChapter" : "btnPrevChapter", targetDoc)?.click?.();
    }, { passive: true });
  }
  const stageActionEl = getEl("stage-action", targetDoc);
  const winRef = targetDoc?.defaultView || (typeof window !== "undefined" ? window : null);
  const rawLocSearch = String(winRef?.location?.search || "");
  if (stageActionEl && !/[?&](?:book|ref)=/i.test(rawLocSearch) && String(state.book).toUpperCase() === "JHN" && Number(state.chapter) === 1 && Number(state.verse) === 1) {
    try {
      const savedRaw = winRef?.localStorage?.getItem?.("ekovoz_biblia_last_v1");
      const saved = savedRaw ? JSON.parse(savedRaw) : null;
      if (saved?.book && (String(saved.book).toUpperCase() !== "JHN" || Number(saved.chapter) !== 1 || Number(saved.verse) !== 1)) {
        const bm = books.find((b) => b.code === String(saved.book).toUpperCase());
        const isEnResume = String(state.uiLocale || "es").startsWith("en");
        const bName = bm ? (isEnResume ? bm.en : bm.es) : saved.book;
        const ch = Math.max(1, Number(saved.chapter) || 1);
        const vs = Math.max(1, Number(saved.verse) || 1);
        if (!getEl("btnResumeLastBible", targetDoc) && targetDoc?.createElement) {
          const wrap = targetDoc.createElement("div");
          wrap.id = "resumeLastBibleChip";
          wrap.className = "ek-row-wrap";
          const goBtn = targetDoc.createElement("button");
          goBtn.type = "button";
          goBtn.id = "btnResumeLastBible";
          goBtn.className = "uls-chip";
          goBtn.textContent = isEnResume ? `Continue at ${bName} ${ch}:${vs} →` : `Seguir en ${bName} ${ch}:${vs} →`;
          goBtn.addEventListener("click", async () => {
            wrap.hidden = true;
            await navigate({ book: String(saved.book).toUpperCase(), chapter: ch, verse: vs, ...(saved.lang ? { lang: String(saved.lang) } : {}) }, targetDoc);
            hydrateBookAndChapterSelectors(targetDoc);
          });
          const disBtn = targetDoc.createElement("button");
          disBtn.type = "button";
          disBtn.className = "uls-chip";
          disBtn.setAttribute("aria-label", isEnResume ? "Dismiss" : "Ocultar");
          disBtn.textContent = "✕";
          disBtn.addEventListener("click", () => {
            wrap.hidden = true;
            try { winRef?.localStorage?.removeItem?.("ekovoz_biblia_last_v1"); } catch {}
          });
          wrap.appendChild(goBtn);
          wrap.appendChild(disBtn);
          stageActionEl.appendChild(wrap);
        }
      }
    } catch { /* non-fatal */ }
  }
  return (vNum) => {
    if (!quickBar) return;
    if (quickRefEl) {
      const bm = books.find((b) => b.code === state.book);
      const bt = bm ? (String(state.uiLocale || "es").startsWith("en") ? bm.en : bm.es) : state.book;
      quickRefEl.textContent = `${bt} ${state.chapter}:${vNum}`;
    }
    quickBar.hidden = false;
  };
}
