// web/mostrador/evangelios.js — Perícopas Masoréticas (Petuhah פ / Setumah ס) y las 12 Dichas Soberanas (`D4-R+`, `D7-B+`, `D8-B+`).

import { formatCopyForSurfacePlane } from "./human_labels.js";
import { ROSETTA_66_BOOKS } from "./reference.js";
import { svgIcon } from "./svg_icons.js";
import {
  FELICES_PLATE_TO_BIBLE_COORDINATE,
  parseInitialRouteAndLocale as parseRouteCore,
  resolveDefaultCorpusLangForUi,
  serializeMostradorRouteQuery
} from "./url_route_lens.js";
export {
  FELICES_PLATE_TO_BIBLE_COORDINATE,
  resolveDefaultCorpusLangForUi,
  serializeMostradorRouteQuery
};

export const MASORETIC_AND_GOSPEL_PERICOPE_MAP = {
  "GEN.1": [
    { beforeVerse: 1, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 6, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 9, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 14, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 20, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 24, kind: "petuhah", marker: "פ", title: "" },
  ],
  "PSA.23": [
    { beforeVerse: 1, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 4, kind: "setumah", marker: "ס", title: "" },
    { beforeVerse: 5, kind: "setumah", marker: "ס", title: "" },
  ],
  "ISA.53": [
    { beforeVerse: 1, kind: "setumah", marker: "ס", title: "" },
    { beforeVerse: 4, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 10, kind: "setumah", marker: "ס", title: "" },
  ],
  "MAT.5": [
    { beforeVerse: 1, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 3, kind: "setumah", marker: "ס", title: "" },
    { beforeVerse: 13, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 17, kind: "setumah", marker: "ס", title: "" },
  ],
  "JHN.1": [
    { beforeVerse: 1, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 6, kind: "setumah", marker: "ס", title: "" },
    { beforeVerse: 14, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 19, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 35, kind: "setumah", marker: "ס", title: "" },
  ],
  "ROM.1": [
    { beforeVerse: 1, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 8, kind: "setumah", marker: "ס", title: "" },
    { beforeVerse: 16, kind: "petuhah", marker: "פ", title: "" },
    { beforeVerse: 18, kind: "petuhah", marker: "פ", title: "" },
  ],
};

export const FELICES_12_DICHAS_COORDINATE_MAP = {
  1: { book: "MAT", chapter: 5, verse: 1, title: "Dicha 1 · Jesús sube al Monte con sus Discípulos (Mt 5:1)", title_en: "Saying 1 · Jesus Goes Up the Mountain with His Disciples (Matt 5:1)" },
  2: { book: "MAT", chapter: 5, verse: 3, title: "Dicha 2 · Los Pobres en Espíritu", title_en: "Saying 2 · The Poor in Spirit" },
  3: { book: "MAT", chapter: 5, verse: 4, title: "Dicha 3 · Los que Lloran (Consuelo)", title_en: "Saying 3 · Those Who Mourn (Comfort)" },
  4: { book: "MAT", chapter: 5, verse: 5, title: "Dicha 4 · Los Mansos (Herencia de la Tierra)", title_en: "Saying 4 · The Meek (Inheriting the Earth)" },
  5: { book: "MAT", chapter: 5, verse: 6, title: "Dicha 5 · Hambre y Sed de Justicia", title_en: "Saying 5 · Hunger and Thirst for Righteousness" },
  6: { book: "MAT", chapter: 5, verse: 7, title: "Dicha 6 · Los Misericordiosos", title_en: "Saying 6 · The Merciful" },
  7: { book: "MAT", chapter: 5, verse: 8, title: "Dicha 7 · Los de Limpio Corazón (Verán a Dios)", title_en: "Saying 7 · The Pure in Heart (Shall See God)" },
  8: { book: "MAT", chapter: 5, verse: 9, title: "Dicha 8 · Los Pacificadores (Hijos de Dios)", title_en: "Saying 8 · The Peacemakers (Children of God)" },
  9: { book: "MAT", chapter: 5, verse: 10, title: "Dicha 9 · Perseguidos por Causa de la Justicia", title_en: "Saying 9 · Persecuted for Righteousness' Sake" },
  10: { book: "MAT", chapter: 5, verse: 11, title: "Dicha 10 · Insultados y perseguidos por causa de Jesús (Mt 5:11)", title_en: "Saying 10 · Insulted and Persecuted for Jesus' Sake (Matt 5:11)" },
  11: { book: "MAT", chapter: 5, verse: 12, title: "Dicha 11 · Alégrense y celebren (Mt 5:12 · Galardón en los Cielos)", title_en: "Saying 11 · Rejoice and Be Glad (Matt 5:12 · Reward in Heaven)" },
  12: { book: "REV", chapter: 22, verse: 14, title: "Dicha 12 · Los que Lavan sus Ropas (Árbol de la Vida)", title_en: "Saying 12 · Those Who Wash Their Robes (Tree of Life)" },
};

const FELICES_PLATE_TO_DICHA_HYDRATED = {};

export const FELICES_28_PLATES_MAP = {};

/**
 * Hidrata los mapas de perícopas, las 52 semanas de Evangelios y las 12 Dichas / 28 Láminas de Felices
 * desde el artefacto compilado por Rust (`web/data/pericopes_and_glosses.json`, `D3-C+`, `ARB-EKOVOZ-62`).
 */
export function hydratePericopesAndGlosses(artifact) {
  if (!artifact || typeof artifact !== "object") return false;
  const rawPericopes =
    artifact.masoretic_and_gospel_pericopes ||
    artifact.pericopes_by_chapter ||
    artifact.chapter_pericopes;
  if (rawPericopes && typeof rawPericopes === "object") {
    for (const [k, v] of Object.entries(rawPericopes)) {
      if (Array.isArray(v) && v.length > 0) {
        MASORETIC_AND_GOSPEL_PERICOPE_MAP[k] = v.map((item) => ({
          beforeVerse: Number(item.beforeVerse ?? item.startVerse ?? 1) || 1,
          startVerse: Number(item.startVerse ?? item.beforeVerse ?? 1) || 1,
          kind: String(item.kind || item.markerType || "petuhah").toLowerCase().includes("setum")
            ? "setumah"
            : "petuhah",
          marker: item.marker || "פ",
          title: "",
          synopticParallel: item.synopticParallel || "",
        }));
      }
    }
  }
  if (Array.isArray(artifact.felices_12_dichas)) {
    for (const item of artifact.felices_12_dichas) {
      const num = Number(item.number) || 1;
      const parts = String(item.anchorRef || "MAT.5.3").split(".");
      const existing = FELICES_12_DICHAS_COORDINATE_MAP[num] || FELICES_12_DICHAS_COORDINATE_MAP[1];
      FELICES_12_DICHAS_COORDINATE_MAP[num] = {
        book: item.book || parts[0] || existing.book,
        chapter: Number(item.chapter || parts[1]) || existing.chapter,
        verse: Number(item.verse || parts[2]) || existing.verse,
        title: item.title || existing.title,
        title_en: item.title_en || existing.title_en || "",
        virtue: item.virtue || "",
      };
    }
  } else if (artifact.felices_12_dichas && typeof artifact.felices_12_dichas === "object") {
    for (const [dKey, dVal] of Object.entries(artifact.felices_12_dichas)) {
      const numKey = Number(dKey) || dKey;
      const prev = FELICES_12_DICHAS_COORDINATE_MAP[numKey] || {};
      FELICES_12_DICHAS_COORDINATE_MAP[numKey] = {
        ...prev,
        ...dVal,
        title_en: dVal?.title_en || prev.title_en || "",
      };
    }
  }
  if (artifact.felices_plate_to_dicha && typeof artifact.felices_plate_to_dicha === "object") {
    for (const [pKey, dVal] of Object.entries(artifact.felices_plate_to_dicha)) {
      const pNum = Number(pKey);
      const dNum = Number(dVal);
      if (pNum >= 1 && pNum <= 27 && dNum >= 1 && dNum <= 12) {
        FELICES_PLATE_TO_DICHA_HYDRATED[pNum] = dNum;
      }
    }
  }
  if (Array.isArray(artifact.felices_28_plates)) {
    for (const k of Object.keys(FELICES_28_PLATES_MAP)) delete FELICES_28_PLATES_MAP[k];
    artifact.felices_28_plates.slice(0, 27).forEach((plate, idx) => {
      const pNum = Number(plate.number ?? plate.plateNumber ?? plate.id) || (idx + 1);
      if (pNum > 27) return;
      const coordMeta = FELICES_PLATE_TO_BIBLE_COORDINATE[pNum];
      const mappedDicha =
        Number(plate.dicha_index ?? plate.dichaIndex) ||
        FELICES_PLATE_TO_DICHA_HYDRATED[pNum] ||
        (coordMeta && Number.isInteger(coordMeta.beatitudeIndex) ? coordMeta.beatitudeIndex + 1 : 0);
      const dichaIdx =
        mappedDicha >= 1 && mappedDicha <= 12
          ? mappedDicha
          : pNum === 27
            ? 12
            : pNum >= 25
              ? 1
              : Math.max(1, Math.min(12, Math.floor((pNum + 1) / 2)));
      const dichaMeta = FELICES_12_DICHAS_COORDINATE_MAP[dichaIdx] || FELICES_12_DICHAS_COORDINATE_MAP[1];
      const fallbackRef = `${dichaMeta.book}.${dichaMeta.chapter}.${dichaMeta.verse}`;
      FELICES_28_PLATES_MAP[pNum] = {
        ...plate,
        number: pNum,
        dicha_index: dichaIdx,
        dichaIndex: dichaIdx,
        type: String(plate.type || "condicion"),
        title_es: String(plate.title_es || plate.title || `${dichaMeta.title} (Lámina ${pNum}/27)`),
        title_en: String(plate.title_en || `${dichaMeta.title_en || `Saying ${dichaIdx}`} (Plate ${pNum}/27)`),
        cita_es: String(plate.cita_es || plate.ref || fallbackRef),
        preguntas_es:
          Array.isArray(plate.preguntas_es) && plate.preguntas_es.length > 0
            ? plate.preguntas_es
            : [
              `¿Dónde has experimentado hoy la necesidad o la promesa de «${dichaMeta.title}» (${fallbackRef})?`,
              `¿Qué paso concreto de misericordia o paz nos invita a dar esta lámina en familia?`,
            ],
        preguntas_en:
          Array.isArray(plate.preguntas_en) && plate.preguntas_en.length > 0
            ? plate.preguntas_en
            : [
              `How does "${dichaMeta.title_en || `Saying ${dichaIdx}`}" (${fallbackRef}) speak into your week today?`,
              `What concrete act of mercy or peacemaking does this plate invite your household to practice?`,
            ],
      };
    });
  }
  return true;
}

export function resolveFelicesPlate(plateNumber = 1, artifact = null) {
  if (artifact) hydratePericopesAndGlosses(artifact);
  const idx = Math.max(1, Math.min(27, Number(plateNumber) || 1));
  if (FELICES_28_PLATES_MAP[idx]) return FELICES_28_PLATES_MAP[idx];
  const coordMeta = FELICES_PLATE_TO_BIBLE_COORDINATE[idx];
  const mappedDicha =
    FELICES_PLATE_TO_DICHA_HYDRATED[idx] ||
    (coordMeta && Number.isInteger(coordMeta.beatitudeIndex) ? coordMeta.beatitudeIndex + 1 : 0);
  const dichaIdx =
    mappedDicha >= 1 && mappedDicha <= 12
      ? mappedDicha
      : idx === 27
        ? 12
        : idx >= 25
          ? 1
          : Math.max(1, Math.min(12, Math.floor((idx + 1) / 2)));
  const dichaMeta = FELICES_12_DICHAS_COORDINATE_MAP[dichaIdx] || FELICES_12_DICHAS_COORDINATE_MAP[1];
  const fallbackRef = `${dichaMeta.book}.${dichaMeta.chapter}.${dichaMeta.verse}`;
  return {
    number: idx,
    dicha_index: dichaIdx,
    dichaIndex: dichaIdx,
    type: idx % 2 === 0 ? "condicion" : "promesa",
    title_es: `${dichaMeta.title} (Lámina ${idx}/27)`,
    title_en: `${dichaMeta.title_en || `Saying ${dichaIdx}`} (Plate ${idx}/27)`,
    cita_es: fallbackRef,
    preguntas_es: [
      `¿Dónde has experimentado hoy la necesidad o la promesa de «${dichaMeta.title}» (${fallbackRef})?`,
      `¿Qué paso concreto de misericordia o paz nos invita a dar esta lámina en familia?`,
    ],
    preguntas_en: [
      `How does "${dichaMeta.title_en || `Saying ${dichaIdx}`}" (${fallbackRef}) speak into your week today?`,
      `What concrete act of mercy or peacemaking does this plate invite your household to practice?`,
    ],
  };
}

export function resolveFelicesDichaCoordinate(dichaIndex = 1, artifact = null) {
  if (artifact) hydratePericopesAndGlosses(artifact);
  const idx = Number(dichaIndex) || 1;
  return FELICES_12_DICHAS_COORDINATE_MAP[idx] || FELICES_12_DICHAS_COORDINATE_MAP[1];
}

/**
 * Resuelve las particiones de perícopa Masoréticas (`Petuhah פ` / `Setumah ס`) y de tradición
 * manuscrita griega (Kephalaia / Ammonian Sections) sin usar cortes sintéticos (`D3-C+`).
 */
export function resolveMasoreticPericopeBreaks(book, chapter, verseNums = [], chapterData = null) {
  const map = new Map();
  if (Array.isArray(chapterData?.pericopeBreaks) && chapterData.pericopeBreaks.length > 0) {
    for (const item of chapterData.pericopeBreaks) {
      if (typeof item === "number") {
        map.set(item, "petuhah");
      } else if (item && typeof item === "object" && Number.isFinite(Number(item.beforeVerse ?? item.startVerse))) {
        map.set(Number(item.beforeVerse ?? item.startVerse), String(item.kind || item.markerType || "petuhah"));
      }
    }
    return map;
  }

  const key = `${String(book || "GEN").toUpperCase()}.${Number(chapter) || 1}`;
  const canonicalBreaks = MASORETIC_AND_GOSPEL_PERICOPE_MAP[key];
  if (Array.isArray(canonicalBreaks) && canonicalBreaks.length > 0) {
    for (const br of canonicalBreaks) {
      const bv = Number(br.beforeVerse ?? br.startVerse) || 1;
      if (bv > 1 || canonicalBreaks.length === 1) {
        map.set(bv, br.kind || "petuhah");
      }
    }
    return map;
  }

  if (Array.isArray(verseNums) && verseNums.length > 0) {
    map.set(verseNums[0] || 1, "petuhah");
  }
  return map;
}

function escapeHtml(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/**
 * Extrae una referencia OSIS canónica `{ book, chapter, verse, refCode }` desde una cita de Eco AT (`D56 / 5C+`).
 */
const CITATION_ALIASES = {
  MC: "MRK", MT: "MAT", LC: "LUK", JN: "JHN", SAL: "PSA", PS: "PSA",
  GN: "GEN", EX: "EXO", LV: "LEV", NM: "NUM", DT: "DEU", IS: "ISA",
  JR: "JER", EZ: "EZK", DN: "DAN", HCH: "ACT", RM: "ROM", AP: "REV",
};

/** Convierte una referencia OSIS o abreviada (`MC 1:16-20`, `MRK.1.16`) en cita humana localizada (`Marcos 1:16–20`). */
export function formatReadableCitation(osisRef, locale = "es") {
  const raw = String(osisRef || "").trim();
  if (!raw) return "";
  const isEs = String(locale || "es").trim().toLowerCase().startsWith("es");
  const m = raw.match(/^([1-3]?\s*[A-Za-zÁÉÍÓÚáéíóúñÑ]+)[.\s]+(\d+)(?:[:.](\d+(?:[-–]\d+)?))?(.*)$/);
  if (!m) return raw;
  const rawBook = m[1].replace(/\s+/g, "").toUpperCase();
  const code = CITATION_ALIASES[rawBook] || rawBook;
  const bookMeta = ROSETTA_66_BOOKS.find(
    (b) => b.code === code || b.es.toUpperCase() === rawBook || b.en.toUpperCase() === rawBook,
  );
  const bookName = bookMeta ? (isEs ? bookMeta.es : bookMeta.en) : m[1].trim();
  const chap = m[2];
  const verse = m[3] ? `:${m[3].replace(/-/g, "–")}` : "";
  const tail = m[4] || "";
  return `${bookName} ${chap}${verse}${tail}`;
}

export function parseCanonicalOtEchoRef(echoStr = "") {
  const raw = String(echoStr || "").trim();
  const dotMatch = raw.match(/\b([1-3]?[A-Za-z]{2,3})\.(\d+)(?:\.(\d+))?/);
  if (dotMatch) {
    const book = dotMatch[1].toUpperCase();
    const chapter = Math.max(1, Number(dotMatch[2]) || 1);
    const verse = Math.max(1, Number(dotMatch[3]) || 1);
    return { book, chapter, verse, refCode: `${book}.${chapter}.${verse}` };
  }
  const colonMatch = raw.match(/\b([1-3]?[A-Za-z]{2,3})\s+(\d+)(?::(\d+))?/);
  if (colonMatch) {
    const book = colonMatch[1].toUpperCase();
    const chapter = Math.max(1, Number(colonMatch[2]) || 1);
    const verse = Math.max(1, Number(colonMatch[3]) || 1);
    return { book, chapter, verse, refCode: `${book}.${chapter}.${verse}` };
  }
  return { book: "GEN", chapter: 1, verse: 1, refCode: "GEN.1.1" };
}

const NT_BOOK_CODES = new Set([
  "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL",
  "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM",
  "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
]);

/**
 * Resuelve el marcador canónico de perícopa diferenciando libros del NT (`§`)
 * del AT masorético (`פ` / `ס`), evitando glifos hebreos en Evangelios y Epístolas.
 */
export function resolveCanonicalPericopeMarker(bookCode = "", kind = "petuhah", rawMarker = "") {
  const cleanBook = String(bookCode || "").trim().toUpperCase();
  if (NT_BOOK_CODES.has(cleanBook)) return "§";
  if (rawMarker) return String(rawMarker);
  return kind === "setumah" ? "ס" : "פ";
}

/**
 * Limpia prefijos editoriales técnicos (`[Κ Kephalaion]`, `[K Kephalaion]`, `[¶ Paragraphos]`, `[פ Petuhah]`)
 * incluyendo la homoglífica Kappa griega `Κ` (`U+039A`/`U+03BA`) y `K` latina (`U+004B`).
 */
export function stripEditorialPericopePrefix(title = "") {
  return String(title || "").replace(
    /^\[(?:[\u039A\u03BAK]\s+Kephalaion|¶\s+Paragraphos|[פס]\s+(?:Petuhah|Setumah))\]\s*/i,
    "",
  );
}

export function renderChapterPericopesRibbonHtml(bookCode = "GEN", chapterNum = 1, uiLang = "es", state = null) {
  const cleanBook = String(bookCode || "GEN").toUpperCase();
  const cleanChap = Math.max(1, Number(chapterNum) || 1);
  const key = `${cleanBook}.${cleanChap}`;
  const rawList =
    Array.isArray(MASORETIC_AND_GOSPEL_PERICOPE_MAP[key]) &&
      MASORETIC_AND_GOSPEL_PERICOPE_MAP[key].length > 0
      ? MASORETIC_AND_GOSPEL_PERICOPE_MAP[key]
      : [
        {
          beforeVerse: 1,
          startVerse: 1,
          kind: "petuhah",
          marker: resolveCanonicalPericopeMarker(cleanBook, "petuhah"),
          title: "",
          synopticParallel: `${cleanBook}.${cleanChap}.1`,
        },
      ];

  return rawList
    .map((pb) => {
      const vStart = Number(pb.beforeVerse ?? pb.startVerse ?? 1) || 1;
      const marker = resolveCanonicalPericopeMarker(cleanBook, pb.kind, pb.marker);
      const coordinateLabel = `${cleanBook} ${cleanChap}:${vStart}`;
      const synoptic = String(pb.synopticParallel || `${cleanBook}.${cleanChap}.${vStart}`);
      const cleanTitle = stripEditorialPericopePrefix(pb.title || "");
      const titleAttr = cleanTitle ? `data-pericope-title="${escapeHtml(cleanTitle)}" ` : "";
      return (
        `<button type="button" class="uls-chip chapter-pericope-ribbon-chip" ` +
        `data-pericope-verse="${vStart}" ` +
        `data-synoptic-jump="${escapeHtml(synoptic)}" ` +
        titleAttr +
        `data-pericope-kind="${escapeHtml(pb.kind || "petuhah")}" ` +
        `data-ui-lang="${escapeHtml(uiLang)}">` +
        `<strong>${escapeHtml(marker)} v.${vStart}</strong> · <span>${escapeHtml(coordinateLabel)}</span>` +
        `</button>`
      );
    })
    .join("");
}

export function renderFelicesSocraticWonderCardHtml(plateIndex = 1, uiLang = "es") {
  const isEn = String(uiLang || "es").trim().toLowerCase().startsWith("en");
  const plate = resolveFelicesPlate(plateIndex);
  const pNum = Number(plate.number) || Math.max(1, Math.min(27, Number(plateIndex) || 1));
  const titleStr = String(
    (isEn && plate.title_en) || plate.title_es || (isEn ? `Plate ${pNum} / 27` : `Lámina ${pNum} / 27`),
  );
  const citaStr = String(plate.cita_es || "MAT.5.3");
  const rawType = String(plate.type || "condicion");
  const typeMapEs = {
    conclusion: "conclusión",
    condicion: "condición",
    narrativa: "narrativa",
    promesa: "promesa",
    bienaventuranza: "dicha",
    exhortacion: "exhortación",
  };
  const typeMapEn = {
    conclusion: "conclusion",
    condicion: "condition",
    narrativa: "narrative",
    promesa: "promise",
    bienaventuranza: "beatitude",
    exhortacion: "exhortation",
  };
  const typeStr = (isEn ? typeMapEn[rawType] : typeMapEs[rawType]) || rawType;
  const questions = Array.isArray(isEn ? plate.preguntas_en : plate.preguntas_es) &&
    (isEn ? plate.preguntas_en : plate.preguntas_es).length > 0
    ? (isEn ? plate.preguntas_en : plate.preguntas_es)
    : Array.isArray(plate.preguntas_es) && plate.preguntas_es.length > 0 && !isEn
      ? plate.preguntas_es
      : isEn
        ? [
          `How does this Beatitude (${citaStr}) resonate in our life today?`,
          `With whom can we share this promise this week?`,
        ]
        : [
          `¿Cómo resuena esta dicha (${citaStr}) en nuestra vida hoy?`,
          `¿Con quién podemos compartir esta promesa esta semana?`,
        ];

  const questionsHtml = questions
    .map(
      (q, qIdx) =>
        `<li data-socratic-question="${qIdx + 1}" class="felices-wonder-question-item">${escapeHtml(q)}</li>`,
    )
    .join("");

  const readableCita = formatReadableCitation(citaStr, uiLang) || citaStr;
  return (
    `<div class="felices-socratic-wonder-inner" data-plate-number="${pNum}" data-plate-type="${escapeHtml(typeStr)}" data-ui-lang="${escapeHtml(uiLang)}">` +
    `<div class="felices-wonder-header">` +
    `<strong class="felices-wonder-title">${escapeHtml(titleStr)}</strong>` +
    `<span class="uls-badge felices-wonder-cite-badge" data-wonder-cite="${escapeHtml(citaStr)}">${svgIcon("book", { size: 13 })} ${escapeHtml(readableCita)} (${escapeHtml(typeStr)})</span>` +
    `</div>` +
    `<ol class="felices-wonder-list">${questionsHtml}</ol>` +
    `</div>`
  );
}

const FELICES_N = 27;
const clampFelicesNum = (v, h, d = 1) => Math.max(1, Math.min(h, Number(v) || d));
const trimFelicesStr = (v, d = "") => String(v || d).trim();

export function resolveFelicesPlateCoord(b = "MAT", ch = 5, v = 3, cur = 24, opts = {}) {
  const k = clampFelicesNum(cur, FELICES_N, 24);
  if (opts?.explicitPlateRequested) return k;
  const B = trimFelicesStr(b, "MAT").toUpperCase();
  const C = Number(ch) || 1;
  const V = Number(v) || 1;
  const x = FELICES_PLATE_TO_BIBLE_COORDINATE[k];
  if (B === "MAT" && C === 5 && V === 1) return k === 26 ? 26 : 25;
  if (x && x.book === B && x.chapter === C && x.verse === V) return k;
  if (B === "REV" && C === 22 && V === 14) return 27;
  if (B === "MAT" && C === 5) {
    for (const [p, y] of Object.entries(FELICES_PLATE_TO_BIBLE_COORDINATE)) {
      if (y.book === B && y.chapter === 5 && y.verse === V) return Number(p);
    }
  }
  return k;
}

export function parseInitialRouteAndLocale(opts = {}) {
  return parseRouteCore({
    ...opts,
    macroThreads: opts?.macroThreads || null,
  });
}

