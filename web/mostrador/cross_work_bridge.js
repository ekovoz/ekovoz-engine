// ============================================================================
// web/mostrador/cross_work_bridge.js — Pure Cross-Work Coordinate Bridge (C2)
// Extracted from bridge_and_chapter.js (SLICE-EKO-V3UX-17 · 0 ciclos TDZ)
// ============================================================================

import {
  FELICES_PLATE_TO_BIBLE_COORDINATE,
  getActivePlateIndex,
  resolvePlateForBibleCoordinate,
} from "../i18n_ui.js";
import {
  FELICES_12_DICHAS_COORDINATE_MAP,
  FELICES_28_PLATES_MAP,
  parseCanonicalOtEchoRef,
} from "./evangelios.js";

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
