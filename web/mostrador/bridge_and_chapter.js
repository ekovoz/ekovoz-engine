import { renderProgressiveTwoStrataDiglossicBridge } from "./chapter_viewport_and_bridge.js";
import { SEED_PACKS_FALLBACK_COUNT } from "./data_layer_catalog.js";
import { STATUS } from "./data_layer.js";
import { getAll156DiachronicSubstitutionsCatalog, applySpanish21DiachronicRegister, computeAnalyticalRegisterMetrics } from "./diachronic_register.js";
import { ordinalOf, refOfOrdinal } from "./dosis.js";
import { detectContextualCulturalGlossesForVerse } from "./estudio_rosetta_and_realia.js";
import { resolveMasoreticPericopeBreaks } from "./evangelios.js";
import { formatLocalizedNumeralWeb, isRtlLocale } from "./i18n.js";
import { lookupIso639MacroRegionO1, createSingleFlightLoader, resolveHornOfAfricaOrRegionalBridge } from "./lang_funnel.js";
import { highlightSearchMatchHtml } from "./mejorar_locks_pda.js";
import {
  listOrthographyProfilesForLang,
  ReverseOrthographyMap,
  resolveCanonicalOrthoProfileId,
  resolveOrthoFamilyKey,
  resolveScriptioContinuaCodeForLang,
  segmentScriptioContinuaSyllables,
  transduceOrthographyWeb,
} from "./orthography_wfst.js";

// --- [canonical_versification.js] ---
// ============================================================================
// @ekovoz-spec[REQ-BIB-001 | D8-R44 (8A) | canonical_versification.js]
// web/mostrador/canonical_versification.js — Versificación canónica exacta (66 libros · 1,189 capítulos · 31,102 versículos)
// Generado desde web/data/catalog.json (`verse_counts` + `book_order`); sustituye las aproximaciones lineales
// `bookIdx * 470 + (ch - 1) * 24` del EcoDecoder O(1) y de los lotes atómicos BLK-0001..BLK-1245.
// ============================================================================

export const CANONICAL_BOOK_ORDER = Object.freeze(["GEN","EXO","LEV","NUM","DEU","JOS","JDG","RUT","1SA","2SA","1KI","2KI","1CH","2CH","EZR","NEH","EST","JOB","PSA","PRO","ECC","SNG","ISA","JER","LAM","EZK","DAN","HOS","JOL","AMO","OBA","JON","MIC","NAM","HAB","ZEP","HAG","ZEC","MAL","MAT","MRK","LUK","JHN","ACT","ROM","1CO","2CO","GAL","EPH","PHP","COL","1TH","2TH","1TI","2TI","TIT","PHM","HEB","JAS","1PE","2PE","1JN","2JN","3JN","JUD","REV"]);

const CANONICAL_VERSE_COUNTS = Object.freeze({
  "GEN": [31, 25, 24, 26, 32, 22, 24, 22, 29, 32, 32, 20, 18, 24, 21, 16, 27, 33, 38, 18, 34, 24, 20, 67, 34, 35, 46, 22, 35, 43, 55, 32, 20, 31, 29, 43, 36, 30, 23, 23, 57, 38, 34, 34, 28, 34, 31, 22, 33, 26],
  "EXO": [22, 25, 22, 31, 23, 30, 25, 32, 35, 29, 10, 51, 22, 31, 27, 36, 16, 27, 25, 26, 36, 31, 33, 18, 40, 37, 21, 43, 46, 38, 18, 35, 23, 35, 35, 38, 29, 31, 43, 38],
  "LEV": [17, 16, 17, 35, 19, 30, 38, 36, 24, 20, 47, 8, 59, 57, 33, 34, 16, 30, 37, 27, 24, 33, 44, 23, 55, 46, 34],
  "NUM": [54, 34, 51, 49, 31, 27, 89, 26, 23, 36, 35, 16, 33, 45, 41, 50, 13, 32, 22, 29, 35, 41, 30, 25, 18, 65, 23, 31, 40, 16, 54, 42, 56, 29, 34, 13],
  "DEU": [46, 37, 29, 49, 33, 25, 26, 20, 29, 22, 32, 32, 18, 29, 23, 22, 20, 22, 21, 20, 23, 30, 25, 22, 19, 19, 26, 68, 29, 20, 30, 52, 29, 12],
  "JOS": [18, 24, 17, 24, 15, 27, 26, 35, 27, 43, 23, 24, 33, 15, 63, 10, 18, 28, 51, 9, 45, 34, 16, 33],
  "JDG": [36, 23, 31, 24, 31, 40, 25, 35, 57, 18, 40, 15, 25, 20, 20, 31, 13, 31, 30, 48, 25],
  "RUT": [22, 23, 18, 22],
  "1SA": [28, 36, 21, 22, 12, 21, 17, 22, 27, 27, 15, 25, 23, 52, 35, 23, 58, 30, 24, 42, 15, 23, 29, 22, 44, 25, 12, 25, 11, 31, 13],
  "2SA": [27, 32, 39, 12, 25, 23, 29, 18, 13, 19, 27, 31, 39, 33, 37, 23, 29, 33, 43, 26, 22, 51, 39, 25],
  "1KI": [53, 46, 28, 34, 18, 38, 51, 66, 28, 29, 43, 33, 34, 31, 34, 34, 24, 46, 21, 43, 29, 53],
  "2KI": [18, 25, 27, 44, 27, 33, 20, 29, 37, 36, 21, 21, 25, 29, 38, 20, 41, 37, 37, 21, 26, 20, 37, 20, 30],
  "1CH": [54, 55, 24, 43, 26, 81, 40, 40, 44, 14, 47, 40, 14, 17, 29, 43, 27, 17, 19, 8, 30, 19, 32, 31, 31, 32, 34, 21, 30],
  "2CH": [17, 18, 17, 22, 14, 42, 22, 18, 31, 19, 23, 16, 22, 15, 19, 14, 19, 34, 11, 37, 20, 12, 21, 27, 28, 23, 9, 27, 36, 27, 21, 33, 25, 33, 27, 23],
  "EZR": [11, 70, 13, 24, 17, 22, 28, 36, 15, 44],
  "NEH": [11, 20, 32, 23, 19, 19, 73, 18, 38, 39, 36, 47, 31],
  "EST": [22, 23, 15, 17, 14, 14, 10, 17, 32, 3],
  "JOB": [22, 13, 26, 21, 27, 30, 21, 22, 35, 22, 20, 25, 28, 22, 35, 22, 16, 21, 29, 29, 34, 30, 17, 25, 6, 14, 23, 28, 25, 31, 40, 22, 33, 37, 16, 33, 24, 41, 30, 24, 34, 17],
  "PSA": [6, 12, 8, 8, 12, 10, 17, 9, 20, 18, 7, 8, 6, 7, 5, 11, 15, 50, 14, 9, 13, 31, 6, 10, 22, 12, 14, 9, 11, 12, 24, 11, 22, 22, 28, 12, 40, 22, 13, 17, 13, 11, 5, 26, 17, 11, 9, 14, 20, 23, 19, 9, 6, 7, 23, 13, 11, 11, 17, 12, 8, 12, 11, 10, 13, 20, 7, 35, 36, 5, 24, 20, 28, 23, 10, 12, 20, 72, 13, 19, 16, 8, 18, 12, 13, 17, 7, 18, 52, 17, 16, 15, 5, 23, 11, 13, 12, 9, 9, 5, 8, 28, 22, 35, 45, 48, 43, 13, 31, 7, 10, 10, 9, 8, 18, 19, 2, 29, 176, 7, 8, 9, 4, 8, 5, 6, 5, 6, 8, 8, 3, 18, 3, 3, 21, 26, 9, 8, 24, 13, 10, 7, 12, 15, 21, 10, 20, 14, 9, 6],
  "PRO": [33, 22, 35, 27, 23, 35, 27, 36, 18, 32, 31, 28, 25, 35, 33, 33, 28, 24, 29, 30, 31, 29, 35, 34, 28, 28, 27, 28, 27, 33, 31],
  "ECC": [18, 26, 22, 16, 20, 12, 29, 17, 18, 20, 10, 14],
  "SNG": [17, 17, 11, 16, 16, 13, 13, 14],
  "ISA": [31, 22, 26, 6, 30, 13, 25, 22, 21, 34, 16, 6, 22, 32, 9, 14, 14, 7, 25, 6, 17, 25, 18, 23, 12, 21, 13, 29, 24, 33, 9, 20, 24, 17, 10, 22, 38, 22, 8, 31, 29, 25, 28, 28, 25, 13, 15, 22, 26, 11, 23, 15, 12, 17, 13, 12, 21, 14, 21, 22, 11, 12, 19, 12, 25, 24],
  "JER": [19, 37, 25, 31, 31, 30, 34, 22, 26, 25, 23, 17, 27, 22, 21, 21, 27, 23, 15, 18, 14, 30, 40, 10, 38, 24, 22, 17, 32, 24, 40, 44, 26, 22, 19, 32, 21, 28, 18, 16, 18, 22, 13, 30, 5, 28, 7, 47, 39, 46, 64, 34],
  "LAM": [22, 22, 66, 22, 22],
  "EZK": [28, 10, 27, 17, 17, 14, 27, 18, 11, 22, 25, 28, 23, 23, 8, 63, 24, 32, 14, 49, 32, 31, 49, 27, 17, 21, 36, 26, 21, 26, 18, 32, 33, 31, 15, 38, 28, 23, 29, 49, 26, 20, 27, 31, 25, 24, 23, 35],
  "DAN": [21, 49, 30, 37, 31, 28, 28, 27, 27, 21, 45, 13],
  "HOS": [11, 23, 5, 19, 15, 11, 16, 14, 17, 15, 12, 14, 16, 9],
  "JOL": [20, 32, 21],
  "AMO": [15, 16, 15, 13, 27, 14, 17, 14, 15],
  "OBA": [21],
  "JON": [17, 10, 10, 11],
  "MIC": [16, 13, 12, 13, 15, 16, 20],
  "NAM": [15, 13, 19],
  "HAB": [17, 20, 19],
  "ZEP": [18, 15, 20],
  "HAG": [15, 23],
  "ZEC": [21, 13, 10, 14, 11, 15, 14, 23, 17, 12, 17, 14, 9, 21],
  "MAL": [14, 17, 18, 6],
  "MAT": [25, 23, 17, 25, 48, 34, 29, 34, 38, 42, 30, 50, 58, 36, 39, 28, 27, 35, 30, 34, 46, 46, 39, 51, 46, 75, 66, 20],
  "MRK": [45, 28, 35, 41, 43, 56, 37, 38, 50, 52, 33, 44, 37, 72, 47, 20],
  "LUK": [80, 52, 38, 44, 39, 49, 50, 56, 62, 42, 54, 59, 35, 35, 32, 31, 37, 43, 48, 47, 38, 71, 56, 53],
  "JHN": [51, 25, 36, 54, 47, 71, 53, 59, 41, 42, 57, 50, 38, 31, 27, 33, 26, 40, 42, 31, 25],
  "ACT": [26, 47, 26, 37, 42, 15, 60, 40, 43, 48, 30, 25, 52, 28, 41, 40, 34, 28, 41, 38, 40, 30, 35, 27, 27, 32, 44, 31],
  "ROM": [32, 29, 31, 25, 21, 23, 25, 39, 33, 21, 36, 21, 14, 23, 33, 27],
  "1CO": [31, 16, 23, 21, 13, 20, 40, 13, 27, 33, 34, 31, 13, 40, 58, 24],
  "2CO": [24, 17, 18, 18, 21, 18, 16, 24, 15, 18, 33, 21, 14],
  "GAL": [24, 21, 29, 31, 26, 18],
  "EPH": [23, 22, 21, 32, 33, 24],
  "PHP": [30, 30, 21, 23],
  "COL": [29, 23, 25, 18],
  "1TH": [10, 20, 13, 18, 28],
  "2TH": [12, 17, 18],
  "1TI": [20, 15, 16, 16, 25, 21],
  "2TI": [18, 26, 17, 22],
  "TIT": [16, 15, 15],
  "PHM": [25],
  "HEB": [14, 18, 19, 16, 14, 20, 28, 13, 28, 39, 40, 29, 25],
  "JAS": [27, 26, 18, 17, 20],
  "1PE": [25, 25, 22, 19, 14],
  "2PE": [21, 22, 18],
  "1JN": [10, 29, 24, 21, 21],
  "2JN": [13],
  "3JN": [14],
  "JUD": [25],
  "REV": [20, 29, 22, 11, 14, 17, 17, 13, 21, 11, 19, 17, 18, 20, 8, 21, 18, 24, 21, 15, 27, 21],
});

export const CANONICAL_VERSIFICATION = Object.freeze({
  book_order: CANONICAL_BOOK_ORDER,
  verse_counts: CANONICAL_VERSE_COUNTS,
});

export const CANONICAL_TOTAL_VERSES = 31102;

/** Ordinal canónico exacto 1..31,102 (`GEN 1:1 = 1`, `REV 22:21 = 31,102`) o `null` si la referencia no existe. */
export function canonicalOrdinalOf(book, chapter, verse) {
  return ordinalOf(String(book || "").toUpperCase(), Number(chapter), Number(verse), CANONICAL_VERSIFICATION);
}

/** Referencia canónica `{ book, chapter, verse }` de un ordinal 1..31,102. */
export function canonicalRefOfOrdinal(ordinal) {
  return refOfOrdinal(Number(ordinal), CANONICAL_VERSIFICATION);
}

const UBS_TRADITIONS_META = Object.freeze({
  ORG: Object.freeze({ code: "ORG", nameEs: "Texto Original (WLC/BHS · SBLGNT)", nameEn: "Original Text (WLC/BHS · SBLGNT)" }),
  LXX: Object.freeze({ code: "LXX", nameEs: "Septuaginta Griega (LXX)", nameEn: "Greek Septuagint (LXX)" }),
  VUL: Object.freeze({ code: "VUL", nameEs: "Vulgata Latina (VUL)", nameEn: "Latin Vulgate (VUL)" }),
  RSC: Object.freeze({ code: "RSC", nameEs: "Sinodal Eslava / Conservadora (RSC)", nameEn: "Slavonic / Synodal Conservative (RSC)" }),
  RSO: Object.freeze({ code: "RSO", nameEs: "Sinodal Oriental / Ortodoxa (RSO)", nameEn: "Eastern Orthodox Synodal (RSO)" }),
  ENG: Object.freeze({ code: "ENG", nameEs: "Occidental / Estándar Inglés (ENG)", nameEn: "Western / English Standard (ENG)" }),
});

function formatTradRef(book, ch, v) {
  return `${book}.${Math.max(1, ch)}.${Math.max(1, v)}`;
}

/**
 * Compara coordenadas de capítulo/versículo a través de las 6 tradiciones bicanónicas UBS
 * (`ORG`, `LXX`, `VUL`, `RSC`, `RSO`, `ENG`) usando las reglas canónicas `ubsicap_*`.
 */
export function compareUbsSixTraditions(book = "GEN", chapter = 1, verse = 1, uiLocale = "es") {
  const b = String(book || "GEN").trim().toUpperCase();
  const c = Math.max(1, Number(chapter) || 1);
  const v = Math.max(1, Number(verse) || 1);
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const baseRef = formatTradRef(b, c, v);

  let org = { ch: c, v, note: "" };
  let lxx = { ch: c, v, note: "" };
  let vul = { ch: c, v, note: "" };
  let rsc = { ch: c, v, note: "" };
  let rso = { ch: c, v, note: "" };
  const eng = { ch: c, v, note: "" };
  let regime = "ALIGNED_CANONICAL";

  if (b === "PSA") {
    if (c >= 10 && c <= 113) {
      regime = "VRS-PSA-LXX-VUL-009-113";
      lxx = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "LXX Ps 9-10 united" };
      vul = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "Vulgate follows LXX numbering" };
      rsc = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "RSC Synodal follows LXX" };
      rso = { ch: c - 1, v: c === 10 ? v + 21 : v, note: "RSO follows LXX (-1)" };
    }
    if (c >= 3 && c <= 149 && c !== 117 && c !== 119) {
      const hasSuperscriptionShift = [3, 4, 5, 6, 7, 8, 9, 12, 13, 18, 19, 20, 21, 22, 30, 31, 34, 36, 38, 39, 40, 41, 42, 44, 45, 46, 47, 48, 49, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 67, 68, 69, 70, 75, 76, 77, 80, 81, 83, 84, 85, 88, 89, 92, 102, 108, 140, 142].includes(c);
      if (hasSuperscriptionShift) {
        const delta = c === 51 || c === 52 || c === 54 || c === 60 ? 2 : 1;
        regime = regime === "ALIGNED_CANONICAL" ? "VRS-PSA-MT-SUPERSCRIPTION" : `${regime}+MT_SUPERSCRIPTION`;
        org = { ch: c, v: v + delta, note: `MT counts superscription (${delta} vv.)` };
        if (c >= 10 && c <= 113) {
          rso = { ch: c - 1, v: (c === 10 ? v + 21 : v) + delta, note: "RSO includes superscription & LXX -1" };
        }
      }
    }
  } else if (b === "GEN" && ((c === 31 && v === 55) || c === 32)) {
    regime = "VRS-GEN-31-32-MT";
    org = c === 31 ? { ch: 32, v: 1, note: "MT Gn 32:1" } : { ch: 32, v: v + 1, note: "MT +1v" };
    vul = { ch: 31, v: 55, note: "Vulgate aligned to MT split in ch. 32" };
  } else if (b === "EXO" && ((c === 21 && v >= 37) || (c === 22 && v <= 4))) {
    regime = "VRS-EXO-21-22-COVENANT";
    org = c === 22 && v === 1 ? { ch: 21, v: 37, note: "MT Ex 21:37" } : { ch: 22, v: Math.max(1, v - 1), note: "MT -1v" };
  } else if (b === "JON" && ((c === 1 && v === 17) || c === 2)) {
    regime = "VRS-JON-1-2-MT";
    org = c === 1 ? { ch: 2, v: 1, note: "MT Jonah 2:1" } : { ch: 2, v: v + 1, note: "MT +1v" };
    lxx = c === 1 ? { ch: 2, v: 1, note: "LXX Jonah 2:1" } : { ch: 2, v: v + 1, note: "LXX +1v" };
    vul = c === 1 ? { ch: 2, v: 1, note: "Vulgate Jonah 2:1" } : { ch: 2, v: v + 1, note: "VUL +1v" };
    rsc = { ch: c === 1 ? 2 : 2, v: c === 1 ? 1 : v + 1, note: "Synodal follows MT/LXX" };
    rso = { ch: c === 1 ? 2 : 2, v: c === 1 ? 1 : v + 1, note: "RSO follows MT/LXX" };
  } else if (b === "JOL" && c >= 2 && ((c === 2 && v >= 28) || c === 3)) {
    regime = "VRS-JOL-MT-CH3-4";
    if (c === 2 && v >= 28) {
      org = { ch: 3, v: v - 27, note: "MT Joel 3:1-5" };
      lxx = { ch: 3, v: v - 27, note: "LXX Joel 3" };
      vul = { ch: 2, v, note: "VUL keeps ch. 2" };
    } else if (c === 3) {
      org = { ch: 4, v, note: "MT Joel 4" };
      lxx = { ch: 4, v, note: "LXX Joel 4" };
      rso = { ch: 3, v, note: "RSO matches 3-ch Joel" };
    }
  } else if (b === "MAL" && c === 4) {
    regime = "VRS-MAL-MT-VUL-CH3-4";
    org = { ch: 3, v: v + 18, note: "MT Mal 3:19-24" };
    lxx = { ch: 3, v: v + 18, note: "LXX Mal 3:19-24" };
    vul = { ch: 4, v, note: "VUL Mal 4:1-6" };
    rsc = { ch: 4, v, note: "RSC Mal 4" };
    rso = { ch: 4, v, note: "RSO Mal 4" };
  } else if (b === "ISA" && ((c === 8 && v === 23) || (c === 9 && v <= 7))) {
    regime = "VRS-ISA-8-9-MT";
    org = c === 9 && v === 1 ? { ch: 8, v: 23, note: "MT Isa 8:23" } : { ch: 9, v: Math.max(1, v - 1), note: "MT -1v" };
  } else if (b === "ROM" && c === 16 && v >= 25) {
    regime = "VRS-UBSICAP-ROM16-14";
    rso = { ch: 14, v: v - 1, note: "Byzantine/RSO doxology at Rom 14:24-26" };
    rsc = { ch: 14, v: v - 1, note: "Slavonic/RSC doxology at Rom 14:24-26" };
  }

  const rawByCode = { ORG: org, LXX: lxx, VUL: vul, RSC: rsc, RSO: rso, ENG: eng };
  const traditions = {};
  const uniqueRefs = new Set();
  for (const [code, coords] of Object.entries(rawByCode)) {
    const r = formatTradRef(b, coords.ch, coords.v);
    uniqueRefs.add(r);
    traditions[code] = {
      code,
      label: isEn ? UBS_TRADITIONS_META[code].nameEn : UBS_TRADITIONS_META[code].nameEs,
      ref: r,
      chapter: coords.ch,
      verse: coords.v,
      divergesFromEng: r !== baseRef,
      note: coords.note || (isEn ? "Canonical match with ENG" : "Coincide con estándar ENG"),
    };
  }
  const hasDivergence = uniqueRefs.size > 1 || regime !== "ALIGNED_CANONICAL";
  const summary = hasDivergence
    ? isEn
      ? `Divergence (${regime}): ORG=${traditions.ORG.ref} · LXX=${traditions.LXX.ref} · VUL=${traditions.VUL.ref} · RSO=${traditions.RSO.ref} · ENG=${traditions.ENG.ref}`
      : `Divergencia (${regime}): ORG=${traditions.ORG.ref} · LXX=${traditions.LXX.ref} · VUL=${traditions.VUL.ref} · RSO=${traditions.RSO.ref} · ENG=${traditions.ENG.ref}`
    : isEn
      ? `Aligned across all 6 UBS traditions (${baseRef})`
      : `Alineado en las 6 tradiciones UBS (${baseRef})`;

  return {
    ref: baseRef,
    book: b,
    chapter: c,
    verse: v,
    regime,
    hasDivergence,
    summary,
    traditions,
  };
}

// --- [svg_icons.js] ---
// ============================================================================
// web/mostrador/svg_icons.js — Minimal SVG Stroke Icons (`24x24`, 1.5px, <= 1.2KB Gzip)
// Standard outline/filled variants using currentColor & aria-hidden="true" (`SLICE-OPT-B13`).
// ============================================================================

const SVG_ICON_PATHS = Object.freeze({
  book: '<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5a2.5 2.5 0 0 0-2.5 2.5z"/><path d="M8 7h8"/>',
  palette: '<circle cx="12" cy="12" r="9"/><circle cx="9" cy="10" r="1"/><circle cx="14" cy="9" r="1"/><circle cx="15" cy="14" r="1"/>',
  sun: '<path d="M12 4v2m0 12v2m-7-8H3m18 0h-2M6.3 6.3l1.4 1.4m8.6 8.6 1.4 1.4m0-11.4-1.4 1.4m-8.6 8.6-1.4 1.4"/><circle cx="12" cy="12" r="4"/>',
  print: '<path d="M6 9V4h12v5"/><rect x="4" y="9" width="16" height="8" rx="2"/><path d="M7 14h10v6H7z"/>',
  study: '<circle cx="11" cy="11" r="6"/><path d="m20 20-4.2-4.2"/><path d="M9 11h4"/>',
  share: '<path d="M12 15V4m0 0-4 4m4-4 4 4"/><path d="M5 14v5a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5"/>',
  offline: '<path d="M12 4v10m0 0-4-4m4 4 4-4"/><path d="M4 18h16"/>',
  workshop: '<path d="M4 20h4L19 9a2 2 0 0 0-4-4L4 16v4z"/>',
  data: '<ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6"/><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>',
  compass: '<circle cx="12" cy="12" r="9"/><polygon points="15 9 13 13 9 15 11 11 15 9"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  check: '<path d="M20 6 9 17l-5-5"/>',
  link: '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1.5 1.5"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1.5-1.5"/>',
  shield: '<path d="M12 3 5 6v6c0 5 3.4 8.2 7 9 3.6-.8 7-4 7-9V6l-7-3z"/>',
  layers: '<path d="m12 3 9 5-9 5-9-5 9-5z"/><path d="m3 13 9 5 9-5"/><path d="m3 17 9 5 9-5"/>',
  sliders: '<path d="M4 7h16M4 12h16M4 17h16"/><circle cx="9" cy="7" r="2"/><circle cx="15" cy="12" r="2"/><circle cx="10" cy="17" r="2"/>',
  download: '<path d="M12 3v12m0 0-4-4m4 4 4-4"/><rect x="4" y="18" width="16" height="3" rx="1"/>',
});

/**
 * Emite un SVG lineal limpio (`currentColor`, `stroke-width="1.5"`, `aria-hidden="true"`).
 */
export function svgIcon(name = "book", { filled = false, className = "ek-ico", size = 16 } = {}) {
  const inner = SVG_ICON_PATHS[name] || SVG_ICON_PATHS.book;
  const fill = filled ? "currentColor" : "none";
  return `<svg class="${className}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="${fill}" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${inner}</svg>`;
}

// --- [study_bicanonical_and_diachronic.js] ---
// ============================================================================
// web/mostrador/study_bicanonical_and_diachronic.js — Comparativa Bicanónica
// `LXX ↔ MT` + Diferencial Diacrónico `1909 vs. Actual` (`SLICE-EKO-RC19`)
// ============================================================================

function extractDiachronicWordHits(verseText = "") {
  const cleanText = String(verseText || "").trim();
  const catalog = getAll156DiachronicSubstitutionsCatalog();
  if (!cleanText) return [];
  const lower = cleanText.toLowerCase();
  const hits = [];
  for (const rule of catalog) {
    const arch = String(rule.archaic || "").trim();
    const mod = String(rule.modern || "").trim();
    if (!arch || !mod) continue;
    if (lower.includes(arch.toLowerCase()) || lower.includes(mod.toLowerCase())) {
      hits.push(rule);
    }
    if (hits.length >= 6) break;
  }
  return hits;
}

function buildBicanonicalLxxMtCardHtml({
  book = "GEN",
  chapter = 1,
  verse = 1,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const ubs = compareUbsSixTraditions(book, chapter, verse, uiLocale);
  const rows = Array.isArray(ubs?.rows) ? ubs.rows : [];
  const orgRow = rows.find((r) => r.code === "ORG") || { code: "ORG", ref: `${book}.${chapter}.${verse}`, note: "" };
  const lxxRow = rows.find((r) => r.code === "LXX") || orgRow;
  const engRow = rows.find((r) => r.code === "ENG") || orgRow;
  const diverged = lxxRow.ref !== orgRow.ref || (ubs?.regime && ubs.regime !== "ALIGNED_CANONICAL");
  const regimeBadge = diverged
    ? (isEn ? `Divergent numbering (${ubs.regime})` : `Numeración divergente (${ubs.regime})`)
    : (isEn ? "MT ↔ LXX aligned" : "MT ↔ LXX alineado");
  const traditionChips = rows
    .map(
      (r) =>
        `<span class="uls-badge" data-ubs-tradition="${escapeHtml(r.code)}"><strong>${escapeHtml(r.code)}</strong> ${escapeHtml(r.ref)}${r.note ? ` · ${escapeHtml(r.note)}` : ""}</span>`,
    )
    .join(" ");

  return (
    `<article id="studyBicanonicalLxxMtCard" class="ek-subcard ek-stack-xs" data-bicanonical-regime="${escapeHtml(ubs?.regime || "ALIGNED_CANONICAL")}" data-lxx-diverged="${diverged ? "true" : "false"}">` +
    `<div class="ek-row-between"><strong>${svgIcon("layers", { size: 14 })} ${isEn ? "Bicanonical Alignment (LXX ↔ MT)" : "Comparativa Bicanónica (LXX ↔ MT)"}</strong>` +
    `<span class="uls-badge">${escapeHtml(regimeBadge)}</span></div>` +
    `<p class="ek-meta ek-m-0">${isEn ? "Hebrew Masoretic" : "Masorético (MT)"}: <strong>${escapeHtml(orgRow.ref)}</strong> · ${isEn ? "Greek Septuagint" : "Septuaginta (LXX)"}: <strong>${escapeHtml(lxxRow.ref)}</strong> · ${isEn ? "Western" : "Occidental"}: <strong>${escapeHtml(engRow.ref)}</strong></p>` +
    `<div class="ek-row-wrap">${traditionChips}</div>` +
    `</article>`
  );
}

function buildDiachronic1909VsActualCardHtml({
  verseText = "",
  book = "GEN",
  chapter = 1,
  verse = 1,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const hits = extractDiachronicWordHits(verseText);
  const catalog = getAll156DiachronicSubstitutionsCatalog();
  const sampleRules = hits.length > 0 ? hits : catalog.slice(0, 4);
  const diffRowsHtml = sampleRules
    .map(
      (r) =>
        `<li data-diachronic-pair="${escapeHtml(`${r.archaic}=>${r.modern}`)}"><span class="ek-tag-warn">${escapeHtml(r.archaic)}</span> → <strong>${escapeHtml(r.modern)}</strong> <span class="ek-meta">(${escapeHtml(r.morphTag || `T${r.tier}`)})</span></li>`,
    )
    .join("");
  const statusCopy =
    hits.length > 0
      ? (isEn ? `${hits.length} morphological/lexical register updates matched in ${book} ${chapter}:${verse}.` : `${hits.length} relevos léxico-morfológicos detectados en ${book} ${chapter}:${verse}.`)
      : (isEn ? `No 1909 archaisms in ${book} ${chapter}:${verse}; showing active register rules (${catalog.length}).` : `Sin arcaísmos 1909 en ${book} ${chapter}:${verse}; reglas activas de registro (${catalog.length}).`);

  return (
    `<article id="studyDiachronic1909VsActualCard" class="ek-subcard ek-stack-xs" data-diachronic-matches="${hits.length}" data-diachronic-catalog="${catalog.length}">` +
    `<div class="ek-row-between"><strong>${svgIcon("sliders", { size: 14 })} ${isEn ? "1909 vs. Present Register Diff" : "Paralelo Diacrónico 1909 vs. Actual"}</strong>` +
    `<span class="uls-badge">${hits.length} / ${catalog.length}</span></div>` +
    `<p class="ek-meta ek-m-0">${escapeHtml(statusCopy)}</p>` +
    `<ul class="ek-list-compact ek-m-0">${diffRowsHtml}</ul>` +
    `</article>`
  );
}

export function renderStudyBicanonicalAndDiachronicPanelHtml({
  book = "GEN",
  chapter = 1,
  verse = 1,
  verseText = "",
  uiLocale = "es",
} = {}) {
  const bicanonHtml = buildBicanonicalLxxMtCardHtml({ book, chapter, verse, uiLocale });
  const diachronicHtml = buildDiachronic1909VsActualCardHtml({ verseText, book, chapter, verse, uiLocale });
  return (
    `<section id="studyBicanonicalDiachronicPanel" class="ek-stack-sm ek-mt-xs" data-technical-plane="true">` +
    `${bicanonHtml}${diachronicHtml}` +
    `</section>`
  );
}

// --- [bridge_and_chapter.js] ---
// ============================================================================
// web/mostrador/bridge_and_chapter.js — Pure Cross-Work Coordinate Bridge,
// Orthography Profile Transducer, Epistemic Seal & Chapter Preview Renderer
// Extracted via LCOM4 Clean Seam (D87 / D6-A++ · ARB-EKOVOZ-62, ∂_mut(C) = 0)
// ============================================================================

export const HAREL_SHEET_MAP = {
  study: {
    panelId: "bibleEasyDrawerPanel",
    buttonId: "bibleEasyDrawer",
  },
  print: {
    panelId: "biblePrintEditionsSheet",
    buttonId: "btnOpenPrintEditionsSheet",
  },
  field: {
    panelId: "bibleFieldWorkshopSheet",
    buttonId: "btnOpenFieldWorkshopSheet",
  },
  share: {
    panelId: "bibleShareAndAuditSheet",
    buttonId: "btnOpenShareAndAuditSheet",
  },
  offline: {
    panelId: "bibleOfflineLibrarySheet",
    buttonId: "btnOpenOfflineLibrarySheet",
  },
};

export const LIFE_TRAILS_ANCHORS = {
  btnTrailConsuelo: { book: "PSA", chapter: 23, verse: 1, label: "Consuelo" },
  btnTrailPaz: { book: "JHN", chapter: 14, verse: 27, label: "Paz" },
  btnTrailPerdon: { book: "LUK", chapter: 15, verse: 11, label: "Perdón" },
  btnTrailSabiduria: { book: "JAS", chapter: 1, verse: 5, label: "Sabiduría" },
  btnTrailAmor: { book: "1CO", chapter: 13, verse: 4, label: "Amor" },
  btnTrailFamilia: { book: "1CO", chapter: 13, verse: 4, label: "Familia" },
  btnTrailEsperanza: { book: "ROM", chapter: 8, verse: 28, label: "Esperanza" },
  btnTrailOracion: { book: "MAT", chapter: 6, verse: 9, label: "Oración" },
  btnTrailCreacion: { book: "GEN", chapter: 1, verse: 1, label: "Creación" },
};

export const POETIC_BOOKS = new Set(["PSA", "PRO", "JOB", "SNG", "LAM"]);
export const MULTI_ORTHO_LANGS = new Set(["stp", "aud", "quc", "nah", "bn", "bn-bd", "bn-in", "tzj", "cak", "mam", "ar", "arb", "uzn", "uz", "tzm", "kk", "ber"]);

const CORPUS_AUTONYM_LABELS = Object.freeze({
  es: "Español", "es-1909": "Español (1909)", en: "English", pt: "Português", fr: "Français",
  de: "Deutsch", it: "Italiano", ru: "Русский", ar: "العربية", fa: "فارسی", ur: "اردو",
  hi: "हिन्दी", bn: "বাংলা", "bn-bd": "বাংলা (BD)", "bn-in": "বাংলা (IN)", id: "Indonesia",
  sw: "Kiswahili", tr: "Türkçe", ja: "日本語", ko: "한국어", "zh-hans": "中文", "zh-hant": "繁體中文", he: "עברית",
  grc: "Ελληνικά", stp: "O'dam",
});

export function formatActiveCorpusBadgeText(
  langCode = "es",
  packsCount = SEED_PACKS_FALLBACK_COUNT,
  uiLocale = "es",
  opts = {},
) {
  const rawCode = String(langCode || "es").trim();
  const reg = String(opts?.register || "").trim().toLowerCase();
  const norm = rawCode.toLowerCase();
  const explicitLabel = String(opts?.langLabel || "").trim();
  const langLabel = reg === "clasica" && norm === "es"
    ? CORPUS_AUTONYM_LABELS["es-1909"]
    : (CORPUS_AUTONYM_LABELS[norm] || explicitLabel || rawCode);
  const isUiEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  if (opts?.activeWork === "felices") {
    const felLabel = Number(packsCount) >= 225 ? `${Number(packsCount)}` : "225+";
    return isUiEn ? `${langLabel} · ${felLabel} languages` : `${langLabel} · ${felLabel} idiomas`;
  }
  if (opts?.activeWork === "evangelios") {
    return isUiEn ? `${langLabel} · 253 languages` : `${langLabel} · 253 idiomas`;
  }
  const count = Number(packsCount) > 0 ? Number(packsCount) : SEED_PACKS_FALLBACK_COUNT;
  if (reg === "bilingue") {
    return isUiEn ? `${langLabel} · Bilingual · ${count} Bibles` : `${langLabel} · Bilingüe · ${count} Biblias`;
  }
  return isUiEn ? `${langLabel} · ${count} Bibles` : `${langLabel} · ${count} Biblias`;
}

export function syncOrthographyPillsVisibilityInDom({ state, targetDoc, getEl }) {
  const orthoContainer = getEl("bibleOrthographyPills", targetDoc);
  if (!orthoContainer) return;
  const familyKey = resolveOrthoFamilyKey(state.lang);
  const orthoProfiles = listOrthographyProfilesForLang(state.lang);
  const isMultiOrtho = Array.isArray(orthoProfiles) && orthoProfiles.length > 1;
  orthoContainer.hidden = !isMultiOrtho;
  orthoContainer.setAttribute("data-ortho-visible", isMultiOrtho ? "true" : "false");
  orthoContainer.setAttribute("data-ortho-family", familyKey || "none");
  orthoContainer.setAttribute("data-ortho-count", String(orthoProfiles.length));

  const activeCanonProfile = resolveCanonicalOrthoProfileId(
    familyKey || state.lang,
    state.orthographyProfile,
  );
  const pillSpecs = [
    { id: "btnOrthoInali", family: "stp", profile: "INALI_2018" },
    { id: "btnOrthoTradicional", family: "stp", profile: "ILV_1950" },
    { id: "btnOrthoFonetica", family: "stp", profile: "FONETICA_IPA" },
    { id: "btnOrthoBnBd", family: "bn", profile: "bn-BD" },
    { id: "btnOrthoBnIn", family: "bn", profile: "bn-IN" },
    { id: "btnOrthoArbTashkeel", family: "arb", profile: "TASHKEEL_STRIPPED", altProfile: "VOWELIZED" },
    { id: "btnOrthoUznCyrl", family: "uzn", profile: "CYRL", altProfile: "LATN" },
    { id: "btnOrthoTzmTfng", family: "tzm", profile: "TFNG", altProfile: "LATN" },
  ];
  for (const spec of pillSpecs) {
    const btn = getEl(spec.id, targetDoc);
    if (!btn) continue;
    const matchesFamily = Boolean(familyKey) && spec.family === familyKey;
    btn.hidden = !matchesFamily;
    const isPressed =
      matchesFamily &&
      (activeCanonProfile === spec.profile ||
        (spec.altProfile && activeCanonProfile === spec.altProfile));
    if (typeof btn.setAttribute === "function") {
      btn.setAttribute("aria-pressed", isPressed ? "true" : "false");
      btn.setAttribute("data-active-ortho-profile", activeCanonProfile);
    }
  }
}
const SUPERSCRIPT_DIGITS = {
  "0": "⁰",
  "1": "¹",
  "2": "²",
  "3": "³",
  "4": "⁴",
  "5": "⁵",
  "6": "⁶",
  "7": "⁷",
  "8": "⁸",
  "9": "⁹",
};

export function escapeHtml(value) {
  return String(value ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

export function toUnicodeSuperscript(numStr) {
  return String(numStr ?? "")
    .split("")
    .map((ch) => SUPERSCRIPT_DIGITS[ch] || ch)
    .join("");
}

export const STP_AT_ABSTENTION_MARKER =
  "⟦— stp AT: sin raíz O'dam atestiguada · ver puente es⟧";

export function isStpAtAbstentionVerse(rawText) {
  const s = String(rawText ?? "").trim();
  return s === STP_AT_ABSTENTION_MARKER || s.includes("⟦— stp AT:");
}

export function renderStpAbstentionPillHtml(osis = "", bridgeCode = "") {
  const bridgeAttr = bridgeCode
    ? ` data-bridge-lang="${escapeHtml(bridgeCode)}"`
    : "";
  const bridgeNote = bridgeCode
    ? ` <span class="stp-abstention-bridge-ref">→ ${escapeHtml(String(bridgeCode).toUpperCase())}</span>`
    : "";
  return `<span class="stp-abstention-pill" data-epistemic-state="abstention-zero-roots" data-abstention-marker="true" data-osis="${escapeHtml(osis)}"${bridgeAttr}>⏸ ${escapeHtml(STP_AT_ABSTENTION_MARKER)}${bridgeNote}</span>`;
}

/**
 * Transducción ortográfica contextual WFST real (`D1-B+`, paridad con `crates/ekovoz-core/src/orthography.rs`):
 * Preserva préstamos bíblicos (`Cristo`, `kilo`), aplica mapa confesional bengalí (`bn-BD` ↔ `bn-IN`) sin
 * prefijo literal `[bn-BD]`, soporta `arb` (`TASHKEEL_STRIPPED`), `uzn` (`CYRL` ↔ `LATN`), `tzm` (`TFNG` ↔ `LATN`)
 * y construye el `ReverseOrthographyMap` $O(1)$ hacia el Strong ID original.
 */
export function applyOrthographyProfile(text, profile = "inali", lang = "stp", options = {}) {
  const raw = String(text ?? "");
  if (!raw) return raw;
  const scriptioCode = resolveScriptioContinuaCodeForLang(lang);
  const segmentedRaw = scriptioCode
    ? segmentScriptioContinuaSyllables(raw, scriptioCode)
    : raw;

  const inferredLang =
    profile === "bn-BD" || profile === "bn-IN"
      ? "bn"
      : profile === "TASHKEEL_STRIPPED" || profile === "VOWELIZED"
        ? "arb"
        : profile === "CYRL" || profile === "LATN"
          ? resolveOrthoFamilyKey(lang) === "tzm" ? "tzm" : "uzn"
          : profile === "TFNG"
            ? "tzm"
            : lang || "stp";

  const familyKey = resolveOrthoFamilyKey(inferredLang);
  if (
    !familyKey &&
    (!profile || profile === "inali" || profile === "INALI" || profile === "INALI_2018")
  ) {
    return segmentedRaw;
  }

  const res = transduceOrthographyWeb(segmentedRaw, {
    lang: familyKey || inferredLang,
    profile,
    tokenStrongPairs: options.tokenStrongPairs || [],
  });
  if (options.reverseMapTarget && res.reverseMap) {
    for (const [surf, canon] of res.reverseMap.surfaceToCanonical.entries()) {
      const strong = res.reverseMap.resolveStrong(surf);
      options.reverseMapTarget.registerTokenPair(canon, surf, strong);
    }
  }
  if (
    familyKey === "stp" &&
    (!profile || profile === "inali" || profile === "INALI" || profile === "INALI_2018")
  ) {
    return segmentedRaw;
  }
  return res.transducedText;
}

const VERIFIED_EKPACK_HUMAN_20 = new Set([
  "es",
  "es-1909",
  "en",
  "he",
  "hbo",
  "heb",
  "grc",
  "ar",
  "bn",
  "de",
  "fa",
  "fr",
  "hi",
  "id",
  "it",
  "ja",
  "ko",
  "pt",
  "ru",
  "sw",
  "tr",
  "ur",
  "zh-hans",
  "zh",
]);

const CANONICAL_66_BOOKS_ORDER = [
  "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG", "ISA", "JER", "LAM", "EZK", "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL",
  "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
];
const CANONICAL_66_BOOK_INDEX = new Map(CANONICAL_66_BOOKS_ORDER.map((c, idx) => [c, idx]));

/**
 * Desempaqueta en O(1) los 2 bits epistémicos (`0=Tier0, 1=Tier1 Humano, 2=Tier2 Sint/Taller, 3=Tier4 Sin Texto`)
 * del arreglo de 17 bytes `book_epistemic_tiers` embebido en `Frame 0` (`SLICE-EKO-V2I-20`).
 */
export function unpackBookEpistemicTier2Bit(packed17Bytes, bookCodeOrOrd) {
  let idx = -1;
  if (typeof bookCodeOrOrd === "number" && Number.isInteger(bookCodeOrOrd)) {
    idx = bookCodeOrOrd;
  } else {
    const code = String(bookCodeOrOrd || "").trim().toUpperCase();
    if (CANONICAL_66_BOOK_INDEX.has(code)) idx = CANONICAL_66_BOOK_INDEX.get(code);
  }
  if (idx < 0 || idx >= 66) return 3;
  if (!packed17Bytes || typeof packed17Bytes.length !== "number" || packed17Bytes.length < 17) {
    return null;
  }
  const byteIdx = idx >>> 2;
  const shift = (idx & 3) * 2;
  return ((Number(packed17Bytes[byteIdx]) || 0) >>> shift) & 0x03;
}

/**
 * Determina si el libro canónico actual cuenta con texto humano verificado (`0b00` o `0b01`)
 * según `book_epistemic_tiers` (incluyendo `stp` NT `40_MAT..66_REV` y porciones `Tier 3` como `arp` `LUK`).
 */
export function isBookHumanVerifiedByEpistemicTier(bookCode, navResult = null, catalogEntry = null) {
  const cleanBook = String(bookCode || navResult?.book || navResult?.chapter?.book || "").trim().toUpperCase();
  const bookIdx = CANONICAL_66_BOOK_INDEX.has(cleanBook) ? CANONICAL_66_BOOK_INDEX.get(cleanBook) : -1;
  if (bookIdx < 0) return false;
  const packed =
    navResult?.provenance?.book_epistemic_tiers ||
    navResult?.chapter?.provenance?.book_epistemic_tiers ||
    navResult?.bookEpistemicTiers ||
    catalogEntry?.bookEpistemicTiers ||
    null;
  const bits = unpackBookEpistemicTier2Bit(packed, bookIdx);
  if (bits !== null) {
    return bits === 0 || bits === 1;
  }
  const lang = String(navResult?.lang || catalogEntry?.code || "").trim().toLowerCase();
  if (lang === "stp") {
    return bookIdx >= 39;
  }
  return false;
}

/**
 * Derives the Epistemic Seal key strictly from Frame 0 provenance and loaded chapter status.
 * Never hardcoded in HTML.
 */
export function deriveEpistemicSeal(navResult, catalogEntry = null) {
  if (!navResult || navResult.status !== STATUS.READY || !navResult.chapter) {
    return "seal.unavailable";
  }
  const verses = navResult.chapter.verses;
  if (!verses || typeof verses !== "object" || Object.keys(verses).length === 0) {
    return "seal.unavailable";
  }
  const activeBook = String(navResult.book || navResult.chapter?.book || "").trim().toUpperCase();
  const packedTiers =
    navResult.provenance?.book_epistemic_tiers ||
    navResult.chapter?.provenance?.book_epistemic_tiers ||
    navResult.bookEpistemicTiers ||
    catalogEntry?.bookEpistemicTiers ||
    null;
  if (activeBook && packedTiers && packedTiers.length >= 17) {
    const bits = unpackBookEpistemicTier2Bit(packedTiers, activeBook);
    if (bits === 0 || bits === 1) return "seal.verified";
    if (bits === 2) return "seal.draft_review";
    return "seal.unavailable";
  }
  const provTier = String(
    navResult.provenance?.sovereign_tier ||
    navResult.chapter?.provenance?.sovereign_tier ||
    catalogEntry?.sovereign_tier ||
    "",
  ).toLowerCase();
  if (
    provTier === "tier0_autograph_witness" ||
    provTier === "tier1_canonical_human_66" ||
    provTier === "tier_0_autograph_witness" ||
    provTier === "tier_1_open_canonical_66"
  ) {
    return "seal.verified";
  }
  if (provTier === "tier2_nt_human_ot_synthesized" || provTier === "tier_2_nt_plus_ot_synth") {
    if (activeBook && CANONICAL_66_BOOK_INDEX.has(activeBook) && CANONICAL_66_BOOK_INDEX.get(activeBook) >= 39) {
      return "seal.verified";
    }
    return "seal.draft_review";
  }
  if (provTier === "tier_3_portion_ladder" || provTier === "tier3a_dialectal_wfst_projection" || provTier === "tier3b_mdl_atomic_batch_assisted") {
    return "seal.verified";
  }
  const draftStatus = String(
    navResult.meta?.draft_status || catalogEntry?.draft_status || ""
  ).toLowerCase();
  if (draftStatus === "verified" || draftStatus === "canonical") {
    return "seal.verified";
  }
  if (
    draftStatus === "seed_draft" ||
    draftStatus === "draft" ||
    catalogEntry?.isDraft === true
  ) {
    return "seal.draft_review";
  }
  const lang = String(navResult.lang || "").toLowerCase();
  if (VERIFIED_EKPACK_HUMAN_20.has(lang)) {
    return "seal.verified";
  }
  return "seal.draft_review";
}

function resolvePericopeBreakSet(chapterData, verseNums, book = "GEN", chapter = 1) {
  return resolveMasoreticPericopeBreaks(book, chapter, verseNums, chapterData);
}

/**
 * Resolves in O(1) the canonical token and Strong ID (H####/G####) for a clicked word surface
 * using `ReverseOrthographyMap` and optional 14-column interlinear rows (`D1-R37`).
 */
export function lookupWordTokenStrongEntry(
  wordSurface,
  wordIndex = 0,
  reverseMap = null,
  tokenStrongPairs = []
) {
  const cleanSurface = String(wordSurface ?? "")
    .replace(/^[^\p{L}\p{N}\u0247\uA78C']+|[^\p{L}\p{N}\u0247\uA78C']+$/gu, "")
    .trim();
  let canonicalToken = cleanSurface;
  let strongId = "";

  if (reverseMap) {
    if (typeof reverseMap.lookup === "function") {
      const hit = reverseMap.lookup(cleanSurface) || reverseMap.lookup(String(wordSurface ?? "").trim());
      if (hit && typeof hit === "object") {
        canonicalToken = hit.canonical || canonicalToken;
        strongId = hit.strongId || hit.strong || "";
      } else if (typeof hit === "string" && hit) {
        canonicalToken = hit;
      }
    }
    if (!strongId && typeof reverseMap.resolveStrong === "function") {
      strongId =
        reverseMap.resolveStrong(cleanSurface) ||
        reverseMap.resolveStrong(String(wordSurface ?? "").trim()) ||
        "";
    }
    if (canonicalToken === cleanSurface && typeof reverseMap.resolveCanonical === "function") {
      canonicalToken =
        reverseMap.resolveCanonical(cleanSurface) ||
        reverseMap.resolveCanonical(String(wordSurface ?? "").trim()) ||
        cleanSurface;
    }
  }

  if (!strongId && Array.isArray(tokenStrongPairs) && tokenStrongPairs.length > 0) {
    const lowerClean = cleanSurface.toLowerCase();
    const lowerCanon = String(canonicalToken || "").toLowerCase();
    const matched =
      tokenStrongPairs.find((pair) => {
        const candidate = String(
          pair?.token || pair?.surface || pair?.c09_gloss_es || pair?.c08_gloss_en || pair?.c03_surface || ""
        )
          .trim()
          .toLowerCase();
        return candidate && (candidate === lowerClean || candidate === lowerCanon || candidate.includes(lowerClean));
      }) || tokenStrongPairs[wordIndex % tokenStrongPairs.length];
    if (matched) {
      strongId = String(matched.strongId || matched.c07_strong_id || matched.strong || "").trim();
      if (!canonicalToken && matched.token) {
        canonicalToken = String(matched.token).trim();
      }
    }
  }

  return {
    surface: cleanSurface || String(wordSurface ?? "").trim(),
    canonical: canonicalToken || cleanSurface,
    strongId: strongId || "",
    wordIndex: Math.max(0, Number(wordIndex) || 0),
  };
}

/**
 * Tokenizes ONLY the active verse (`selectedVerse`) Just-In-Time into interactive
 * `<span class="bible-word-token">` elements with O(1) Strong resolution (`D1-R37`).
 */
function renderInteractiveVerseTokensHtml(
  rawText,
  { verseNum = 1, osis = "GEN.1.1", reverseMap = null, tokenStrongPairs = [] } = {}
) {
  const source = String(rawText ?? "");
  if (!source) return "";
  const segments = source.split(/(\s+)/);
  let wordIndex = 0;
  return segments
    .map((seg) => {
      if (!seg || /^\s+$/.test(seg)) {
        return seg;
      }
      const currentIdx = wordIndex++;
      const entry = lookupWordTokenStrongEntry(seg, currentIdx, reverseMap, tokenStrongPairs);
      const strongAttr = entry.strongId
        ? ` data-strong-id="${escapeHtml(entry.strongId)}"`
        : "";
      return `<span class="bible-word-token" data-word-token="${escapeHtml(
        entry.canonical
      )}" data-word-surface="${escapeHtml(
        entry.surface
      )}" data-canonical-token="${escapeHtml(
        entry.canonical
      )}" data-word-index="${currentIdx}" data-verse="${Number(
        verseNum
      )}" data-osis="${escapeHtml(osis)}"${strongAttr}>${escapeHtml(seg)}</span>`;
    })
    .join("");
}

/**
 * Renders the chapter preview HTML from a loaded chapter object `{ verses: { "1": "..." } }`.
 * Supports continuous pericope blocks with inline selectable `.mostrador-verse` spans (`6R+`),
 * Unicode superscripts (`⁰-⁹`), 2-line dropcap on v.1, poetic stichometry, Oral Portico pauses,
 * and asymmetric 58%/42% bilingual diptych (`5R+`).
 */

/**
 * Mapa determinista de las 10 Lenguas Puente Regionales Siglo XXI (`D7-V2` + `D6-V2I`, `@req[BIB-V2-21]`):
 * `es, en, pt, fr, ru, ar, sw, hi, zh-Hans, id` alineadas `1:1` con `R01..R12` y con `packs/<code >.ekpack`.
 */
export const REGIONAL_BRIDGE_LANGUAGES_10 = {
  1: { code: "es", label: "Español Siglo XXI (Núcleo Vivo)" },
  2: { code: "en", label: "English 21st Century (Contemporary Bridge)" },
  3: { code: "fr", label: "Français Contemporain (Puente Europa Occidental)" },
  4: { code: "ru", label: "Русский Современный Мост" },
  5: { code: "ru", label: "Русский / Евразийский Мост" },
  6: { code: "ar", label: "العربية المعاصرة" },
  7: { code: "fr", label: "Français Contemporain / Sahel Bridge" },
  8: { code: "sw", label: "Kiswahili Sanifu cha Karne ya 21" },
  9: { code: "hi", label: "आधुनिक हिंदी सेतु" },
  10: { code: "zh-Hans", label: "现代中文桥接本" },
  11: { code: "id", label: "Bahasa Indonesia Abad ke-21" },
  12: { code: "en", label: "English Pacific Bridge" },
  13: { code: "pt", label: "Português Contemporâneo (Puente Lusófono · Américas)" },
  14: { code: "pt", label: "Português Contemporâneo (Puente Lusófono · Europa/África)" },
  15: { code: "pt", label: "Português Contemporâneo (Puente Lusófono · Asia-Pacífico)" },
};

let cachedVehicularBridgesSsot = null;

function applyVehicularBridgesSsot(doc) {
  if (doc && typeof doc === "object" && doc.bridges && typeof doc.bridges === "object") {
    cachedVehicularBridgesSsot = doc.bridges;
  }
  return cachedVehicularBridgesSsot;
}

const loadVehicularBridgesSingleFlight = createSingleFlightLoader(async (url, fetchImpl) => {
  if (typeof fetchImpl !== "function") return null;
  try {
    const res = await fetchImpl(url, { cache: "no-store" });
    if (!res || !res.ok) return null;
    const doc = await res.json();
    return applyVehicularBridgesSsot(doc);
  } catch {
    return null;
  }
});

export async function ensureVehicularBridgesLoaded(
  fetchImpl = globalThis.fetch,
  url = "./data/vehicular_bridges.json",
) {
  if (cachedVehicularBridgesSsot) return cachedVehicularBridgesSsot;
  const scope = typeof fetchImpl === "function" ? fetchImpl : null;
  return loadVehicularBridgesSingleFlight(url, scope);
}

export function resolveRegionalBridgeLanguage21({ macroRegion = 0, bridgeLang = "", lang = "" } = {}) {
  if (!cachedVehicularBridgesSsot && typeof globalThis.fetch === "function" && typeof globalThis.window !== "undefined") {
    void ensureVehicularBridgesLoaded();
  }
  const rawOverride = String(bridgeLang || "").trim();
  const lowerOverride = rawOverride.toLowerCase();
  const normalizedOverride =
    lowerOverride === "zh" || lowerOverride === "zh-hans" || lowerOverride === "cmn"
      ? "zh-Hans"
      : lowerOverride;
  const validCodes = new Set(["es", "en", "fr", "pt", "sw", "ar", "hi", "id", "ru", "zh-Hans", "ur", "fa"]);
  if (validCodes.has(normalizedOverride)) {
    const found = Object.values(REGIONAL_BRIDGE_LANGUAGES_10).find(
      (x) => x.code.toLowerCase() === normalizedOverride.toLowerCase(),
    );
    return found || { code: normalizedOverride, label: normalizedOverride.toUpperCase() };
  }
  const isoKey = String(lang || "").trim().toLowerCase();
  const ssotEntry = cachedVehicularBridgesSsot && isoKey ? cachedVehicularBridgesSsot[isoKey] : null;
  if (ssotEntry && ssotEntry.bridge_web_code) {
    return { code: ssotEntry.bridge_web_code, label: ssotEntry.bridge_label || ssotEntry.bridge_web_code };
  }
  const regionalFallback = resolveHornOfAfricaOrRegionalBridge(isoKey, ssotEntry);
  if (regionalFallback?.code) {
    return regionalFallback;
  }
  let resolvedRegion = Number(macroRegion) || Number(regionalFallback?.macroRegionId) || 0;
  if (lang && (resolvedRegion < 1 || resolvedRegion > 15)) {
    const o1 = lookupIso639MacroRegionO1(lang);
    if (o1.isLusophone) {
      return REGIONAL_BRIDGE_LANGUAGES_10[o1.nibble] || REGIONAL_BRIDGE_LANGUAGES_10[13];
    }
    if (o1.found) {
      resolvedRegion = o1.macroRegionId;
    }
  }
  return REGIONAL_BRIDGE_LANGUAGES_10[resolvedRegion] || REGIONAL_BRIDGE_LANGUAGES_10[1];
}

/**
 * Renderiza el Puente Paralelo Diglósico Honesto delegando en el renderizador único de
 * `diglossic_chapter_renderer.js` (`SLICE-EKO-HIG3-05` · consolidación sustractiva).
 */
export function renderDiglossicParallelBridge(opts = {}) {
  return renderProgressiveTwoStrataDiglossicBridge({
    sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH",
    expandAllLeipzig: false,
    ...opts,
  });
}

export function formatSeBridgeRecommendationChipHtml({ recommendedBridgeCode = "", uiLocale = "es" } = {}) {
  const code = String(recommendedBridgeCode || "").trim().toUpperCase();
  if (!code) return "";
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  const txt = isEn ? `Read with recommended bridge (${code})` : `Leer con idioma puente recomendado (${code})`;
  return `<button type="button" class="uls-chip" data-bridge-recommend="${escapeHtml(code.toLowerCase())}">${escapeHtml(txt)}</button>`;
}

export function renderChapterPreviewHtml(
  book,
  chapter,
  lang,
  chapterData,
  i18n = null,
  options = {}
) {
  if (!chapterData || !chapterData.verses || Object.keys(chapterData.verses).length === 0) {
    const rawMsg = i18n ? String(i18n.t("mostrador.status.unavailable") || "").trim() : "";
    const localeHint = String(i18n?.locale || i18n?.getLocale?.() || options.uiLocale || "es").toLowerCase();
    const isEs = localeHint.startsWith("es");
    const msg =
      rawMsg && rawMsg !== "mostrador.status.unavailable"
        ? rawMsg
        : isEs
          ? "Este idioma o pasaje aún no está disponible."
          : "This language or passage is not available yet.";
    const rawRetry = i18n ? String(i18n.t("mostrador.action.retry") || "").trim() : "";
    const retryLabel =
      rawRetry && rawRetry !== "mostrador.action.retry"
        ? rawRetry
        : isEs
          ? "Reintentar"
          : "Retry";
    return `<div class="mostrador-status-unavailable" data-status="unavailable"><p>${escapeHtml(
      msg
    )}</p><div class="ek-row-wrap ek-mt-sm"><button type="button" id="btnRetryNavigation" class="uls-chip" data-i18n="mostrador.action.retry">${escapeHtml(
      retryLabel
    )}</button><button type="button" id="btnOpenCelf250FromUnavailable" class="uls-chip" data-action="open-celf250-workshop">${svgIcon("workshop", { size: 14 })} Iniciar traducción de campo</button></div></div>`;
  }

  const selectedVerse = Math.max(1, Number(options.selectedVerse) || 1);
  const rollMode = options.rollMode === "roll" ? "roll" : "chapter";
  const oralPorticoActive = Boolean(options.oralPorticoActive);
  const register = String(options.register || "intergeneracional");
  const bridgeChapterData = options.bridgeChapterData || null;
  const orthoProfile = String(options.orthographyProfile || "inali");
  const searchHighlight = String(options.searchHighlight || "").trim();

  const verseNums = Object.keys(chapterData.verses)
    .map((k) => Number(k))
    .filter((n) => Number.isFinite(n) && n >= 1)
    .sort((a, b) => a - b);

  const dir = isRtlLocale(lang) ? "rtl" : "ltr";
  const isPoetic = POETIC_BOOKS.has(String(book || "").toUpperCase());
  const supHiddenAttr = rollMode === "roll" ? " hidden" : "";

  if (register === "bilingue" && bridgeChapterData && bridgeChapterData.verses) {
    const rowsHtml = [];
    for (const vNum of verseNums) {
      const rawPrimary = applyOrthographyProfile(
        String(chapterData.verses[String(vNum)] || "").trim(),
        orthoProfile,
        lang
      );
      if (!rawPrimary) continue;
      const rawBridge = String(
        bridgeChapterData.verses[String(vNum)] || rawPrimary
      ).trim();
      const locNum = formatLocalizedNumeralWeb(vNum, lang, false);
      const supNum = toUnicodeSuperscript(locNum);
      const isSelected = vNum === selectedVerse;
      const osis = `${book}.${chapter}.${vNum}`;
      const isStpAbstention =
        String(lang || "").toLowerCase() === "stp" && isStpAtAbstentionVerse(rawPrimary);
      const primaryBodyHtml = isStpAbstention
        ? renderStpAbstentionPillHtml(osis)
        : isSelected
          ? renderInteractiveVerseTokensHtml(rawPrimary, {
            verseNum: vNum,
            osis,
            reverseMap: options.reverseMap || null,
            tokenStrongPairs: options.tokenStrongPairs || [],
          })
          : highlightSearchMatchHtml(escapeHtml(rawPrimary), searchHighlight);
      const bridgeLangCode = String(bridgeChapterData.lang || options.bridgeLang || "es");
      const bridgeDir = isRtlLocale(bridgeLangCode) ? "rtl" : "ltr";
      rowsHtml.push(
        `<div class="mostrador-diptych-row" data-verse="${vNum}" data-osis="${escapeHtml(
          osis
        )}"><span class="mostrador-verse bible-verse-line${isSelected ? " is-selected" : ""
        }" data-verse="${vNum}" data-osis="${escapeHtml(
          osis
        )}" lang="${escapeHtml(lang)}" dir="${dir}"><sup class="bible-v-sup"${supHiddenAttr}>${escapeHtml(
          supNum
        )}</sup> <bdi dir="${dir}" lang="${escapeHtml(lang)}">${primaryBodyHtml}</bdi></span><span class="mostrador-verse-bridge" data-verse="${vNum}" lang="${escapeHtml(bridgeLangCode)}" dir="${bridgeDir}"><bdi dir="${bridgeDir}">${escapeHtml(
          rawBridge
        )}</bdi></span></div>`
      );
    }
    const diglossicHtml = options.diglossicBridge ? renderDiglossicParallelBridge({ lang, book, chapter, uiLocale: options.uiLocale || i18n?.locale || "es", ...(typeof options.diglossicBridge === "object" ? options.diglossicBridge : {}) }) : "";
    return `<article class="bible-trimodal-chapter mostrador-bilingue-diptych" data-book="${escapeHtml(
      book
    )}" data-chapter="${Number(chapter)}" data-lang="${escapeHtml(
      lang
    )}" data-register="bilingue" data-roll-mode="${rollMode}" dir="${dir}">${rowsHtml.join(
      "\n"
    )}${diglossicHtml}</article>`;
  }

  const breakMap = resolvePericopeBreakSet(chapterData, verseNums, book, chapter);
  const blocks = [];
  let currentBlockKind = "petuhah";
  let currentSpans = [];
  const allRenderedVersesText = [];
  const reverseMapTarget =
    options.reverseMap instanceof ReverseOrthographyMap
      ? options.reverseMap
      : new ReverseOrthographyMap(lang, orthoProfile);
  const scriptioCode = resolveScriptioContinuaCodeForLang(lang);

  for (const vNum of verseNums) {
    let rawText = applyOrthographyProfile(
      String(chapterData.verses[String(vNum)] || "").trim(),
      orthoProfile,
      lang,
      {
        reverseMapTarget,
        tokenStrongPairs: options.tokenStrongPairs || [],
      }
    );
    if (!rawText) continue;
    if (String(lang || "").toLowerCase() === "es" && register === "intergeneracional") {
      rawText = applySpanish21DiachronicRegister(rawText).modernizedText;
    }
    allRenderedVersesText.push(rawText);

    if (breakMap.has(vNum) && currentSpans.length > 0) {
      if (oralPorticoActive) {
        const pausePeriodMs = Math.max(250, Number(options.pausePeriodSelahMs) || 650);
        currentSpans.push(
          `<span class="mostrador-oral-pause prosodic-pause-cue" data-pause-period-ms="${pausePeriodMs}" role="note" aria-label="Pausa silenciosa 3 segundos"></span>`
        );
      }
      const masoreticSymbol = currentBlockKind === "petuhah" ? "פ" : "ס";
      const pageNum = blocks.length + 1;
      if (pageNum > 1 && pageNum % 2 === 0) {
        blocks.push(`<div class="mostrador-page-landmark" data-page-landmark="p${pageNum}" aria-hidden="true"><span>§ ${pageNum}</span></div>`);
      }
      blocks.push(
        `<div class="mostrador-pericope-block${isPoetic ? " mostrador-poetic-stichometry" : ""
        }" data-break-kind="${escapeHtml(currentBlockKind)}" data-masoretic-marker="${masoreticSymbol}">${currentSpans.join(" ")}</div>`
      );
      currentBlockKind = breakMap.get(vNum) || "setumah";
      currentSpans = [];
    }

    const locNum = formatLocalizedNumeralWeb(vNum, lang, false);
    const supNum = toUnicodeSuperscript(locNum);
    const isSelected = vNum === selectedVerse;
    const osis = `${book}.${chapter}.${vNum}`;

    const isStpAbstention =
      String(lang || "").toLowerCase() === "stp" && isStpAtAbstentionVerse(rawText);
    const renderedBody = isStpAbstention
      ? renderStpAbstentionPillHtml(osis)
      : isSelected
        ? renderInteractiveVerseTokensHtml(rawText, {
          verseNum: vNum,
          osis,
          reverseMap: reverseMapTarget,
          tokenStrongPairs: options.tokenStrongPairs || [],
        })
        : highlightSearchMatchHtml(escapeHtml(rawText), searchHighlight);
    const dropcapClass = vNum === 1 ? " bible-chapter-dropcap" : "";

    currentSpans.push(
      `<span class="mostrador-verse bible-verse-line${isSelected ? " is-selected" : ""
      }" data-verse="${vNum}" data-osis="${escapeHtml(
        osis
      )}"><sup class="bible-v-sup mostrador-verse-num${dropcapClass}"${supHiddenAttr}>${escapeHtml(
        supNum
      )}</sup> ${renderedBody}</span>`
    );
  }

  if (currentSpans.length > 0) {
    if (oralPorticoActive) {
      const pausePeriodMs = Math.max(250, Number(options.pausePeriodSelahMs) || 650);
      currentSpans.push(
        `<span class="mostrador-oral-pause prosodic-pause-cue" data-pause-period-ms="${pausePeriodMs}" role="note" aria-label="Pausa silenciosa 3 segundos"></span>`
      );
    }
    const masoreticSymbol = currentBlockKind === "petuhah" ? "פ" : "ס";
    blocks.push(
      `<div class="mostrador-pericope-block${isPoetic ? " mostrador-poetic-stichometry" : ""
      }" data-break-kind="${escapeHtml(currentBlockKind)}" data-masoretic-marker="${masoreticSymbol}">${currentSpans.join(" ")}</div>`
    );
  }

  const regMetrics = computeAnalyticalRegisterMetrics(
    allRenderedVersesText.join(" "),
    `${book}.${chapter}.${selectedVerse}`,
  );
  const selectedRawVerseText = String(chapterData.verses[String(selectedVerse)] || "");
  const contextualGlosses = detectContextualCulturalGlossesForVerse(selectedRawVerseText);
  const contextualGlossBannerHtml =
    contextualGlosses.length > 0
      ? `<aside id="activeVerseCulturalGlossBanner" class="cultural-gloss-canvas-banner" data-cultural-gloss-count="${contextualGlosses.length}">` +
      contextualGlosses
        .map(
          (g) =>
            `<span data-cultural-gloss-term="${escapeHtml(g.term)}">🏺 <strong>${escapeHtml(g.term)}</strong>: ${escapeHtml(g.nsm_gloss || "")}</span>`,
        )
        .join(" · ") +
      `</aside>`
      : "";
  const diglossicHtml = options.diglossicBridge
    ? renderDiglossicParallelBridge({
      lang,
      book,
      chapter,
      uiLocale: options.uiLocale || i18n?.locale || "es",
      ...(typeof options.diglossicBridge === "object" ? options.diglossicBridge : {}),
    })
    : "";

  return `<article class="bible-trimodal-chapter${isPoetic ? " mostrador-poetic-stichometry" : ""
    }" data-book="${escapeHtml(book)}" data-chapter="${Number(
      chapter
    )}" data-lang="${escapeHtml(
      lang
    )}" data-register="${escapeHtml(register)}" data-roll-mode="${rollMode}" data-ortho-profile="${escapeHtml(
      resolveCanonicalOrthoProfileId(lang, orthoProfile)
    )}" data-scriptio-continua="${escapeHtml(
      scriptioCode || "none"
    )}" data-reverse-ortho-size="${reverseMapTarget.size}" data-aoa="${regMetrics.meanAoa}" data-mdd="${regMetrics.meanDependencyDistance}" data-eipen-l="${regMetrics.eipenReadabilityL}" dir="${dir}">${blocks.join(
      "\n"
    )}${contextualGlossBannerHtml}${diglossicHtml}</article>`;
}

export { CROSS_WORK_BRIDGE_TABLE, projectCrossWorkCoordinate } from "./chapter_viewport_and_bridge.js";
