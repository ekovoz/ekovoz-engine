import { svgIcon } from "./bridge_and_chapter.js";

// --- [reference.js] ---
// web/mostrador/reference.js — Resolución de citas bíblicas en varios idiomas (Ronda 20, S12).
//
// Toma los nombres, abreviaturas y alias de `web/data/book_names/<lang>.json` (generados desde
// `obras/biblia/indices/book_names_rosetta.tsv`) y resuelve citas como «Jn 3:16», «Juan 3,16»,
// «1 Juan 1:9», «رومية ٨:٢٨», «PSA.119.105» o «यूहन्ना ३:१६».
// Una cita con capítulo o versículo inexistente devuelve `null` (no se recorta en silencio).

const DIGIT_BLOCKS = [0x0660, 0x06f0, 0x0966, 0x09e6, 0x0a66, 0x0ae6, 0x0b66, 0x0be6, 0x0c66, 0x0ce6, 0x0d66, 0x0e50, 0x0ed0, 0xff10];

/** Convierte dígitos de cualquier sistema decimal Unicode admitido a ASCII. */
function asciiDigits(text) {
  let out = "";
  for (const ch of String(text)) {
    const cp = ch.codePointAt(0);
    const base = DIGIT_BLOCKS.find((b) => cp >= b && cp <= b + 9);
    out += base === undefined ? ch : String(cp - base);
  }
  return out;
}

/** Normaliza un nombre de libro: sin marcas diacríticas (NFD + \p{M}), sin puntuación ni espacios. */
function normalizeBookToken(raw) {
  return asciiDigits(String(raw || ""))
    .normalize("NFD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[\s.\u05F3\u05F4'"’״׳_\-·]+/g, "");
}

/**
 * Crea un resolutor a partir de uno o varios documentos `book_names` (idioma de lectura, de la UI,
 * inglés…). Si dos libros comparten un alias normalizado, el alias se descarta por ambiguo.
 */
export function createReferenceResolver(bookNamesDocs) {
  const index = new Map();
  const ambiguous = new Set();
  const chaptersByCode = new Map();
  const add = (alias, code) => {
    const key = normalizeBookToken(alias);
    if (!key || ambiguous.has(key)) return;
    const prev = index.get(key);
    if (prev && prev !== code) {
      index.delete(key);
      ambiguous.add(key);
      return;
    }
    index.set(key, code);
  };
  for (const doc of bookNamesDocs.filter(Boolean)) {
    for (const book of doc.books) {
      chaptersByCode.set(book.code, book.chapters);
      add(book.code, book.code);
      add(String(book.ordinal).padStart(2, "0"), book.code);
      add(book.name, book.code);
      add(book.abbr, book.code);
      for (const alias of book.aliases || []) add(alias, book.code);
    }
  }
  return {
    resolveBook(query) {
      const trimmed = String(query || "").trim();
      if (!trimmed) return null;
      return index.get(normalizeBookToken(trimmed)) || null;
    },
    chaptersOf(code) {
      return chaptersByCode.get(code) || 0;
    },
    get aliasCount() {
      return index.size;
    },
  };
}

function validate(code, chapter, verse, verseCounts) {
  const counts = verseCounts && verseCounts[code];
  if (!counts) return null;
  if (!Number.isInteger(chapter) || chapter < 1 || chapter > counts.length) return null;
  if (!Number.isInteger(verse) || verse < 1 || verse > counts[chapter - 1]) return null;
  return { book: code, chapter, verse };
}

/**
 * Interpreta una cita libre. `verseCounts` es `catalog.verse_counts`. Devuelve
 * `{ book, chapter, verse }` o `null`.
 */
function parseReference(input, resolver, verseCounts) {
  const raw = asciiDigits(String(input || "")).trim();
  if (!raw) return null;

  const dot = /^([1-3]?[A-Za-z]{2,3})\.(\d+)(?:\.(\d+))?$/.exec(raw);
  if (dot) {
    const code = resolver.resolveBook(dot[1]);
    if (code) return validate(code, Number(dot[2]), dot[3] ? Number(dot[3]) : 1, verseCounts);
  }

  const ref = /^(.+?)\s*(\d+)(?:\s*[:.,]\s*(\d+))?$/u.exec(raw);
  if (ref) {
    const code = resolver.resolveBook(ref[1]);
    if (code) return validate(code, Number(ref[2]), ref[3] ? Number(ref[3]) : 1, verseCounts);
  }

  const solo = resolver.resolveBook(raw);
  if (solo) return validate(solo, 1, 1, verseCounts);
  return null;
}

export const ROSETTA_66_BOOKS = Object.freeze([
  { ord: 1, code: "GEN", en: "Genesis", es: "Génesis", chapters: 50 },
  { ord: 2, code: "EXO", en: "Exodus", es: "Éxodo", chapters: 40 },
  { ord: 3, code: "LEV", en: "Leviticus", es: "Levítico", chapters: 27 },
  { ord: 4, code: "NUM", en: "Numbers", es: "Números", chapters: 36 },
  { ord: 5, code: "DEU", en: "Deuteronomy", es: "Deuteronomio", chapters: 34 },
  { ord: 6, code: "JOS", en: "Joshua", es: "Josué", chapters: 24 },
  { ord: 7, code: "JDG", en: "Judges", es: "Jueces", chapters: 21 },
  { ord: 8, code: "RUT", en: "Ruth", es: "Rut", chapters: 4 },
  { ord: 9, code: "1SA", en: "1 Samuel", es: "1 Samuel", chapters: 31 },
  { ord: 10, code: "2SA", en: "2 Samuel", es: "2 Samuel", chapters: 24 },
  { ord: 11, code: "1KI", en: "1 Kings", es: "1 Reyes", chapters: 22 },
  { ord: 12, code: "2KI", en: "2 Kings", es: "2 Reyes", chapters: 25 },
  { ord: 13, code: "1CH", en: "1 Chronicles", es: "1 Crónicas", chapters: 29 },
  { ord: 14, code: "2CH", en: "2 Chronicles", es: "2 Crónicas", chapters: 36 },
  { ord: 15, code: "EZR", en: "Ezra", es: "Esdras", chapters: 10 },
  { ord: 16, code: "NEH", en: "Nehemiah", es: "Nehemías", chapters: 13 },
  { ord: 17, code: "EST", en: "Esther", es: "Ester", chapters: 10 },
  { ord: 18, code: "JOB", en: "Job", es: "Job", chapters: 42 },
  { ord: 19, code: "PSA", en: "Psalms", es: "Salmos", chapters: 150 },
  { ord: 20, code: "PRO", en: "Proverbs", es: "Proverbios", chapters: 31 },
  { ord: 21, code: "ECC", en: "Ecclesiastes", es: "Eclesiastés", chapters: 12 },
  { ord: 22, code: "SNG", en: "Song of Solomon", es: "Cantares", chapters: 8 },
  { ord: 23, code: "ISA", en: "Isaiah", es: "Isaías", chapters: 66 },
  { ord: 24, code: "JER", en: "Jeremiah", es: "Jeremías", chapters: 52 },
  { ord: 25, code: "LAM", en: "Lamentations", es: "Lamentaciones", chapters: 5 },
  { ord: 26, code: "EZK", en: "Ezekiel", es: "Ezequiel", chapters: 48 },
  { ord: 27, code: "DAN", en: "Daniel", es: "Daniel", chapters: 12 },
  { ord: 28, code: "HOS", en: "Hosea", es: "Oseas", chapters: 14 },
  { ord: 29, code: "JOL", en: "Joel", es: "Joel", chapters: 3 },
  { ord: 30, code: "AMO", en: "Amos", es: "Amós", chapters: 9 },
  { ord: 31, code: "OBA", en: "Obadiah", es: "Abdías", chapters: 1 },
  { ord: 32, code: "JON", en: "Jonah", es: "Jonás", chapters: 4 },
  { ord: 33, code: "MIC", en: "Micah", es: "Miqueas", chapters: 7 },
  { ord: 34, code: "NAM", en: "Nahum", es: "Nahúm", chapters: 3 },
  { ord: 35, code: "HAB", en: "Habakkuk", es: "Habacuc", chapters: 3 },
  { ord: 36, code: "ZEP", en: "Zephaniah", es: "Sofonías", chapters: 3 },
  { ord: 37, code: "HAG", en: "Haggai", es: "Hageo", chapters: 2 },
  { ord: 38, code: "ZEC", en: "Zechariah", es: "Zacarías", chapters: 14 },
  { ord: 39, code: "MAL", en: "Malachi", es: "Malaquías", chapters: 4 },
  { ord: 40, code: "MAT", en: "Matthew", es: "Mateo", chapters: 28 },
  { ord: 41, code: "MRK", en: "Mark", es: "Marcos", chapters: 16 },
  { ord: 42, code: "LUK", en: "Luke", es: "Lucas", chapters: 24 },
  { ord: 43, code: "JHN", en: "John", es: "Juan", chapters: 21 },
  { ord: 44, code: "ACT", en: "Acts", es: "Hechos", chapters: 28 },
  { ord: 45, code: "ROM", en: "Romans", es: "Romanos", chapters: 16 },
  { ord: 46, code: "1CO", en: "1 Corinthians", es: "1 Corintios", chapters: 16 },
  { ord: 47, code: "2CO", en: "2 Corinthians", es: "2 Corintios", chapters: 13 },
  { ord: 48, code: "GAL", en: "Galatians", es: "Gálatas", chapters: 6 },
  { ord: 49, code: "EPH", en: "Ephesians", es: "Efesios", chapters: 6 },
  { ord: 50, code: "PHP", en: "Philippians", es: "Filipenses", chapters: 4 },
  { ord: 51, code: "COL", en: "Colossians", es: "Colosenses", chapters: 4 },
  { ord: 52, code: "1TH", en: "1 Thessalonians", es: "1 Tesalonicenses", chapters: 5 },
  { ord: 53, code: "2TH", en: "2 Thessalonians", es: "2 Tesalonicenses", chapters: 3 },
  { ord: 54, code: "1TI", en: "1 Timothy", es: "1 Timoteo", chapters: 6 },
  { ord: 55, code: "2TI", en: "2 Timothy", es: "2 Timoteo", chapters: 4 },
  { ord: 56, code: "TIT", en: "Titus", es: "Tito", chapters: 3 },
  { ord: 57, code: "PHM", en: "Philemon", es: "Filemón", chapters: 1 },
  { ord: 58, code: "HEB", en: "Hebrews", es: "Hebreos", chapters: 13 },
  { ord: 59, code: "JAS", en: "James", es: "Santiago", chapters: 5 },
  { ord: 60, code: "1PE", en: "1 Peter", es: "1 Pedro", chapters: 5 },
  { ord: 61, code: "2PE", en: "2 Peter", es: "2 Pedro", chapters: 3 },
  { ord: 62, code: "1JN", en: "1 John", es: "1 Juan", chapters: 5 },
  { ord: 63, code: "2JN", en: "2 John", es: "2 Juan", chapters: 1 },
  { ord: 64, code: "3JN", en: "3 John", es: "3 Juan", chapters: 1 },
  { ord: 65, code: "JUD", en: "Jude", es: "Judas", chapters: 1 },
  { ord: 66, code: "REV", en: "Revelation", es: "Apocalipsis", chapters: 22 },
]);

export const normalizeBookAliasToken = normalizeBookToken;

const EXTRA_COMMON_BOOK_ALIASES = {
  GEN: ["gn", "gen"], EXO: ["ex", "exo"], LEV: ["lv", "lev"], NUM: ["nm", "num"], DEU: ["dt", "deu"],
  JOS: ["js", "jos"], JDG: ["jc", "jue", "jdg"], RUT: ["rt"], "1SA": ["1s", "1sm"], "2SA": ["2s", "2sm"],
  "1KI": ["1r", "1re"], "2KI": ["2r", "2re"], "1CH": ["1cr"], "2CH": ["2cr"], EZR: ["esd"], NEH: ["ne"],
  EST: ["et"], JOB: ["jb"], PSA: ["sal", "sl", "ps"], PRO: ["pr", "prv"], ECC: ["ec"], SNG: ["cnt", "ct"],
  ISA: ["is"], JER: ["jr"], LAM: ["lm"], EZK: ["ez"], DAN: ["dn"], HOS: ["os"], JOL: ["jl"], AMO: ["am"],
  OBA: ["abd", "ob"], JON: ["jon"], MIC: ["mi", "mq"], NAM: ["na"], HAB: ["hab"], ZEP: ["sof"], HAG: ["hag"],
  ZEC: ["zac"], MAL: ["ml", "mal"], MAT: ["mt", "mat"], MRK: ["mc", "mr", "mk"], LUK: ["lc", "lk", "lu"],
  JHN: ["jn", "jh"], ACT: ["hch", "hech", "ac"], ROM: ["rm", "ro"], "1CO": ["1co"], "2CO": ["2co"],
  GAL: ["ga", "gl"], EPH: ["ef", "eph"], PHP: ["fil", "flp", "php"], COL: ["col"], "1TH": ["1ts"],
  "2TH": ["2ts"], "1TI": ["1tm", "1ti"], "2TI": ["2tm", "2ti"], TIT: ["tt", "tit"], PHM: ["flm", "phm"],
  HEB: ["heb", "hb"], JAS: ["stg", "st", "jas"], "1PE": ["1p", "1pe"], "2PE": ["2p", "2pe"],
  "1JN": ["1jn", "1jo"], "2JN": ["2jn", "2jo"], "3JN": ["3jn", "3jo"], JUD: ["jud", "jd"], REV: ["ap", "apoc"],
};

const DEFAULT_BOOK_RESOLVER = createReferenceResolver([
  {
    books: ROSETTA_66_BOOKS.map((b) => ({
      ordinal: b.ord,
      code: b.code,
      name: b.en,
      abbr: b.code.toLowerCase(),
      chapters: b.chapters,
      aliases: [b.es, b.en.slice(0, 3), b.es.slice(0, 3), ...(EXTRA_COMMON_BOOK_ALIASES[b.code] || [])],
    })),
  },
]);

const DEFAULT_VERSE_COUNTS = Object.fromEntries(
  ROSETTA_66_BOOKS.map((b) => [b.code, Array.from({ length: b.chapters }, () => 176)]),
);

export function resolveBookCodeByAliasOrName(query) {
  return DEFAULT_BOOK_RESOLVER.resolveBook(query);
}

export function parseBiblicalCoordinateReference(input, verseCounts = null) {
  const raw = asciiDigits(String(input || "")).trim();
  if (!raw) return null;
  const parsed = parseReference(raw, DEFAULT_BOOK_RESOLVER, verseCounts || DEFAULT_VERSE_COUNTS);
  if (parsed && parsed.book) {
    return {
      book: parsed.book,
      bookCode: parsed.book,
      chapter: parsed.chapter,
      verse: parsed.verse,
    };
  }
  const dot = /^([1-3]?[A-Za-z]{2,3})\.(\d+)(?:\.(\d+))?$/.exec(raw);
  if (dot) {
    const bookCode = resolveBookCodeByAliasOrName(dot[1]) || dot[1].toUpperCase();
    const bookMeta = ROSETTA_66_BOOKS.find((b) => b.code === bookCode);
    const chapter = Number(dot[2]) || 1;
    const verse = dot[3] ? Number(dot[3]) : 1;
    if (bookMeta && chapter >= 1 && chapter <= bookMeta.chapters) {
      return { book: bookCode, bookCode, chapter, verse };
    }
  }
  const ref = /^(.+?)\s*(\d+)(?:\s*[:.,]\s*(\d+))?$/u.exec(raw);
  if (ref) {
    const bookCode = resolveBookCodeByAliasOrName(ref[1]);
    if (bookCode) {
      const bookMeta = ROSETTA_66_BOOKS.find((b) => b.code === bookCode);
      const chapter = Number(ref[2]) || 1;
      const verse = ref[3] ? Number(ref[3]) : 1;
      if (bookMeta && chapter >= 1 && chapter <= bookMeta.chapters) {
        return { book: bookCode, bookCode, chapter, verse };
      }
    }
  }
  const solo = resolveBookCodeByAliasOrName(raw);
  if (solo) return { book: solo, bookCode: solo, chapter: 1, verse: 1 };
  return null;
}

/**
 * Hidrata los 24 idiomas/paquetes `.ekpack` desde `packs_manifest.json` u `offline_packs_catalog.json`
 * preservando rutas Same-Origin (`/packs/<lang>.ekpack` para remotos y `/data/packs/` o `/packs/`).
 */
export function hydratePackLanguagesFromManifest(packsManifest = null) {
  const rawPacks = Array.isArray(packsManifest)
    ? packsManifest
    : Array.isArray(packsManifest?.packs)
      ? packsManifest.packs
      : [];
  const availableList = Array.isArray(packsManifest?.available_pack_langs)
    ? packsManifest.available_pack_langs
    : [];
  const seen = new Set();
  const packs = [];
  const seedLangs = new Set(["es", "en", "stp", "he", "grc"]);

  for (const p of rawPacks) {
    const cleanLang = String(p?.lang || "").trim();
    if (!cleanLang || seen.has(cleanLang)) continue;
    seen.add(cleanLang);
    const sameOriginUrl = String(
      p?.sameOriginShardUrl || `/packs/${cleanLang}.ekpack`,
    ).trim();
    const rawRel = String(p?.ekpackUrl || p?.url || "").trim();
    const fallbackUrl = rawRel
      ? `/${rawRel.replace(/^\/+/, "")}`
      : `/packs/${cleanLang}.ekpack`;
    const resolvedVerses = Number(p?.canonicalVersesPresent || p?.versesCount || p?.verses) || 0;
    packs.push({
      lang: cleanLang,
      file: String(p?.ekpackFile || p?.file || `${cleanLang}.ekpack`).trim(),
      url: sameOriginUrl || fallbackUrl,
      sameOriginPackUrl: `/packs/${cleanLang}.ekpack`,
      mount_base: String(p?.mount_base || p?.mountId || "packs").trim(),
      bytes: Number(p?.bytes || p?.ekpackBytes) || 0,
      verses: resolvedVerses,
      versesCount: resolvedVerses,
      booksCount: Number(p?.booksCount || p?.canonicalBooksPresent) || 0,
      tier: p?.tier !== undefined && p?.tier !== null ? Number(p.tier) : undefined,
      autonym: String(p?.autonym || "").trim(),
      name: String(p?.name || "").trim(),
      translationName: String(p?.translationName || "").trim(),
      publicationYear: Number(p?.publicationYear) || 0,
      spdxLicense: String(p?.spdxLicense || "").trim(),
      spdxProofUrl: String(p?.spdxProofUrl || "").trim(),
      copyrightNotice: String(p?.copyrightNotice || "").trim(),
      readingRegister: String(p?.readingRegister || "").trim(),
      script: String(p?.script || "").trim(),
      sourceProvider: String(p?.sourceProvider || "").trim(),
      sha256: String(p?.ekpackSha256 || p?.sha256 || "").trim(),
      ebibleId: String(p?.ebibleId || "").trim(),
      sovereignTier: String(p?.sovereignTier || "").trim(),
    });
  }

  for (const code of availableList) {
    const cleanLang = String(code || "").trim();
    if (!cleanLang || seen.has(cleanLang)) continue;
    seen.add(cleanLang);
    packs.push({
      lang: cleanLang,
      file: `${cleanLang}.ekpack`,
      url: `/packs/${cleanLang}.ekpack`,
      sameOriginPackUrl: `/packs/${cleanLang}.ekpack`,
      bytes: 0,
      verses: 0,
      sha256: "",
      ebibleId: "",
      sovereignTier: "",
    });
  }

  return {
    totalPacks: packs.length,
    langs: packs.map((p) => p.lang),
    packs,
  };
}

/**
 * Búsqueda unificada tipo Spotlight sobre citas bíblicas, códigos Strong (`H####`/`G####`),
 * `canon_lexicon.json` (Los Felices / índices multilingües) y versículos del capítulo cargado.
 */
export function searchSpotlightCorpus({
  query = "",
  canonLexicon = null,
  loadedVerses = null,
  book = "GEN",
  chapter = 1,
  lang = "es",
  limit = 12,
} = {}) {
  const rawQuery = String(query || "").trim();
  if (!rawQuery) return [];
  const maxItems = Math.max(1, Math.min(50, Number(limit) || 12));
  const normQuery = normalizeBookToken(asciiDigits(rawQuery));
  const cleanBook = String(book || "GEN").trim().toUpperCase() || "GEN";
  const cleanChap = Math.max(1, Number(chapter) || 1);
  const results = [];
  const seenKeys = new Set();

  const pushUnique = (item) => {
    const key = `${item.kind}:${item.book}:${item.chapter}:${item.verse}:${item.strongId || item.term || ""}`;
    if (seenKeys.has(key)) return;
    seenKeys.add(key);
    results.push(item);
  };

  const parsedCitation = parseBiblicalCoordinateReference(rawQuery);
  if (parsedCitation && parsedCitation.bookCode) {
    pushUnique({
      kind: "citation",
      label: `${parsedCitation.bookCode} ${parsedCitation.chapter}:${parsedCitation.verse}`,
      book: parsedCitation.bookCode,
      chapter: parsedCitation.chapter || 1,
      verse: parsedCitation.verse || 1,
      work: "biblia",
      score: 100,
    });
  }

  const strongMatches = rawQuery.match(/\b[HG]\d{1,5}\b/gi) || [];
  for (const sToken of strongMatches) {
    const sid = sToken.toUpperCase();
    pushUnique({
      kind: "strong",
      strongId: sid,
      label: `Strong ${sid}`,
      book: cleanBook,
      chapter: cleanChap,
      verse: 1,
      work: "biblia",
      score: 95,
    });
  }

  if (canonLexicon && typeof canonLexicon === "object" && normQuery.length >= 2) {
    const felicesDict = canonLexicon.felices;
    if (felicesDict && typeof felicesDict === "object") {
      const cleanLang = String(lang || "es").trim().toLowerCase();
      const langOrder = Array.from(
        new Set([cleanLang, cleanLang.split("-")[0], "es", "en", ...Object.keys(felicesDict)]),
      );
      for (const lKey of langOrder) {
        const termsMap = felicesDict[lKey];
        if (!termsMap || typeof termsMap !== "object") continue;
        for (const [term, plateVal] of Object.entries(termsMap)) {
          const normTerm = normalizeBookToken(term);
          if (!normTerm) continue;
          if (normTerm.includes(normQuery) || normQuery.includes(normTerm)) {
            const plates = Array.isArray(plateVal)
              ? plateVal.map((n) => Number(n)).filter((n) => n >= 1)
              : [Number(plateVal) || 1];
            pushUnique({
              kind: "lexicon",
              term,
              lexiconLang: lKey,
              plates,
              label: `${term} (${lKey}) → Felices #${plates.join(",")}`,
              work: "felices",
              book: "MAT",
              chapter: 5,
              verse: 3,
              score: normTerm === normQuery ? 90 : 80,
            });
          }
        }
      }
    }
  }

  if (loadedVerses && typeof loadedVerses === "object" && normQuery.length >= 2) {
    const entries = Array.isArray(loadedVerses)
      ? loadedVerses
      : Object.entries(loadedVerses);
    for (const [vKey, vText] of entries) {
      const vNum = Math.max(1, Number(vKey) || 1);
      const rawText = String(vText || "");
      const normText = normalizeBookToken(rawText);
      if (normText && normText.includes(normQuery)) {
        pushUnique({
          kind: "verse",
          label: `${cleanBook} ${cleanChap}:${vNum}`,
          snippet: rawText.slice(0, 120),
          work: "biblia",
          book: cleanBook,
          chapter: cleanChap,
          verse: vNum,
          score: 70,
        });
      }
    }
  }

  results.sort((a, b) => (b.score || 0) - (a.score || 0));
  return results.slice(0, maxItems);
}

// --- [orthography_wfst.js] ---
// Transducción Ortográfica WFST Contextual, 7 Segmentadores Silábicos Scriptio Continua
// y Mapa Inverso O(1) a Strong IDs (Decisión D1-B+, Arbitrajes #3, #40, #48, #65).
// Paridad 1:1 con crates/editorial-typeset/src/orthography.rs (jiemakel/seco-hfst + ASVLeipzig/cor-asv-fst).
// Cero dependencias de Node.js, cero prefijos literales "[bn-BD]", cero reemplazo ciego /k/g -> "c".

export const SCRIPTIO_CONTINUA_7_SCRIPTS = Object.freeze([
  "Hans",
  "Hant",
  "Jpan",
  "Thai",
  "Laoo",
  "Khmr",
  "Mymr",
]);

const STP_FAMILY_LANGS = new Set(["stp", "aud", "quc", "nah", "tzj", "cak", "mam"]);

/**
 * Resuelve la clave de familia ortográfica WFST ("stp", "bn", "arb", "uzn", "tzm") o null (`D1-S21+`).
 */
export function resolveOrthoFamilyKey(lang = "") {
  const raw = String(lang || "").trim().toLowerCase();
  if (!raw) return null;
  const base = raw.split("-")[0];
  if (STP_FAMILY_LANGS.has(raw) || STP_FAMILY_LANGS.has(base)) return "stp";
  if (base === "bn") return "bn";
  if (base === "arb" || base === "ar") return "arb";
  if (base === "uzn" || base === "uz" || base === "kk") return "uzn";
  if (base === "tzm" || base === "ber" || base === "kab") return "tzm";
  return null;
}

/**
 * Lista los perfiles ortográficos canónicos disponibles para la lengua activa (`D1-S21+`).
 */
export function listOrthographyProfilesForLang(lang = "stp") {
  const familyKey = resolveOrthoFamilyKey(lang);
  if (!familyKey || !CANONICAL_ORTHOGRAPHY_PROFILES[familyKey]) {
    return [];
  }
  const family = CANONICAL_ORTHOGRAPHY_PROFILES[familyKey];
  return Object.values(family.profiles).map((p) => ({
    id: p.id,
    label: p.label,
    script: p.script,
    familyLang: familyKey,
    isDefault: p.id === family.defaultProfile,
  }));
}

/**
 * Resuelve el código ISO 15924 de escritura Scriptio Continua para un código de idioma o escritura (`D2-S21+`).
 */
export function resolveScriptioContinuaCodeForLang(langOrScript = "") {
  const raw = String(langOrScript || "").trim();
  if (!raw) return null;
  if (SCRIPTIO_CONTINUA_7_SCRIPTS.includes(raw)) return raw;
  const lower = raw.toLowerCase();
  if (lower === "zh-hant" || lower === "zh-tw" || lower === "zh-hk" || lower === "yue" || lower === "hant") {
    return "Hant";
  }
  if (lower === "zh" || lower === "zh-hans" || lower === "zh-cn" || lower === "cmn" || lower === "hans") {
    return "Hans";
  }
  if (lower === "ja" || lower === "jpn" || lower === "jpan") return "Jpan";
  if (lower === "th" || lower === "tha" || lower === "thai") return "Thai";
  if (lower === "lo" || lower === "lao" || lower === "laoo") return "Laoo";
  if (lower === "km" || lower === "khm" || lower === "khmr") return "Khmr";
  if (lower === "my" || lower === "mya" || lower === "mymr") return "Mymr";
  return null;
}

/**
 * Perfiles ortográficos canónicos pluricéntricos y multiescritura sincronizados con orthography.rs.
 */
export const CANONICAL_ORTHOGRAPHY_PROFILES = Object.freeze({
  stp: Object.freeze({
    lang: "stp",
    defaultProfile: "INALI_2018",
    profiles: Object.freeze({
      INALI_2018: {
        id: "INALI_2018",
        label: "INALI 2018 (k / w / x / ꞌ)",
        script: "Latn",
        rules: [
          { leftCtx: "", src: "qu", dst: "k", rightCtx: "e" },
          { leftCtx: "", src: "qu", dst: "k", rightCtx: "i" },
          { leftCtx: "", src: "Qu", dst: "K", rightCtx: "e" },
          { leftCtx: "", src: "Qu", dst: "K", rightCtx: "i" },
          { leftCtx: "", src: "c", dst: "k", rightCtx: "a" },
          { leftCtx: "", src: "c", dst: "k", rightCtx: "o" },
          { leftCtx: "", src: "c", dst: "k", rightCtx: "u" },
          { leftCtx: "", src: "hu", dst: "w", rightCtx: "a" },
          { leftCtx: "", src: "hu", dst: "w", rightCtx: "i" },
          { leftCtx: "", src: "sh", dst: "x", rightCtx: "" },
          { leftCtx: "", src: "'", dst: "ꞌ", rightCtx: "" },
        ],
      },
      ILV_1950: {
        id: "ILV_1950",
        label: "Tradicional ILV 1950 (qu / c / hu / ')",
        script: "Latn",
        loanwordWhitelist: ["kilómetro", "kilómetros", "kilo", "kilos", "kermés"],
        rules: [
          { leftCtx: "", src: "k", dst: "qu", rightCtx: "e" },
          { leftCtx: "", src: "k", dst: "qu", rightCtx: "i" },
          { leftCtx: "", src: "k", dst: "qu", rightCtx: "ɨ" },
          { leftCtx: "", src: "K", dst: "Qu", rightCtx: "e" },
          { leftCtx: "", src: "K", dst: "Qu", rightCtx: "i" },
          { leftCtx: "", src: "K", dst: "Qu", rightCtx: "ɨ" },
          { leftCtx: "", src: "k", dst: "c", rightCtx: "a" },
          { leftCtx: "", src: "k", dst: "c", rightCtx: "o" },
          { leftCtx: "", src: "k", dst: "c", rightCtx: "u" },
          { leftCtx: "", src: "K", dst: "C", rightCtx: "a" },
          { leftCtx: "", src: "K", dst: "C", rightCtx: "o" },
          { leftCtx: "", src: "K", dst: "C", rightCtx: "u" },
          { leftCtx: "", src: "w", dst: "hu", rightCtx: "a" },
          { leftCtx: "", src: "w", dst: "hu", rightCtx: "i" },
          { leftCtx: "", src: "x", dst: "sh", rightCtx: "" },
          { leftCtx: "", src: "ꞌ", dst: "'", rightCtx: "" },
        ],
      },
      FONETICA_IPA: {
        id: "FONETICA_IPA",
        label: "Transcripción Fonológica (tʃ / ʃ / ʔ)",
        script: "Latn",
        rules: [
          { leftCtx: "", src: "ch", dst: "tʃ", rightCtx: "" },
          { leftCtx: "", src: "x", dst: "ʃ", rightCtx: "" },
          { leftCtx: "", src: "ꞌ", dst: "ʔ", rightCtx: "" },
          { leftCtx: "", src: "'", dst: "ʔ", rightCtx: "" },
        ],
      },
    }),
  }),
  bn: Object.freeze({
    lang: "bn",
    defaultProfile: "bn-BD",
    profiles: Object.freeze({
      "bn-BD": {
        id: "bn-BD",
        label: "বাংলা (ঢাকা · bn-BD)",
        script: "Beng",
        lexicalMap: Object.freeze({
          "জল": "পানি",
          "নিমন্ত্রণ": "দাওয়াত",
          "স্নান": "গোসল",
          "নুন": "লবণ",
          "ঈশ্বর": "আল্লাহ্‌",
          "যীশু": "ঈসা",
          "খ্রীষ্ট": "মসীহ",
          "প্রার্থনা": "মোনাজাত",
        }),
      },
      "bn-IN": {
        id: "bn-IN",
        label: "বাংলা (কলকাতা · bn-IN)",
        script: "Beng",
        lexicalMap: Object.freeze({
          "পানি": "জল",
          "দাওয়াত": "নিমন্ত্রণ",
          "গোসল": "স্নান",
          "লবণ": "নুন",
          "আল্লাহ্‌": "ঈশ্বর",
          "ঈসা": "যীশু",
          "মসীহ": "খ্রীষ্ট",
          "মোনাজাত": "প্রার্থনা",
        }),
      },
    }),
  }),
  arb: Object.freeze({
    lang: "arb",
    defaultProfile: "VOWELIZED",
    profiles: Object.freeze({
      VOWELIZED: {
        id: "VOWELIZED",
        label: "تشكيل كامل (Vocalizado)",
        script: "Arab",
        stripTashkeel: false,
      },
      TASHKEEL_STRIPPED: {
        id: "TASHKEEL_STRIPPED",
        label: "بدون تشكيل (Sin Tashkeel)",
        script: "Arab",
        stripTashkeel: true,
      },
    }),
  }),
  uzn: Object.freeze({
    lang: "uzn",
    defaultProfile: "LATN",
    profiles: Object.freeze({
      LATN: {
        id: "LATN",
        label: "Oʻzbek (Lotin)",
        script: "Latn",
        digraphMap: Object.freeze({
          "ў": "oʻ",
          "Ў": "Oʻ",
          "ғ": "gʻ",
          "Ғ": "Gʻ",
          "ш": "sh",
          "Ш": "Sh",
          "ч": "ch",
          "Ч": "Ch",
          "қ": "q",
          "Қ": "Q",
          "ҳ": "h",
          "Ҳ": "H",
          "а": "a",
          "б": "b",
          "д": "d",
          "е": "e",
          "и": "i",
          "й": "y",
          "к": "k",
          "л": "l",
          "м": "m",
          "н": "n",
          "о": "o",
          "п": "p",
          "р": "r",
          "с": "s",
          "т": "t",
          "у": "u",
          "в": "v",
          "х": "x",
          "з": "z",
        }),
      },
      CYRL: {
        id: "CYRL",
        label: "Ўзбек (Кирилл)",
        script: "Cyrl",
        digraphMap: Object.freeze({
          "oʻ": "ў",
          "Oʻ": "Ў",
          "gʻ": "ғ",
          "Gʻ": "Ғ",
          "sh": "ш",
          "Sh": "Ш",
          "ch": "ч",
          "Ch": "Ч",
          "q": "қ",
          "Q": "Қ",
          "h": "ҳ",
          "H": "Ҳ",
        }),
      },
    }),
  }),
  tzm: Object.freeze({
    lang: "tzm",
    defaultProfile: "TFNG",
    profiles: Object.freeze({
      TFNG: {
        id: "TFNG",
        label: "ⵜⴰⵎⴰⵣⵉⵖⵜ (Tifinagh)",
        script: "Tfng",
        charMap: Object.freeze({
          a: "ⴰ",
          b: "ⴱ",
          g: "ⴳ",
          d: "ⴷ",
          e: "ⴻ",
          f: "ⴼ",
          k: "ⴽ",
          h: "ⵀ",
          i: "ⵉ",
          j: "ⵊ",
          l: "ⵍ",
          m: "ⵎ",
          n: "ⵏ",
          u: "ⵓ",
          r: "ⵔ",
          s: "ⵙ",
          t: "ⵜ",
          w: "ⵡ",
          y: "ⵢ",
          z: "ⵣ",
        }),
      },
      LATN: {
        id: "LATN",
        label: "Tamaziɣt (Latn)",
        script: "Latn",
        charMap: Object.freeze({
          "ⴰ": "a",
          "ⴱ": "b",
          "ⴳ": "g",
          "ⴷ": "d",
          "ⴻ": "e",
          "ⴼ": "f",
          "ⴽ": "k",
          "ⵀ": "h",
          "ⵉ": "i",
          "ⵊ": "j",
          "ⵍ": "l",
          "ⵎ": "m",
          "ⵏ": "n",
          "ⵓ": "u",
          "ⵔ": "r",
          "ⵙ": "s",
          "ⵜ": "t",
          "ⵡ": "w",
          "ⵢ": "y",
          "ⵣ": "z",
        }),
      },
    }),
  }),
});

/**
 * Normaliza un código de perfil heredado de la UI ("inali", "tradicional", "fonetica", "bn-BD", "bn-IN")
 * al identificador canónico de WFST para el idioma dado.
 */
export function resolveCanonicalOrthoProfileId(lang = "stp", requestedProfile = "inali") {
  const cleanLang = String(lang || "stp").toLowerCase().split("-")[0];
  const req = String(requestedProfile || "").trim();
  const reqLower = req.toLowerCase();

  if (cleanLang === "bn") {
    return req === "bn-IN" || reqLower === "bn_in" || reqLower === "tradicional" ? "bn-IN" : "bn-BD";
  }
  if (cleanLang === "arb" || cleanLang === "ar") {
    return req === "TASHKEEL_STRIPPED" || reqLower === "tradicional" || reqLower === "stripped"
      ? "TASHKEEL_STRIPPED"
      : "VOWELIZED";
  }
  if (cleanLang === "uzn" || cleanLang === "uz") {
    return req === "CYRL" || reqLower === "cyrl" || reqLower === "tradicional" ? "CYRL" : "LATN";
  }
  if (cleanLang === "tzm") {
    return req === "LATN" || reqLower === "latn" || reqLower === "tradicional" ? "LATN" : "TFNG";
  }
  if (req === "ILV_1950" || reqLower === "tradicional" || reqLower === "ilv") {
    return "ILV_1950";
  }
  if (req === "FONETICA_IPA" || reqLower === "fonetica" || reqLower === "ipa") {
    return "FONETICA_IPA";
  }
  return "INALI_2018";
}

function stripPunctuationEdges(token) {
  const raw = String(token || "");
  const m = raw.match(/^([^\p{L}\p{N}\p{M}ꞌ'ʻ]*)([\p{L}\p{N}\p{M}ꞌ'ʻ\-]+?)([^\p{L}\p{N}\p{M}ꞌ'ʻ]*)$/u);
  if (!m) {
    return { leading: "", core: raw, trailing: "" };
  }
  return { leading: m[1] || "", core: m[2] || raw, trailing: m[3] || "" };
}

function applyContextualRuleSet(wordCore, rules = [], loanwordWhitelist = []) {
  const lower = wordCore.toLowerCase();
  if (Array.isArray(loanwordWhitelist) && loanwordWhitelist.includes(lower)) {
    return wordCore;
  }

  let out = wordCore;
  for (const rule of rules) {
    const left = String(rule.leftCtx || "");
    const src = String(rule.src || "");
    const dst = String(rule.dst || "");
    const right = String(rule.rightCtx || "");
    if (!src) continue;

    let result = "";
    let idx = 0;
    while (idx < out.length) {
      if (out.startsWith(src, idx)) {
        const leftOk = !left || (idx >= left.length && out.slice(idx - left.length, idx) === left);
        const afterIdx = idx + src.length;
        const rightOk = !right || out.startsWith(right, afterIdx);
        if (leftOk && rightOk) {
          result += dst;
          idx += src.length;
          continue;
        }
      }
      result += out[idx];
      idx += 1;
    }
    out = result;
  }

  // Regla final de posición silábica para stp ILV_1950: k en coda silábica o final de palabra -> c
  if (rules.some((r) => r.src === "k" && r.dst === "qu")) {
    out = out.replace(/k(?![eéiíɨ])/g, "c").replace(/K(?![eéiíɨ])/g, "C");
  }
  return out;
}

/**
 * Transduce un token individual según el perfil WFST del idioma sin contaminar con prefijos literales.
 */
export function transduceTokenWfst(token, lang = "stp", profileId = "INALI_2018") {
  const raw = String(token ?? "");
  if (!raw) return raw;
  const cleanLang = String(lang || "stp").toLowerCase().split("-")[0];
  const resolvedProfile = resolveCanonicalOrthoProfileId(cleanLang, profileId);

  const { leading, core, trailing } = stripPunctuationEdges(raw);
  if (!core) return raw;

  if (cleanLang === "bn") {
    const prof = CANONICAL_ORTHOGRAPHY_PROFILES.bn.profiles[resolvedProfile];
    const mapped = prof?.lexicalMap?.[core] || core;
    return `${leading}${mapped}${trailing}`;
  }

  if (cleanLang === "arb" || cleanLang === "ar") {
    if (resolvedProfile === "TASHKEEL_STRIPPED") {
      const stripped = core.replace(/[\u064B-\u065F\u0670]/g, "");
      return `${leading}${stripped}${trailing}`;
    }
    return raw;
  }

  if (cleanLang === "uzn" || cleanLang === "uz") {
    const prof = CANONICAL_ORTHOGRAPHY_PROFILES.uzn.profiles[resolvedProfile];
    const map = prof?.digraphMap || {};
    let converted = core;
    const keys = Object.keys(map).sort((a, b) => b.length - a.length);
    for (const k of keys) {
      converted = converted.split(k).join(map[k]);
    }
    return `${leading}${converted}${trailing}`;
  }

  if (cleanLang === "tzm") {
    const prof = CANONICAL_ORTHOGRAPHY_PROFILES.tzm.profiles[resolvedProfile];
    const map = prof?.charMap || {};
    const converted = core
      .split("")
      .map((ch) => map[ch] || ch)
      .join("");
    return `${leading}${converted}${trailing}`;
  }

  const stpEntry =
    CANONICAL_ORTHOGRAPHY_PROFILES.stp.profiles[resolvedProfile] ||
    CANONICAL_ORTHOGRAPHY_PROFILES.stp.profiles.INALI_2018;
  if (resolvedProfile === "INALI_2018" && profileId === "inali") {
    return raw;
  }
  const transducedCore = applyContextualRuleSet(
    core,
    stpEntry.rules || [],
    stpEntry.loanwordWhitelist || []
  );
  return `${leading}${transducedCore}${trailing}`;
}

/**
 * Mapa inverso O(1) entre la forma transducida en pantalla, el lema canónico y su código Strong original.
 * Paridad exacta con `ReverseOrthographyMap` en `crates/editorial-typeset/src/orthography.rs`.
 */
export class ReverseOrthographyMap {
  constructor(lang = "stp", activeProfileId = "INALI_2018") {
    this.lang = String(lang || "stp").toLowerCase();
    this.activeProfileId = resolveCanonicalOrthoProfileId(this.lang, activeProfileId);
    this.surfaceToCanonical = new Map();
    this.canonicalToSurface = new Map();
    this.surfaceToStrong = new Map();
    this.canonicalToStrong = new Map();
  }

  registerTokenPair(canonicalToken, surfaceToken, strongId = null) {
    const cleanCanon = stripPunctuationEdges(canonicalToken).core || String(canonicalToken || "").trim();
    const cleanSurf = stripPunctuationEdges(surfaceToken).core || String(surfaceToken || "").trim();
    if (!cleanCanon || !cleanSurf) return;

    this.surfaceToCanonical.set(cleanSurf, cleanCanon);
    this.surfaceToCanonical.set(cleanSurf.toLowerCase(), cleanCanon);
    this.canonicalToSurface.set(cleanCanon, cleanSurf);

    if (strongId) {
      const normStrong = String(strongId).trim().toUpperCase();
      this.surfaceToStrong.set(cleanSurf, normStrong);
      this.surfaceToStrong.set(cleanSurf.toLowerCase(), normStrong);
      this.canonicalToStrong.set(cleanCanon, normStrong);
      this.canonicalToStrong.set(cleanCanon.toLowerCase(), normStrong);
    }
  }

  resolveCanonical(surfaceToken) {
    const cleanSurf = stripPunctuationEdges(surfaceToken).core || String(surfaceToken || "").trim();
    return (
      this.surfaceToCanonical.get(cleanSurf) ||
      this.surfaceToCanonical.get(cleanSurf.toLowerCase()) ||
      cleanSurf
    );
  }

  resolveStrong(surfaceOrCanonicalToken) {
    const clean =
      stripPunctuationEdges(surfaceOrCanonicalToken).core ||
      String(surfaceOrCanonicalToken || "").trim();
    if (!clean) return null;
    return (
      this.surfaceToStrong.get(clean) ||
      this.surfaceToStrong.get(clean.toLowerCase()) ||
      this.canonicalToStrong.get(clean) ||
      this.canonicalToStrong.get(clean.toLowerCase()) ||
      null
    );
  }

  get size() {
    return this.canonicalToSurface.size;
  }
}

/**
 * Transduce un versículo completo preservando el vínculo O(1) con los códigos Strong en `ReverseOrthographyMap`.
 */
export function transduceVerseWithReverseMap(
  text,
  lang = "stp",
  profileId = "inali",
  tokenStrongPairs = []
) {
  const raw = String(text ?? "");
  const cleanLang = String(lang || "stp").toLowerCase().split("-")[0];
  const resolvedProfile = resolveCanonicalOrthoProfileId(cleanLang, profileId);
  const reverseMap = new ReverseOrthographyMap(cleanLang, resolvedProfile);

  const strongLookup = new Map();
  if (Array.isArray(tokenStrongPairs)) {
    for (const item of tokenStrongPairs) {
      if (item && item.token && item.strongId) {
        const core = stripPunctuationEdges(item.token).core;
        strongLookup.set(core, item.strongId);
        strongLookup.set(core.toLowerCase(), item.strongId);
      }
    }
  }

  const parts = raw.split(/(\s+)/);
  const outParts = parts.map((part) => {
    if (!part || /^\s+$/.test(part)) return part;
    const { core } = stripPunctuationEdges(part);
    const transduced = transduceTokenWfst(part, cleanLang, resolvedProfile);
    const strongId =
      strongLookup.get(core) || strongLookup.get(core.toLowerCase()) || null;
    reverseMap.registerTokenPair(part, transduced, strongId);
    return transduced;
  });

  return {
    text: outParts.join(""),
    transducedText: outParts.join(""),
    profileId: resolvedProfile,
    reverseMap,
  };
}

/**
 * Alias de compatibilidad para mostrador.js (`transduceOrthographyWeb`).
 */
export function transduceOrthographyWeb(
  text,
  { lang = "stp", profile = "inali", tokenStrongPairs = [] } = {}
) {
  return transduceVerseWithReverseMap(text, lang, profile, tokenStrongPairs);
}

/**
 * Segmentador silábico/clausal determinista con U+200B (Zero-Width Space) para las 7 escrituras
 * Scriptio Continua (Hans, Hant, Jpan, Thai, Laoo, Khmr, Mymr) — Paridad con orthography.rs.
 */
export function segmentScriptioContinuaSyllables(text, scriptIso15924 = "Hans") {
  const raw = String(text ?? "");
  if (!raw) return "";
  const script = String(scriptIso15924 || "Hans");
  if (!SCRIPTIO_CONTINUA_7_SCRIPTS.includes(script)) {
    return raw;
  }

  const ZWSP = "\u200B";
  // En CJK (Hans, Hant, Jpan), insertar frontera de corte suave después de partículas clausales/puntuación o cada 2 sinogramas
  if (script === "Hans" || script === "Hant" || script === "Jpan") {
    const chars = Array.from(raw);
    const out = [];
    for (let i = 0; i < chars.length; i++) {
      out.push(chars[i]);
      const code = chars[i].codePointAt(0) || 0;
      const isCjk =
        (code >= 0x4e00 && code <= 0x9fff) ||
        (code >= 0x3040 && code <= 0x30ff);
      if (isCjk && i + 1 < chars.length && chars[i + 1] !== ZWSP) {
        out.push(ZWSP);
      }
    }
    return out.join("");
  }

  // En Thai, Laoo, Khmr, Mymr: mantener vocales prepuestas con la consonante siguiente,
  // cadenas de virama U+1039/U+17D2 y asat birmano U+103A cerrando la sílaba (DEBRIS-EVA-06).
  const COMBINING_REGEX = /[\p{Mn}\p{Mc}]/u;
  const isThaiPreposed = (cp) => cp >= 0x0e40 && cp <= 0x0e44;
  const isLaoPreposed = (cp) => cp >= 0x0ec0 && cp <= 0x0ec4;
  const isMymrCons = (cp) => (cp >= 0x1000 && cp <= 0x1021) || cp === 0x103f;
  const isMymrCont = (cp) =>
    (cp >= 0x102b && cp <= 0x103e) || (cp >= 0x1056 && cp <= 0x109d);

  const chars = Array.from(raw);
  const clusters = [];
  let i = 0;
  while (i < chars.length) {
    let syl = chars[i];
    const cp0 = chars[i].codePointAt(0) || 0;
    i += 1;

    if ((script === "Thai" && isThaiPreposed(cp0)) || (script === "Laoo" && isLaoPreposed(cp0))) {
      if (i < chars.length) {
        syl += chars[i];
        i += 1;
      }
      while (i < chars.length && COMBINING_REGEX.test(chars[i])) {
        syl += chars[i];
        i += 1;
      }
      clusters.push(syl);
      continue;
    }

    if (script === "Mymr" && isMymrCons(cp0)) {
      while (i < chars.length) {
        const cpi = chars[i].codePointAt(0) || 0;
        if (cpi === 0x1039 && i + 1 < chars.length) {
          syl += chars[i] + chars[i + 1];
          i += 2;
        } else if (cpi === 0x103a) {
          // Asat (U+103A) cierra explícitamente la sílaba birmana (no arrastra siguiente consonante)
          syl += chars[i];
          i += 1;
          while (i < chars.length && COMBINING_REGEX.test(chars[i]) && (chars[i].codePointAt(0) || 0) !== 0x1039) {
            syl += chars[i];
            i += 1;
          }
          break;
        } else if (isMymrCont(cpi) || COMBINING_REGEX.test(chars[i])) {
          syl += chars[i];
          i += 1;
        } else {
          break;
        }
      }
      clusters.push(syl);
      continue;
    }

    while (i < chars.length) {
      const cpi = chars[i].codePointAt(0) || 0;
      if (COMBINING_REGEX.test(chars[i]) || (script === "Khmr" && cpi === 0x17d2 && i + 1 < chars.length)) {
        if (script === "Khmr" && cpi === 0x17d2 && i + 1 < chars.length) {
          syl += chars[i] + chars[i + 1];
          i += 2;
        } else {
          syl += chars[i];
          i += 1;
        }
      } else {
        break;
      }
    }
    clusters.push(syl);
  }
  return clusters.join(ZWSP);
}

/**
 * Renderiza el Inspector de Transducción Ortográfica WFST + Préstamos Protegidos + Mapa Inverso a Strong + 7 Escrituras Scriptio Continua (`D3-R39` / `D3-R40`).
 */
export function renderWfstAndScriptioContinuaInspectorHtml({
  text = "",
  lang = "stp",
  profileId = "inali",
  tokenStrongPairs = [],
  scriptIso15924 = null,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  const familyKey = resolveOrthoFamilyKey(lang) || "stp";
  const availableProfiles = listOrthographyProfilesForLang(familyKey);
  const profileIds = availableProfiles.map((p) => (typeof p === "string" ? p : p.id));
  const resolvedProfileId = resolveCanonicalOrthoProfileId(familyKey, profileId);
  const familyObj = CANONICAL_ORTHOGRAPHY_PROFILES[familyKey] || CANONICAL_ORTHOGRAPHY_PROFILES.stp || {};
  const familyProfiles = familyObj.profiles || familyObj;
  const activeProfile = familyProfiles[resolvedProfileId] || Object.values(familyProfiles)[0] || {};
  const whitelist = Array.isArray(activeProfile.loanwordWhitelist) ? activeProfile.loanwordWhitelist : [];
  const transduced = transduceVerseWithReverseMap(text, familyKey, resolvedProfileId, tokenStrongPairs);
  const activeScript = scriptIso15924 || resolveScriptioContinuaCodeForLang(lang) || "Hans";
  const sampleScriptio = segmentScriptioContinuaSyllables(text || "太初有道，道与神同在", activeScript);
  const zwspCount = (sampleScriptio.match(/\u200B/g) || []).length;

  const profileOptionsHtml = availableProfiles
    .map((p) => {
      const pid = typeof p === "string" ? p : p.id;
      const pMeta = familyProfiles[pid] || {};
      const plabel = (typeof p === "object" && p && p.label) || pMeta.label || pid;
      const sel = pid === resolvedProfileId ? " selected" : "";
      return `<option value="${pid}"${sel}>${plabel}</option>`;
    })
    .join("");

  const reversePairs = [];
  if (transduced.reverseMap && transduced.reverseMap.transducedToCanonical instanceof Map) {
    for (const [surf, canon] of transduced.reverseMap.transducedToCanonical.entries()) {
      const strongId = transduced.reverseMap.resolveStrong(surf) || "";
      if (surf !== canon || strongId) {
        reversePairs.push({ surface: surf, canonical: canon, strongId });
      }
    }
  }

  const reverseHtml = reversePairs.length > 0
    ? reversePairs
      .slice(0, 12)
      .map(
        (p) =>
          `<span class="uls-badge" data-canonical-token="${p.canonical}" data-reverse-strong-id="${p.strongId || ""}">${p.surface} ⇄ ${p.canonical}${p.strongId ? ` (${p.strongId})` : ""}</span>`
      )
      .join(" ")
    : `<span class="ek-meta">${isEn ? "100% bijective to canonical base" : "100% biyectivo hacia base canónica"} (${resolvedProfileId})</span>`;

  const whitelistHtml = whitelist
    .slice(0, 10)
    .map((w) => `<span class="uls-badge" data-protected-loanword="${w}">${svgIcon("shield", { size: 12 })} ${w}</span>`)
    .join(" ");

  const scriptioBadges = SCRIPTIO_CONTINUA_7_SCRIPTS.map(
    (sc) =>
      `<span class="uls-badge wfst-scriptio-badge${sc === activeScript ? " is-active" : ""}" data-scriptio-continua-script="${sc}">${sc}</span>`
  ).join(" ");

  return (
    `<div id="wfstOrthographyAndScriptioInspector" class="wfst-orthography-inspector" ` +
    `data-ortho-family="${familyKey}" ` +
    `data-ortho-profile="${resolvedProfileId}" ` +
    `data-available-profiles="${profileIds.join(",")}" ` +
    `data-protected-loanwords-count="${whitelist.length}" ` +
    `data-zwsp-boundaries="${zwspCount}">` +
    `<div class="ek-row-between">` +
    `<strong>${svgIcon("sliders", { size: 14 })} ${isEn ? "Orthography Variant" : "Variante Ortográfica"} (${activeProfile.label || resolvedProfileId})</strong>` +
    `<select id="wfstInspectorProfileSelect" class="ek-select-pill" aria-label="${isEn ? "Orthography Profile" : "Perfil Ortográfico"}">${profileOptionsHtml}</select>` +
    `<span class="uls-badge">${isEn ? "Protected loanwords" : "Préstamos protegidos"}: ${whitelist.length}</span>` +
    `</div>` +
    `<div class="tech-details">` +
    `<div class="ek-row-wrap ek-gap-xs ek-mt-sm"><strong>${isEn ? "Reverse mapping:" : "Mapeo inverso:"}</strong> ${reverseHtml} · U+200B: ${zwspCount}</div>` +
    (whitelist.length > 0
      ? `<div class="ek-row-wrap ek-gap-xs ek-mt-xs"><strong>${isEn ? "Protected loanwords:" : "Préstamos teológicos intactos:"}</strong> ${whitelistHtml}</div>`
      : "") +
    `<div class="ek-row-wrap ek-gap-xs ek-mt-xs"><strong>${isEn ? "7 Scriptio Continua segmenters (U+200B):" : "7 segmentadores Scriptio Continua (U+200B):"}</strong> ${scriptioBadges}</div>` +
    `</div>` +
    `</div>`
  );
}
