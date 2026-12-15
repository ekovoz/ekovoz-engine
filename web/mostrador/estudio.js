import { svgIcon, escapeHtml } from "./bridge_and_chapter.js";
import { MATRIX_ROW_COLUMNS } from "./data_layer_wasm_codecs.js";
import {
  getHydratedCulturalGlossesMap,
  CANONICAL_TSK_ECHOES,
  NSM_ES_TO_EN_PHRASES,
  SDBH_HIERARCHICAL_PREFIXES,
  SEMANTIC_TAG_GLOSSARY,
  VERSE_SPECIFIC_TSK_ECHOES,
  resolveBicanonicalDivergence,
  renderPhilologyRosettaInspectorHtml,
  buildCompactVersificationSummary,
} from "./estudio_rosetta_and_realia.js";
export { buildCompactVersificationSummary };
import { humanizeUiCopy } from "./i18n.js";
import { renderStudyMasterStripHtml, selectStudyMasterWordIndex } from "./surface_contracts.js";

// --- [study_word_pager.js] ---
// ============================================================================
// web/mostrador/study_word_pager.js — Paginador Foveal de 20 Palabras (Gaveta Estudio)
// Evita desbordamiento vertical >3.5x en capítulos largos (Salmo 119) y desacopla Study LOC.
// ============================================================================

export function resolveDefaultStudyPageSize(win = globalThis?.window) {
  const w = Number(win?.innerWidth || 0);
  return w > 0 && w < 768 ? 8 : 18;
}

export function sliceStudyWordsPage(rows = [], page = 1, pageSize = 20) {
  const safeRows = Array.isArray(rows) ? rows : [];
  const totalItems = safeRows.length;
  const limit = Math.max(1, Number(pageSize) || 20);
  const totalPages = Math.max(1, Math.ceil(totalItems / limit));
  const safePage = Math.max(1, Math.min(totalPages, Number(page) || 1));
  const startIndex = (safePage - 1) * limit;
  const endIndex = Math.min(totalItems, startIndex + limit);
  return {
    items: safeRows.slice(startIndex, endIndex),
    page: safePage,
    pageSize: limit,
    totalPages,
    totalItems,
    startIndex,
    endIndex,
  };
}

export function renderStudyWordPagerHtml({
  page = 1,
  totalPages = 1,
  totalItems = 0,
  startIndex = 0,
  endIndex = 0,
  pageSize = 18,
  uiLocale = "es",
} = {}) {
  if (totalItems < 5 && totalPages <= 1) return "";
  if (totalItems <= 0) return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const prevDisabled = page <= 1 ? " disabled" : "";
  const nextDisabled = page >= totalPages ? " disabled" : "";
  const stepN = Math.max(5, Math.min(18, Number(pageSize) || 18));
  const rangeText = `${startIndex + 1}–${endIndex} / ${totalItems} · 5–18`;
  return (
    `<nav id="studyWordPagerBar" class="ek-row-between ek-mt-xs" data-study-pager-window="5-18" aria-label="${isEn ? "Word list pagination" : "Paginación de palabras"}">` +
    `<button type="button" class="uls-chip" data-study-word-page="prev" data-target-page="${Math.max(1, page - 1)}"${prevDisabled}>← ${isEn ? `Prev ${stepN}` : `${stepN} anteriores`}</button>` +
    `<span class="ek-meta">${rangeText}</span>` +
    `<button type="button" class="uls-chip" data-study-word-page="next" data-target-page="${Math.min(totalPages, page + 1)}"${nextDisabled}>${isEn ? `Next ${stepN}` : `${stepN} siguientes`} →</button>` +
    `</nav>`
  );
}

export function bindStudyWordPagerEvents({ containerEl, state, onPageChange } = {}) {
  if (!containerEl || typeof containerEl.addEventListener !== "function") return false;
  if (containerEl._studyPagerBound) return true;
  containerEl._studyPagerBound = true;
  containerEl.addEventListener("click", (ev) => {
    const btn = ev?.target?.closest?.("[data-study-word-page]");
    if (!btn || btn.disabled) return;
    const targetPage = Math.max(1, Number(btn.getAttribute?.("data-target-page")) || 1);
    if (state && typeof state === "object") {
      state.studyWordPage = targetPage;
    }
    if (typeof onPageChange === "function") {
      onPageChange(targetPage);
    }
  });
  return true;
}

// --- [study_verse_viewmodel.js] ---
// ============================================================================
// web/mostrador/study_verse_viewmodel.js — View-Model Puro de Versículo en Estudio
// Costura L0 ∂(C) = 0 sin DOM (`SLICE-EKO-HIG3-04` · D1-HIG3 / D5-HIG3 / D9-HIG3):
// Unifica el régimen textual real (AT Hebreo vs NT Griego), la selección del
// token léxico primario (`isLexicalRow`) y la síntesis compacta de versificación.
// ============================================================================

const NT_BOOK_CODES = new Set([
  "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH",
  "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS",
  "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
]);

/**
 * Resuelve la tradición de texto base según el testamento real del libro.
 * Evita etiquetar libros del Nuevo Testamento griego (p. ej. `ROM 8:28`) como `MT` (Texto Masorético).
 */
export function resolveTestamentRegime(book = "GEN", chapter = 1, verse = 1, rawBicanon = null, uiLocale = "es") {
  const cleanBook = String(book || "GEN").trim().toUpperCase();
  const isNt = NT_BOOK_CODES.has(cleanBook);
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const ref = `${cleanBook}.${Math.max(1, Number(chapter) || 1)}.${Math.max(1, Number(verse) || 1)}`;
  const sourceTradition = isNt ? "SBLGNT" : "MT";

  if (!rawBicanon || !rawBicanon.hasDivergence) {
    return {
      isNt,
      sourceTradition,
      regime: rawBicanon?.regime || "ALIGNED_CANONICAL",
      hasDivergence: false,
      mtRef: rawBicanon?.mtRef || ref,
      occidentalRef: rawBicanon?.occidentalRef || ref,
      lxxRef: rawBicanon?.lxxRef || ref,
      label: isNt
        ? (isEn ? `Greek NT (${ref})` : `NT Griego (${ref})`)
        : (isEn ? `MT = Western (${ref})` : `MT = Occidental (${ref})`),
    };
  }

  return {
    isNt,
    sourceTradition,
    regime: rawBicanon.regime,
    hasDivergence: true,
    mtRef: rawBicanon.mtRef || ref,
    occidentalRef: rawBicanon.occidentalRef || ref,
    lxxRef: rawBicanon.lxxRef || ref,
    label: isNt ? String(rawBicanon.label || "").replace(/^MT\b/, "NT Griego") : rawBicanon.label,
  };
}

/**
 * Selecciona el primer token léxico con contenido significativo de `activeRows`,
 * evitando anclar encabezados a palabras funcionales de clase cerrada (p. ej. `G3708 ἰδού`).
 */
export function selectPrimaryLexicalToken(activeRows = [], isLexicalRow = null, fallbackStrong = "") {
  const rows = Array.isArray(activeRows) ? activeRows : [];
  const checkLexical = typeof isLexicalRow === "function"
    ? isLexicalRow
    : (r) => Boolean(r?.c07_strong_id && r.c07_strong_id !== "∅");

  const lexical = rows.find((r) => checkLexical(r));
  if (lexical?.c07_strong_id) {
    return { strongId: String(lexical.c07_strong_id), row: lexical };
  }
  const withStrong = rows.find((r) => r?.c07_strong_id && r.c07_strong_id !== "∅");
  if (withStrong?.c07_strong_id) {
    return { strongId: String(withStrong.c07_strong_id), row: withStrong };
  }
  const fallback = fallbackStrong || (rows[0]?.c07_strong_id && rows[0].c07_strong_id !== "∅" ? rows[0].c07_strong_id : "H0430");
  return { strongId: String(fallback), row: rows[0] || null };
}

/**
 * Resume la tabla de correspondencias `ENG ↔ ORG` en 1 línea compacta para mantener
/**
 * Resuelve la ancla Strong inicial del pasaje evitando `H0430` en NT (usa `G2316` como respaldo NT).
 */
export function resolveDefaultStrongForPassage(book = "GEN", activeRows = [], fallbackStrong = "") {
  const cleanFallback = String(fallbackStrong || "").trim().toUpperCase();
  if (cleanFallback && cleanFallback !== "∅") return cleanFallback;
  const rows = Array.isArray(activeRows) ? activeRows : [];
  for (const r of rows) {
    const s = String(r?.c07_strong_id || r?.strong_id || r?.strong || "").trim().toUpperCase();
    if (s && s !== "∅") return s;
  }
  const cleanBook = String(book || "GEN").trim().toUpperCase();
  return NT_BOOK_CODES.has(cleanBook) ? "G2316" : "H0430";
}

/**
 * Suprime etiquetas vacías tipo `Sentido básico: ∅` devolviendo cadena vacía cuando no hay sentido válido.
 */
function formatNonEmptyCoreMeaning(raw = "", uiLocale = "es") {
  const clean = String(raw || "").trim();
  if (!clean || /^(?:∅|—|-|none|null|prim:\s*(?:∅|none|-))$/i.test(clean)) return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  return `${isEn ? "Core meaning" : "Sentido básico"}: ${clean}`;
}

/**
 * Separa filas léxicas de contenido y partículas funcionales para focalizar `02a`/`02b`.
 */
function partitionContentAndFunctionRows(rows = [], isClosedClassFn = null) {
  const list = Array.isArray(rows) ? rows : [];
  const contentRows = [];
  const functionRows = [];
  for (const r of list) {
    const strong = String(r?.c07_strong_id || r?.strong_id || "").trim();
    const hasStrong = Boolean(strong && strong !== "∅");
    const isFunc =
      typeof isClosedClassFn === "function" &&
      !strong.includes("+") &&
      isClosedClassFn(r?.c11_semantic_domain, r?.c09_macula_role, r?.c08_morph_code, r?.c13_nsm_65);
    if (hasStrong && !isFunc) contentRows.push(r);
    else functionRows.push(r);
  }
  return { contentRows, functionRows };
}

const GREEK_TRANSLIT_MAP = {
  α: "a", β: "b", γ: "g", δ: "d", ε: "e", ζ: "z", η: "ē", θ: "th",
  ι: "i", κ: "k", λ: "l", μ: "m", ν: "n", ξ: "x", ο: "o", π: "p",
  ρ: "r", σ: "s", ς: "s", τ: "t", υ: "y", φ: "ph", χ: "ch", ψ: "ps", ω: "ō",
};

export function transliteratePolytonicGreek(raw = "") {
  const src = String(raw || "").trim();
  if (!src || src === "∅") return "";
  return src
    .split(/(\s+)/)
    .map((part) => {
      if (/^\s+$/.test(part)) return part;
      const nfd = part.normalize("NFD");
      const hasRough = /\u0314/.test(nfd);
      const stripped = nfd.replace(/[\u0300-\u036f]/g, "");
      let out = "";
      for (let i = 0; i < stripped.length; i += 1) {
        const ch = stripped[i];
        const lower = ch.toLowerCase();
        const nextLower = stripped[i + 1]?.toLowerCase() || "";
        let piece = "";
        if (lower === "ο" && nextLower === "υ") {
          piece = "ou";
          i += 1;
        } else if (GREEK_TRANSLIT_MAP[lower]) {
          piece = GREEK_TRANSLIT_MAP[lower];
        } else {
          piece = ch;
        }
        if (ch !== lower && piece.length > 0) {
          piece = piece.charAt(0).toUpperCase() + piece.slice(1);
        }
        out += piece;
      }
      if (hasRough && out && !/^h/i.test(out)) {
        const startsUpper = out.charAt(0) !== out.charAt(0).toLowerCase();
        out = (startsUpper ? "H" : "h") + out.charAt(0).toLowerCase() + out.slice(1);
      }
      return out;
    })
    .join("");
}

export function repairGreekTranslitIfCorrupt(origText = "", rawTranslit = "") {
  const origStr = String(origText || "").trim();
  const rawStr = String(rawTranslit || "").trim();
  if (!origStr || !/[\u0370-\u03ff\u1f00-\u1fff]/.test(origStr)) {
    return rawStr || "∅";
  }
  const expected = transliteratePolytonicGreek(origStr);
  if (!expected) return rawStr || "∅";
  if (!rawStr || rawStr === "∅" || rawStr === origStr || /[\u0370-\u03ff\u1f00-\u1fff]/.test(rawStr)) {
    return expected;
  }
  const gotLetters = rawStr.replace(/[^a-zA-ZēōĒŌ]/g, "");
  const expLetters = expected.replace(/[^a-zA-ZēōĒŌ]/g, "");
  const expVowels = (expLetters.match(/[aeiouyēō]/gi) || []).length;
  const gotVowels = (gotLetters.match(/[aeiouyēō]/gi) || []).length;
  if (
    gotLetters.length < Math.max(2, Math.floor(expLetters.length * 0.75)) ||
    (expVowels > 0 && gotVowels < expVowels)
  ) {
    return expected;
  }
  return rawStr;
}

const CLOSED_CLASS_GREEK_SURFACES = new Set([
  "το", "τὸ", "δε", "δὲ", "δ'", "και", "καὶ", "ο", "ὁ", "η", "ἡ", "οι", "οἱ", "αι", "αἱ",
  "τα", "τὰ", "του", "τοῦ", "της", "τῆς", "των", "τῶν", "τοις", "τοῖς", "ταις", "ταῖς",
  "τον", "τὸν", "την", "τὴν", "εν", "ἐν", "εις", "εἰς", "εκ", "ἐκ", "εξ", "ἐξ", "προς", "πρὸς",
  "δια", "διὰ", "γαρ", "γὰρ", "ουν", "οὖν", "οτι", "ὅτι", "μη", "μὴ", "ου", "οὐ", "ουκ", "οὐκ",
  "αλλα", "ἀλλὰ", "αλλ'", "ἀλλ'", "ουν", "ως", "ὡς", "τε", "ει", "εἰ", "αν", "ἄν",
]);

function isClosedClassKeyWordToken(row = {}, isClosedClassFn = null) {
  if (typeof isClosedClassFn === "function" && isClosedClassFn(row.c12_pragmatic_focus, row.c09_macula_role, row.c08_morph_code, "")) {
    return true;
  }
  const morph = String(row.c08_morph_code || "").trim().toUpperCase();
  if (/^(DET|CONJ|PREP|PART|T-)/.test(morph)) return true;
  const surf = String(row.c05_orig_text || row.c04_lemma || "").trim().toLowerCase().normalize("NFC");
  const stripped = surf.normalize("NFD").replace(/[\u0300-\u036f]/g, "");
  return CLOSED_CLASS_GREEK_SURFACES.has(surf) || CLOSED_CLASS_GREEK_SURFACES.has(stripped);
}

export function extractVerseKeyWords(rawRows = [], targetVerseNum = 1, isClosedClassFn = null, uiLocale = "es") {
  const vNum = Number(targetVerseNum || 1);
  const rowsArr = Array.isArray(rawRows) ? rawRows : [];
  const normRows = rowsArr
    .map((r) => {
      if (Array.isArray(r)) {
        const verse = Number(String(r[0] ?? "0").split(":").pop()) || 0;
        const orig = String(r[1] ?? "∅");
        const lemma = String(r[2] ?? "∅");
        const rawTranslit = r.length >= 15 && r[14] && r[14] !== "∅" ? String(r[14]) : lemma;
        const c10Syntax = String(r[8] ?? "∅");
        const c12Pragmatic = String(r[10] ?? "∅");
        return {
          verse,
          c04_lemma: lemma,
          c05_orig_text: orig,
          c06_translit: repairGreekTranslitIfCorrupt(orig, rawTranslit),
          c07_strong_id: String(r[3] ?? "").trim().toUpperCase(),
          c08_morph_code: String(r[4] ?? "∅"),
          c08_gloss_en: String(r[6] ?? ""),
          c09_macula_role: c12Pragmatic.startsWith("MACULA:") ? c12Pragmatic : c10Syntax,
          c12_gloss_es: String(r[7] ?? ""),
          c12_pragmatic_focus: c12Pragmatic,
        };
      }
      if (r && typeof r === "object") {
        const orig = String(r.c05_orig_text ?? r.orig_text ?? "∅");
        const lemma = String(r.c04_lemma ?? "");
        const rawTranslit = String(r.c06_translit ?? lemma ?? "∅");
        return {
          verse: Number(r.verse ?? r.v ?? 0),
          c04_lemma: lemma,
          c05_orig_text: orig,
          c06_translit: repairGreekTranslitIfCorrupt(orig, rawTranslit),
          c07_strong_id: String(r.c07_strong_id ?? r.strong ?? "").trim().toUpperCase(),
          c08_morph_code: String(r.c08_morph_code ?? r.morph ?? "∅"),
          c08_gloss_en: String(r.c08_gloss_en ?? r.gloss_en ?? ""),
          c09_macula_role: String(r.c09_macula_role ?? "∅"),
          c12_gloss_es: String(r.c12_gloss_es ?? r.gloss_es ?? ""),
          c12_pragmatic_focus: String(r.c12_pragmatic_focus ?? "∅"),
        };
      }
      return null;
    })
    .filter((r) => r && r.verse === vNum);

  const { contentRows } = partitionContentAndFunctionRows(normRows, (d, r, m, n) => isClosedClassFn?.(d, r, m, n) || false);
  const filteredContent = (contentRows.length > 0 ? contentRows : normRows).filter((row) => !isClosedClassKeyWordToken(row, isClosedClassFn));
  const poolRows = filteredContent.length > 0 ? filteredContent : (contentRows.length > 0 ? contentRows : normRows);
  const verseStrongs = new Set(
    normRows.map((r) => r.c07_strong_id).filter((s) => s && s !== "∅")
  );
  const firstContentStrong = String(poolRows[0]?.c07_strong_id || "").trim().toUpperCase();
  const keyWords = [];
  const seenKwStrong = new Set();
  const uiIsEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  for (const r of poolRows) {
    const sId = r.c07_strong_id;
    if (!sId || sId === "∅" || seenKwStrong.has(sId)) continue;
    seenKwStrong.add(sId);
    const rawGloss = uiIsEn ? (r.c08_gloss_en || r.c12_gloss_es) : (r.c12_gloss_es || r.c08_gloss_en);
    keyWords.push({
      strongId: sId,
      orig: r.c05_orig_text || r.c04_lemma || "",
      translit: r.c06_translit || "",
      gloss: String(rawGloss || "").trim(),
    });
    if (keyWords.length >= 5) break;
  }
  return { verseRows: normRows, contentRows: poolRows, verseStrongs, firstContentStrong, keyWords };
}

function escVm(val) {
  return String(val ?? "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

/**
 * Resume los 10+ desgloses globales de `annotation_index_report.json -> totals` para la vista técnica de Estudio.
 */
export function summarizeAnnotationIndexTotals(annotationReport = null, uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const t = annotationReport?.totals || {
    ot_tokens: 308738,
    nt_tokens: 138003,
    nt_macula_tokens: 136489,
    nt_sr_tokens: 137336,
    nt_tagnt_spanish_tokens: 135544,
    ketiv_tokens: 1243,
    tahot_qere_ketiv_rows: 1323,
    tr_supplement_tokens: 407,
    versification_verses_ot: 1952,
    nt_unannotated: 260,
    ot_unannotated: 174,
  };
  return {
    totals: t,
    html:
      `<dl id="studyAnnotationTotalsBox" class="ek-specs-dl ek-meta ek-mt-xs" data-ot-tokens="${Number(t.ot_tokens || 0)}" data-nt-tokens="${Number(t.nt_tokens || 0)}">` +
      `<dt>${isEn ? "Source tokens" : "Tokens fuente"}</dt>` +
      `<dd>AT ${Number(t.ot_tokens || 0).toLocaleString("en-US")} · NT ${Number(t.nt_tokens || 0).toLocaleString("en-US")} (MACULA ${Number(t.nt_macula_tokens || 0).toLocaleString("en-US")}, SR ${Number(t.nt_sr_tokens || 0).toLocaleString("en-US")}, TAGNT-ES ${Number(t.nt_tagnt_spanish_tokens || 0).toLocaleString("en-US")})</dd>` +
      `<dt>${isEn ? "Apparatus & coverage" : "Aparato y cobertura"}</dt>` +
      `<dd>Ketiv/Qere ${Number(t.ketiv_tokens || 0)} (${Number(t.tahot_qere_ketiv_rows || 0)} rows · osis_ref=${escVm(t.sample_osis_ref || "GEN.1.1")}) · TR ${Number(t.tr_supplement_tokens || 0)} · OT versification ${Number(t.versification_verses_ot || 0)} (eng_ref=${escVm(t.sample_eng_ref || "PSA.23.1")} / org_ref=${escVm(t.sample_org_ref || "PSA.23.2")}) · Unannotated: OT ${Number(t.ot_unannotated || 0)} / NT ${Number(t.nt_unannotated || 0)}</dd>` +
      `</dl>`,
  };
}

/**
 * Resume `diachronic_register_es.json -> corpus_summary` y `blind_calibration_report.json` (`verses_evaluated`).
 */
export function summarizeDiachronicAndBlindCalibration({ corpusSummary = null, blindReport = null, uiLocale = "es" } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cs = corpusSummary || {
    mean_aoa_years: 7.94,
    mean_eipen_l: 84.24,
    mean_mattr_50: 0.725,
    mean_mdd: 2.2,
    tier1_count: 12697,
    tier2_count: 17103,
    tier3_count: 1302,
    eight_locks_all_passed: true,
  };
  const blindArr = Array.isArray(blindReport) ? blindReport : [];
  const totalEvaluated = blindArr.length > 0
    ? blindArr.reduce((acc, r) => acc + (Number(r?.verses_evaluated) || 0), 0)
    : Number(blindReport?.verses_evaluated) || 48;
  return (
    `<dl id="studyCorpusCalibrationBox" class="ek-specs-dl ek-meta ek-mt-xs" data-blind-verses-evaluated="${totalEvaluated}" data-mean-aoa="${Number(cs.mean_aoa_years || 7.94)}">` +
    `<dt>${isEn ? "Diachronic Corpus Summary" : "Resumen Diacrónico del Corpus"}</dt>` +
    `<dd>AoA ${Number(cs.mean_aoa_years || 7.94)}y · EipenL ${Number(cs.mean_eipen_l || 84.24)} · MATTR ${Number(cs.mean_mattr_50 || 0.725)} · MDD ${Number(cs.mean_mdd || 2.2)}</dd>` +
    `<dt>${isEn ? "Lexical Tiers" : "Niveles léxicos"}</dt>` +
    `<dd>T1 ${Number(cs.tier1_count || 12697).toLocaleString("en-US")} · T2 ${Number(cs.tier2_count || 17103).toLocaleString("en-US")} · T3 ${Number(cs.tier3_count || 1302).toLocaleString("en-US")} · ${isEn ? "Blind benchmark verses:" : "Versos evaluados (calibración ciega):"} ${totalEvaluated}</dd>` +
    `</dl>`
  );
}

/**
 * Construye comparador multi-pivote (`ExtractRosetta`: HE/GRC · ES · EN · STP) para el pasaje y raíz activa.
 */
export function buildRosettaMultiPivotCompareHtml({
  book = "GEN",
  chapter = 1,
  verse = 1,
  rosettaIndex = null,
  activeRows = [],
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const firstRow = (Array.isArray(activeRows) ? activeRows : []).find((r) => (Array.isArray(r) ? r[6] : r?.c07_strong_id));
  const strongId = String((Array.isArray(firstRow) ? firstRow[6] : firstRow?.c07_strong_id) || resolveDefaultStrongForPassage(book, activeRows));
  const esGloss = String((Array.isArray(firstRow) ? firstRow[3] : firstRow?.c04_spanish_gloss) || "—");
  const enGloss = String((Array.isArray(firstRow) ? firstRow[4] : firstRow?.c05_english_gloss) || "—");
  const lemma = String((Array.isArray(firstRow) ? firstRow[2] : firstRow?.c02_source_lemma) || "—");
  const pairs = Number(rosettaIndex?.empirical_hg_pairs_total || 31102).toLocaleString("en-US");
  return (
    `<div id="rosettaMultiPivotCompareCard" class="ek-card-muted ek-mt-xs" data-rosetta-pivot-strong="${escVm(strongId)}" data-rosetta-pivot-ref="${escVm(`${book}.${chapter}.${verse}`)}">` +
    `<strong>${svgIcon("compass", { size: 14 })} ${isEn ? "Multi-Pivot Verse Compare (Original ↔ ES ↔ EN)" : "Comparador Multi-Pivote (Original ↔ ES ↔ EN)"} · ${escVm(`${book} ${chapter}:${verse}`)}</strong>` +
    `<p class="ek-meta ek-mt-xs"><strong>${escVm(strongId)}</strong> · <code>${escVm(lemma)}</code> ↔ ES: <em>${escVm(esGloss)}</em> · EN: <em>${escVm(enGloss)}</em> (${pairs} ${isEn ? "empirical alignments" : "alineaciones empíricas"})</p>` +
    `</div>`
  );
}

// --- [estudio.js] ---

// Gaveta bajo demanda: Estudio Palabra por Palabra de 15 Columnas (col01..col15), Realia, NSM y Atribución CC BY 4.0.
// Ekovoz Mostrador Ronda 20 — Cero dependencias de Node.js, cero relleno sintético.

const DEFAULT_ATTRIBUTION =
  "Fuentes bíblicas abiertas (Hebreo, Griego y NSM-65 · CC BY 4.0 / CC0)";

function splitAttributionClauses(raw) {
  const clauses = [];
  let buf = "";
  let depth = 0;
  for (let i = 0; i < raw.length; i += 1) {
    const ch = raw[i];
    if (ch === "(") depth += 1;
    else if (ch === ")" && depth > 0) depth -= 1;
    if (depth === 0 && (ch === "," || ch === "·" || ch === ";" || ch === "|")) {
      clauses.push(buf);
      buf = "";
    } else {
      buf += ch;
    }
  }
  if (buf) clauses.push(buf);
  return clauses;
}

export function sanitizePublicAttribution(raw) {
  const cleanedRaw = String(raw || "")
    .replace(/\.?\s*Detalle:\s*obras\/[^\s]+/gi, "")
    .replace(/\bATTRIBUTION\.md\b/gi, "")
    .replace(/\b(?:MACULA|CONCEPTICON|UBSICAP|EVID|REF):[^\s|·,;()]*/gi, "");
  const kept = splitAttributionClauses(cleanedRaw)
    .map((part) => part.replace(/^[\s,.:·-]+|[\s,·-]+$/g, "").trim())
    .filter((part) => part && !/\b(?:MACULA|CONCEPTICON|UBSICAP)\b/i.test(part));
  const s = kept.join(" · ").replace(/\(\s*\)/g, "").replace(/^[\s,.:·-]+|[\s,·-]+$/g, "").trim();
  return s || DEFAULT_ATTRIBUTION;
}

function normalizeMatrixRowObject(row, book = "GEN", chapter = 1, fallbackWordPos = 1) {
  if (!row) return null;
  if (Array.isArray(row)) {
    // Contrato auto-descriptivo 15-campos `MATRIX_ROW_COLUMNS` (`ekovoz.matrix_tier0.ekpack.v4`, `D3-V2F`):
    // [0:verse, 1:c03_surface, 2:c04_lemma, 3:c05_strong, 4:c06_morph, 5:c07_domain, 6:c08_en, 7:c09_es,
    //  8:c10_syntax, 9:c11_discourse, 10:c12_pragmatic, 11:c13_nsm65, 12:c14_realia, 13:c02_word_pos, 14:c06_translit]
    if (row.length >= 13 && row.length <= MATRIX_ROW_COLUMNS.length) {
      const verseNum = Number(row[0]) || 1;
      const strongRaw = String(row[3] || "∅");
      const wordPos =
        row.length >= 14 && Number(row[13]) > 0
          ? Number(row[13])
          : Math.max(1, Number(fallbackWordPos) || 1);
      const origText = String(row[1] ?? "∅");
      const rawTranslit =
        row.length >= 15 && row[14] && row[14] !== "∅" ? String(row[14]) : String(row[2] ?? "∅");
      const translit = repairGreekTranslitIfCorrupt(origText, rawTranslit);
      const c10Syntax = String(row[8] ?? "∅");
      const c12Pragmatic = String(row[10] ?? "∅");
      return {
        verse: verseNum,
        c01_ordinal_31102: verseNum,
        c02_ref: `${book}.${chapter}.${verseNum}`,
        c03_source_corpus: strongRaw.startsWith("G") ? "SRGNT" : "WLC",
        c04_word_pos: wordPos,
        c04_lemma: row[2] ?? "∅",
        c05_orig_text: row[1] ?? "∅",
        c06_translit: translit,
        c07_strong_id: strongRaw,
        c08_morph_code: row[4] ?? "∅",
        c08_gloss_en: row[6] ?? "∅",
        c09_macula_role: c12Pragmatic.startsWith("MACULA:") ? c12Pragmatic : c10Syntax,
        c10_clause_id: c10Syntax,
        c11_semantic_domain: row[5] ?? "∅",
        c11_discourse_speech_act: row[9] ?? "∅",
        c12_gloss_es: row[7] ?? "∅",
        c12_pragmatic_focus: c12Pragmatic,
        c13_nsm_65: row[11] ?? "∅",
        c14_target_gloss: row[6] ?? "∅",
        c14_realia_flag: row[12] ?? "∅",
      };
    }
  }
  const verseNum = Number(row.verse) || Number(String(row.c02_ref || "").split(".")[2]) || 1;
  return {
    verse: verseNum,
    c01_ordinal_31102: row.c01_ordinal_31102 ?? verseNum,
    c02_ref: row.c02_ref || `${book}.${chapter}.${verseNum}`,
    c03_source_corpus: row.c03_source_corpus ?? "∅",
    c04_word_pos: row.c04_word_pos ?? Math.max(1, Number(fallbackWordPos) || 1),
    c04_lemma: row.c04_lemma ?? row.c06_translit ?? "∅",
    c05_orig_text: row.c05_orig_text ?? "∅",
    c06_translit: repairGreekTranslitIfCorrupt(row.c05_orig_text ?? "", row.c06_translit ?? row.c04_lemma ?? "∅"),
    c07_strong_id: row.c07_strong_id ?? "∅",
    c08_morph_code: row.c08_morph_code ?? "∅",
    c09_macula_role: row.c09_macula_role ?? "∅",
    c10_clause_id: row.c10_clause_id ?? "∅",
    c11_semantic_domain: row.c11_semantic_domain ?? "∅",
    c11_discourse_speech_act: row.c11_discourse_speech_act ?? row.c10_clause_id ?? "∅",
    c12_gloss_es: row.c12_gloss_es ?? "∅",
    c12_pragmatic_focus: row.c12_pragmatic_focus ?? "∅",
    c13_nsm_65: row.c13_nsm_65 ?? "∅",
    c14_target_gloss: row.c14_target_gloss ?? "∅",
    c14_realia_flag: row.c14_realia_flag ?? row.c14_target_gloss ?? "∅",
  };
}

function normalizeStrongKey(code) {
  const raw = String(code || "").trim().toUpperCase();
  const m = raw.match(/^([HG])0*(\d+)$/);
  if (!m) return raw;
  return `${m[1]}${m[2].padStart(4, "0")}`;
}

export function classifyMaculaArgumentRole(roleRaw, morphRaw = "") {
  const r = String(roleRaw || "").trim();
  const m = String(morphRaw || "").trim();
  if (/^(A0|s|subj|agent)/i.test(r)) return "A0";
  if (/^(A1|o|obj|pat|patient)/i.test(r)) return "A1";
  if (/^(v|vc|pred|verb)/i.test(r) || /^HV|^V-/.test(m)) return "V";
  return "MOD";
}

export function decodeSdbhHierarchicalCode(rawTag, uiLocale = "es") {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const raw = String(rawTag || "").trim();
  const strongBadges = [];
  for (const m of raw.matchAll(/\[([HG]\d{3,5}(?:\+[HG]\d{3,5})*)\]/gi)) {
    for (const code of m[1].split("+")) {
      const norm = code.trim().toUpperCase();
      if (norm && !strongBadges.includes(norm)) strongBadges.push(norm);
    }
  }
  const withoutStrong = raw.replace(/\[[HG]\d{3,5}(?:\+[HG]\d{3,5})*\]/gi, "").replace(/\|\s*CLICS3:[^|]+/gi, "").trim();
  const labels = [];
  for (const m of withoutStrong.matchAll(/(?:SDBH:)?(\d{6,15})/gi)) {
    const digits = m[1];
    const matched = SDBH_HIERARCHICAL_PREFIXES.find(([prefix]) => digits.startsWith(prefix));
    const resolved = matched ? (isEn ? matched[2] : matched[1]) : (isEn ? "SDBH lexical domain" : "Dominio léxico SDBH");
    if (!labels.includes(resolved)) labels.push(resolved);
  }
  return { label: labels.slice(0, 3).join(" · "), strongBadges };
}

/**
 * Traduce composicionalmente fórmulas de los 65 primitivos semánticos universales de Wierzbicka (`NSM-65`)
 * de español a inglés cuando `uiLocale !== "es"`, limpiando códigos `SDBH` y sufijos `[Hxxxx]` (`D2-R45`).
 */
export function translateNsm65PrimePhrase(spanishFormula, uiLocale = "es") {
  const isEs = String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  let cleaned = String(spanishFormula || "")
    .replace(/\[[HG]\d{3,5}(?:\+[HG]\d{3,5})*\]/gi, "")
    .replace(/\|\s*CLICS3:[^|]+/gi, "")
    .replace(/^(?:NSM_65:)?(?:SDBH:[\d,+]+(?:\+SDBH:[\d,+]+)*\|?)?/i, "")
    .replace(/\|?PRIM:/gi, " | ")
    .replace(/(?:NSM_65:)?SDBH:[\d,+]+/gi, "")
    .trim();

  const segments = cleaned
    .split(/[|+]+/)
    .map((s) => s.trim())
    .filter((s) => s && !SEMANTIC_TAG_SILENT.has(s.toUpperCase()));
  if (segments.length === 0) return "";

  const normalizedEs = [...new Set(segments)].join(" · ");
  if (isEs) return normalizedEs;

  let translated = normalizedEs.toUpperCase();
  for (const [esPhrase, enPhrase] of NSM_ES_TO_EN_PHRASES) {
    const escaped = esPhrase.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
    translated = translated.replace(new RegExp(`(^|[^A-ZÁÉÍÓÚÜÑ])${escaped}(?=$|[^A-ZÁÉÍÓÚÜÑ])`, "g"), `$1${enPhrase}`);
  }
  return translated.replace(/\s+/g, " ").trim();
}

const SEMANTIC_TAG_SILENT = new Set(["VOICE:∅", "UNIVERSAL_TRANSPARENT:NONE", "∅", "MACULA:∅", "EVID:∅"]);

/**
 * Traduce una etiqueta compuesta (`MACULA:A1_PATIENT|EVID:DIRECT_SENSORY` o `NSM_65:SDBH:002003003004...`)
 * a lenguaje humano en `uiLocale`, sin filtrar códigos numéricos crudos ni sufijos `[Hxxxx]`.
 */
export function humanizeSemanticTagChain(rawTag, uiLocale = "es") {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const cleanedRaw = String(rawTag || "")
    .replace(/\[[HG]\d{3,5}(?:\+[HG]\d{3,5})*\]/gi, "")
    .replace(/(?:\||;|\s)*\b(?:CLICS3|CONCEPTICON|UBSICAP|PRED|REF):[^|;]*/gi, "");
  const parts = cleanedRaw
    .split(/[|;]/)
    .map((p) => p.trim())
    .filter((p) => p && !SEMANTIC_TAG_SILENT.has(p.toUpperCase()));
  const human = [];
  for (const p of parts) {
    if (/^PRIM:/i.test(p)) {
      const primeText = translateNsm65PrimePhrase(p, uiLocale);
      if (primeText) human.push(primeText);
      continue;
    }
    if (/(?:^|:|\+)SDBH:\d{6,15}/i.test(p) || /^\d{6,15}$/.test(p)) {
      const decoded = decodeSdbhHierarchicalCode(p, uiLocale);
      if (decoded.label) human.push(decoded.label);
      continue;
    }
    const funcMatch = /^FUNC:([a-z0-9_-]+)$/i.exec(p);
    if (funcMatch) {
      const fMap = {
        conj: ["Conjunción", "Conjunction"],
        rel: ["Conector relativo", "Relative connector"],
        det: ["Artículo", "Article"],
        prep: ["Preposición", "Preposition"],
        part: ["Partícula", "Particle"],
        pron: ["Pronombre", "Pronoun"],
        adv: ["Adverbio", "Adverb"],
        interj: ["Interjección", "Interjection"],
      };
      const mapped = fMap[funcMatch[1].toLowerCase()];
      human.push(mapped ? (isEn ? mapped[1] : mapped[0]) : funcMatch[1]);
      continue;
    }
    const key = p.toUpperCase().replace(/\s+/g, "_").replace(/^NSM_65:/, "");
    const hit = SEMANTIC_TAG_GLOSSARY[key];
    if (hit) {
      human.push(isEn ? hit[1] : hit[0]);
      continue;
    }
    if (!isEn === false && /[ÁÉÍÓÚÑ]|\b(?:ALGUIEN|ALGO|PERSONAS|LUGAR|TIEMPO|HACER|DECIR|VIVIR)\b/.test(p)) {
      const primeEn = translateNsm65PrimePhrase(p, uiLocale);
      if (primeEn) {
        human.push(primeEn);
        continue;
      }
    }
    const rolePrefix = /^(?:ROLE):([a-z0-9_-]+)$/i.exec(p);
    if (rolePrefix) {
      const rMap = { v: ["Verbo / acción", "Verb / action"], n: ["Sustantivo", "Noun"], adj: ["Adjetivo", "Adjective"], adv: ["Adverbio", "Adverb"], p: ["Preposición", "Preposition"], conj: ["Conjunción", "Conjunction"], pron: ["Pronombre", "Pronoun"] };
      const hitRole = rMap[rolePrefix[1].toLowerCase()];
      human.push(hitRole ? (isEn ? hitRole[1] : hitRole[0]) : rolePrefix[1]);
      continue;
    }
    const bare = p
      .replace(/^(?:NSM_65:)?(?:SDBH|LN|MACULA|EVID|VOICE|PRIM|ROLE|CLAUSE|CONCEPTICON|UBSICAP|REF):/i, "")
      .replace(/\b(?:concepticon|ubsicap|macula)\b/gi, "")
      .replace(/_/g, " ")
      .trim()
      .toLowerCase();
    if (bare) human.push(bare.charAt(0).toUpperCase() + bare.slice(1));
  }
  return [...new Set(human.filter(Boolean))].join(" · ");
}

function formatNsmSentenceCase(raw) {
  const clean = String(raw || "").trim();
  if (!clean || clean === "∅") return "∅";
  if (!/[A-ZÁÉÍÓÚÜÑ]{2,}/.test(clean)) return clean;
  const lower = clean.toLowerCase();
  return lower.charAt(0).toUpperCase() + lower.slice(1);
}

/** Compuerta estricta de clase cerrada (`D6-R12`): detecta `FUNC:*` o morfología cerrada antes de `LN:23`. */
export function isClosedClassFunctionTag(rawDomain = "", rawRole = "", rawMorph = "", rawNsm = "") {
  if (/\bFUNC:[a-z0-9_-]+/i.test(`${rawDomain} ${rawRole} ${rawNsm}`)) return true;
  const morph = String(rawMorph || "").trim();
  return /^(?:C|P|D|T|COND|CONJ|PREP|DET|PART|PRON|INTERJ)(?:-|$)/i.test(morph) || /^(?:H[CRDT]|HC|HR|HT)/.test(morph);
}

/** Guardia semántica Louw-Nida (`D3-R10` + `D6-R12`): prioriza `FUNC:*` antes de `LN:23.46..60`. */
function resolveCoherentNsm65ForDomain(rawDomain = "", rawNsm = "", uiLocale = "es", row = null) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const dLow = String(rawDomain || "").toLowerCase(), nsmLow = String(rawNsm || "").toLowerCase();
  const roleRaw = row ? String(row.c09_macula_role || "") : "", morphRaw = row ? String(row.c08_morph_code || "") : "";
  const ln23Match = /\bln:23\.(\d+)/i.exec(dLow);
  if (isClosedClassFunctionTag(rawDomain, roleRaw, morphRaw, rawNsm)) {
    if (ln23Match || /\bln:89\./i.test(dLow) || nsmLow.includes("alimento") || nsmLow.includes("nacimiento")) {
      return isEn ? "Grammatical function link" : "Palabra de enlace gramatical";
    }
    if (/\bFUNC:[a-z0-9_-]+/i.test(rawNsm)) return humanizeSemanticTagChain(rawNsm, uiLocale) || (isEn ? "Grammatical function link" : "Palabra de enlace gramatical");
    const funcSrc = `${rawDomain}|${roleRaw}`.split("|").filter((s) => /\bFUNC:/i.test(s)).join("|");
    if (funcSrc) return humanizeSemanticTagChain(funcSrc, uiLocale) || (isEn ? "Grammatical function link" : "Palabra de enlace gramatical");
  }
  const strongNorm = String(row?.c07_strong_id || row?.strong || "").trim().toUpperCase().replace(/^([HG])0+/, "$1");
  if (ln23Match) {
    const sub = Number(ln23Match[1]) || 0;
    if (sub >= 46 && sub <= 60) {
      if (strongNorm === "G1064") {
        return isEn ? "Womb, conception, and birth of new life" : "Vientre materno: nacimiento, gestación y vida nueva";
      }
      if (strongNorm === "G2192") {
        return isEn ? "Pregnancy: carrying new life within" : "Encinta: llevar vida nueva en el vientre";
      }
      if (strongNorm === "G5088") {
        return isEn ? "Childbirth: giving birth to a child" : "Alumbramiento: dar a luz a un hijo";
      }
      if (!rawNsm || rawNsm === "∅" || nsmLow.includes("alimento")) {
        return isEn ? "Birth, pregnancy, and new life coming into the world" : "Nacimiento, gestación y vida nueva que viene al mundo";
      }
    }
    if (sub >= 61 && sub <= 112 && nsmLow.includes("alimento")) return isEn ? "Vital process of breathing, sleeping, living, or dying" : "Proceso vital de respirar, dormir, vivir o morir";
    if (sub >= 113 && nsmLow.includes("alimento")) return isEn ? "Health, strength, or healing of the human body" : "Salud, fuerza o sanidad del cuerpo humano";
  }
  if (/\bln:89\./i.test(dLow) && nsmLow.includes("tiempo cuando hay luz")) return isEn ? "Logical link joining words or ideas in speech" : "Relación lógica que une palabras o ideas en el discurso";
  if (/\bln:33(?:\.\d+)?\b/i.test(dLow)) {
    if (strongNorm === "G2564" || /^(?:V|HV)(?:-|$)/i.test(morphRaw)) return isEn ? "To call or give a name to someone" : "Llamar o poner nombre a alguien";
    if (strongNorm === "G3686" || /^(?:N|HN)(?:-|$)/i.test(morphRaw)) return isEn ? "Proper name by which someone is known" : "Nombre propio con que se conoce a alguien";
  }
  return "";
}
/** Humaniza las 15 columnas técnicas (`SDBH` 12 dígitos, insignias `[Hxxxx]`, `NSM-65`). */
export function formatHumanReadable15ColFields(row = {}, uiLocale = "es") {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const rawRole = String(row.c09_macula_role || "").trim();
  const rawClause = String(row.c10_clause_id || "").trim();
  const rawDomain = String(row.c11_semantic_domain || "").trim();
  const rawNsm = String(row.c13_nsm_65 || "").trim();

  const decodedDomain = decodeSdbhHierarchicalCode(rawDomain, uiLocale);
  const decodedNsm = decodeSdbhHierarchicalCode(rawNsm, uiLocale);
  const strongBadges = [...new Set([...decodedDomain.strongBadges, ...decodedNsm.strongBadges])];

  const roleHuman = !rawRole || rawRole === "∅" ? (isEn ? "Lexical core" : "Núcleo léxico") : humanizeSemanticTagChain(rawRole, uiLocale) || (isEn ? "Lexical core" : "Núcleo léxico");
  const clauseHuman = !rawClause || rawClause === "∅" ? "C1" : humanizeSemanticTagChain(rawClause, uiLocale) || "C1";
  const domainHuman = humanizeSemanticTagChain(rawDomain, uiLocale) || decodedDomain.label || "General";

  let nsmCandidate = resolveCoherentNsm65ForDomain(rawDomain, rawNsm, uiLocale, row);
  if (!nsmCandidate) {
    if (/PRIM:/i.test(rawNsm)) {
      nsmCandidate = translateNsm65PrimePhrase(rawNsm.slice(rawNsm.search(/PRIM:/i)), uiLocale);
    } else {
      nsmCandidate = humanizeSemanticTagChain(rawNsm, uiLocale);
    }
  }
  const nsmHuman = nsmCandidate || "∅";
  return { roleHuman, clauseHuman, domainHuman, nsmHuman, strongBadges };
}

export function renderStudy14ColDrawerHtml(matrixShard, options = {}) {
  const shard = matrixShard?.matrixChapter || matrixShard;
  const uiLocale = String(options.uiLocale || options.locale || shard?.uiLocale || "es").trim().toLowerCase();
  const isEn = uiLocale.startsWith("en");
  const book = String(shard?.book || matrixShard?.book || options.book || "GEN").toUpperCase();
  const chapter = Number(shard?.chapter || matrixShard?.chapter || options.chapter) || 1;
  const filterStrongId = (options.strongId || matrixShard?.strongId)
    ? String(options.strongId || matrixShard?.strongId).trim().toUpperCase()
    : "";
  const scope = String(options.scope || matrixShard?.scope || "verse").toLowerCase();
  const rawVerse = Number(options.verse ?? matrixShard?.verse);
  const filterVerse = scope === "chapter" ? null : rawVerse > 0 ? rawVerse : null;
  const maxRows =
    Number(options.maxRows) > 0
      ? Number(options.maxRows)
      : scope === "chapter" || scope === "gmis"
        ? Number.POSITIVE_INFINITY
        : 240;

  const rawRows = Array.isArray(shard?.rows) ? shard.rows : [];
  const normalizedRows = [];
  const wordPosByVerse = new Map();
  for (const r of rawRows) {
    const vHint = Array.isArray(r) ? Number(r[0]) || 1 : Number(r?.verse) || 1;
    const nextPos = (wordPosByVerse.get(vHint) || 0) + 1;
    wordPosByVerse.set(vHint, nextPos);
    const norm = normalizeMatrixRowObject(r, book, chapter, nextPos);
    if (!norm) continue;
    if (filterVerse && norm.verse !== filterVerse) continue;
    if (filterStrongId && normalizeStrongKey(norm.c07_strong_id) !== normalizeStrongKey(filterStrongId)) continue;
    normalizedRows.push(norm);
    if (normalizedRows.length >= maxRows) break;
  }

  const activeVerseNum = filterVerse || (rawVerse > 0 ? rawVerse : 1);
  const isGmisScope = scope === "gmis";
  const isChapterScope = scope === "chapter";
  const isVerseScope = !isGmisScope && !isChapterScope && Boolean(filterVerse);
  const effectiveScopeAttr = isGmisScope ? "gmis" : isVerseScope ? "verse" : "chapter";
  const rawBicanon = resolveBicanonicalDivergence(
    book,
    chapter,
    activeVerseNum,
    options.rosettaIndex || shard?.rosettaIndex || null,
  );
  const bicanon = resolveTestamentRegime(book, chapter, activeVerseNum, rawBicanon, uiLocale);
  const wordSummaryText = `${normalizedRows.length} ${isEn ? "of" : "de"} ${rawRows.length} ${isEn ? "words" : "palabras"}`;
  const scopeVerseLabel = `${isEn ? "Current verse" : "Versículo actual"} (v. ${activeVerseNum})`;
  const scopeChapterLabel = `${isEn ? "Full chapter" : "Capítulo completo"} (${rawRows.length})`;
  const scopeGmisLabel = isEn ? "4-Line Interlinear" : "Interlineal de 4 líneas";
  const showBicanonBadge = bicanon && bicanon.regime !== "identical";
  const scopeBarHtml =
    `<div class="study-scope-bar" role="group" aria-label="${isEn ? "Interlinear Matrix Scope" : "Alcance de Matriz Interlineal"}">` +
    `<span class="study-scope-summary">${escapeHtml(book)} ${chapter}${isVerseScope || isGmisScope ? `:${activeVerseNum}` : ""} · ${wordSummaryText}</span>` +
    (showBicanonBadge ? `<span class="uls-badge bicanonical-badge" data-bicanonical-regime="${escapeHtml(bicanon.regime)}" data-bicanonical-mt="${escapeHtml(bicanon.mtRef)}" data-bicanonical-occidental="${escapeHtml(bicanon.occidentalRef)}">${svgIcon("layers", { size: 13 })} ${escapeHtml(bicanon.label)}</span>` : "") +
    `<div class="study-scope-actions">` +
    `<button type="button" class="uls-chip study-scope-btn" data-study-scope="verse" aria-pressed="${isVerseScope ? "true" : "false"}" data-i18n="study.scope.verse">${scopeVerseLabel}</button>` +
    `<button type="button" class="uls-chip study-scope-btn" data-study-scope="chapter" aria-pressed="${isChapterScope ? "true" : "false"}" data-i18n="study.scope.chapter">${scopeChapterLabel}</button>` +
    `<button type="button" class="uls-chip study-scope-btn" data-study-scope="gmis" aria-pressed="${isGmisScope ? "true" : "false"}" data-i18n="study.scope.gmis">${scopeGmisLabel}</button>` +
    `</div></div>`;

  const activeStrongTarget = String(options.activeStrongId || "").trim().toUpperCase();
  const studyTargetLang = String(options.lang || shard?.lang || "").trim().toLowerCase();
  const useMasterDetail = !isChapterScope && !isGmisScope && normalizedRows.length > 0;
  const masterStrip = useMasterDetail ? renderStudyMasterStripHtml(normalizedRows, options, activeStrongTarget, isEn) : { activeCardIdx: 0, html: "" };
  const activeCardIdx = masterStrip.activeCardIdx;
  const masterStripHtml = masterStrip.html;
  const studyPageLimit = Number(options.pageSize) || resolveDefaultStudyPageSize();
  const shouldPaginateList = !useMasterDetail && (normalizedRows.length > studyPageLimit || normalizedRows.length >= 5);
  const wordPager = shouldPaginateList ? sliceStudyWordsPage(normalizedRows, options.studyWordPage || 1, studyPageLimit) : null;
  const wordPagerHtml = wordPager ? renderStudyWordPagerHtml({ ...wordPager, uiLocale }) : "";
  const cardsToRender = wordPager && options.studyWordPage != null ? wordPager.items : normalizedRows;
  const cardIdxOffset = wordPager && options.studyWordPage != null ? wordPager.startIndex : 0;
  const wordCardsHtml = cardsToRender
    .map((r, relIdx) => {
      const idx = cardIdxOffset + relIdx;
      const maculaFrame = classifyMaculaArgumentRole(r.c09_macula_role, r.c08_morph_code);
      const human = formatHumanReadable15ColFields(r, uiLocale);
      const nsmDisplay = formatNsmSentenceCase(human.nsmHuman);
      const rawTarget = String(r.c14_target_gloss || "").trim();
      const suppressVisibleTarget =
        !rawTarget ||
        rawTarget === "∅" ||
        rawTarget === r.c12_gloss_es ||
        (!isEn && (studyTargetLang === "" || studyTargetLang === "es" || studyTargetLang === "es-1909" || studyTargetLang === "en"));
      const isStrongSelected =
        Boolean(activeStrongTarget) &&
        String(r.c07_strong_id || "").trim().toUpperCase() === activeStrongTarget;
      const isHiddenCard = useMasterDetail
        ? idx !== activeCardIdx
        : Boolean(wordPager && options.studyWordPage == null && (idx < wordPager.startIndex || idx >= wordPager.endIndex));
      return (
        `<article class="leipzig-14col-card${isStrongSelected ? " is-active-strong" : ""}" data-word-idx="${idx}" tabindex="0" aria-selected="${isStrongSelected ? "true" : "false"}" data-ref="${escapeHtml(r.c02_ref)}" data-osis="${escapeHtml(r.c02_ref)}" data-word-pos="${escapeHtml(r.c04_word_pos)}" data-lemma="${escapeHtml(r.c04_lemma)}" data-strong-id="${escapeHtml(r.c07_strong_id)}" data-macula-frame="${escapeHtml(maculaFrame)}" data-pragmatic-focus="${escapeHtml(String(r.c12_pragmatic_focus || "").replace(/\b(?:MACULA|CONCEPTICON|UBSICAP):/gi, ""))}" data-realia-flag="${escapeHtml(String(r.c14_realia_flag || "").replace(/\bSDBH:\d+;?/gi, "").replace(/\+sdbh:[^|;\s]+/gi, "").replace(/\b(?:CONCEPTICON|UBSICAP|MACULA):[^|;\s]*/gi, ""))}"${isHiddenCard ? " hidden" : ""}>` +
        `<header class="leipzig-card-header">` +
        `<span data-col="c01_c02">${escapeHtml(r.c02_ref)} · ${isEn ? "Word" : "Palabra"} #${escapeHtml(r.c04_word_pos)}</span>` +
        `</header>` +
        `<div class="leipzig-orig-text" data-col="c05_orig_text">${escapeHtml(r.c05_orig_text)}</div>` +
        `<div class="leipzig-translit" data-col="c06_translit">${escapeHtml(r.c06_translit)}</div>` +
        `<div data-col="c12_gloss_es" class="leipzig-primary-gloss">${escapeHtml(r.c12_gloss_es)}</div>` +
        `<div data-col="c13_nsm_65" class="leipzig-nsm-gloss"${formatNonEmptyCoreMeaning(nsmDisplay, uiLocale) ? "" : " hidden"}>${escapeHtml(formatNonEmptyCoreMeaning(nsmDisplay, uiLocale))}</div>` +
        `<div data-col="c14_target_gloss" class="leipzig-target-gloss"${suppressVisibleTarget ? " hidden" : ""}>${isEn ? "Target" : "Meta"}: ${escapeHtml(rawTarget)}</div>` +
        `<details class="tech-details leipzig-tech-morph" data-contextual-details="true">` +
        `<summary>${isEn ? "Grammar & origin note" : "Nota gramatical y origen"} (${escapeHtml(r.c07_strong_id)})</summary>` +
        `<div class="leipzig-codes-row">` +
        `<code data-col="c07_strong_id">${escapeHtml(r.c07_strong_id)}</code> ` +
        `<code data-col="c08_morph_code">${escapeHtml(r.c08_morph_code)}</code>` +
        `</div>` +
        `<div class="leipzig-syntax-row">` +
        `<span data-col="c09_macula_role">${isEn ? "Function" : "Función"}: ${escapeHtml(human.roleHuman)}</span> · ` +
        `<span data-col="c10_clause_id">${isEn ? "Clause" : "Cláusula"}: ${escapeHtml(human.clauseHuman)}</span> · ` +
        `<span data-col="c11_semantic_domain">${isEn ? "Sense" : "Sentido"}: ${escapeHtml(human.domainHuman)}</span>` +
        `</div>` +
        `</details>` +
        `</article>`
      );
    })
    .join("");

  const { contentRows } = partitionContentAndFunctionRows(normalizedRows, isClosedClassFunctionTag);
  const firstTokenRow = contentRows[0] || normalizedRows.find((r) => r.c07_strong_id && r.c07_strong_id !== "∅") || normalizedRows[0] || null;
  const focusedStrongId = resolveDefaultStrongForPassage(book, contentRows.length ? contentRows : normalizedRows, activeStrongTarget);
  const focusedOsisRef = String(firstTokenRow?.c02_ref || `${book}.${chapter}.${activeVerseNum}`);

  const nsmEntries = shard?.nsm && typeof shard.nsm === "object" ? Object.values(shard.nsm) : [];
  const rawRealiaEntries = Array.isArray(shard?.realia) ? shard.realia : [];
  const realiaEntries = filterVerse
    ? rawRealiaEntries.filter((re) => !re.anchor_ref || re.anchor_ref === `${book}.${chapter}.${filterVerse}`)
    : rawRealiaEntries;
  const metrologyEntries = Array.isArray(shard?.metrology) ? shard.metrology : [];

  const nsmHtml =
    nsmEntries.length > 0
      ? `<div class="study-nsm-section">` +
      `<strong>${svgIcon("compass", { size: 14 })} ${isEn ? "Universal Semantic Primitives:" : "Conceptos Semánticos Universales:"}</strong>` +
      `<ul class="study-list">` +
      nsmEntries
        .map(
          (n) =>
            `<li data-nsm-strong="${escapeHtml(n.strong_id)}"><code>${escapeHtml(n.strong_id)}</code> <strong>${escapeHtml(n.lemma)}</strong> (${escapeHtml(n.gloss)}): ${escapeHtml(formatNsmSentenceCase(formatHumanReadable15ColFields({ c13_nsm_65: n.nsm_explication }, uiLocale).nsmHuman))}</li>`,
        )
        .join("") +
      `</ul></div>`
      : "";

  const realiaHtml =
    realiaEntries.length > 0 || metrologyEntries.length > 0
      ? `<div class="study-realia-metrology-section">` +
      `<strong>${svgIcon("layers", { size: 14 })} ${isEn ? "Biblical World (Realia) & Faithful Metrology:" : "Mundo Bíblico (Realia) y Metrología Fiel:"}</strong>` +
      `<ul class="study-list">` +
      realiaEntries
        .map((re) => {
          const rId = re.id || re.term_id || re.title || re.surface_es || "realia";
          const rTitle = re.title || `${re.surface_es || ""} (${re.lemma_original || re.strong_code || ""})`.trim();
          const rExp = formatNsmSentenceCase(formatHumanReadable15ColFields({ c13_nsm_65: re.explanation || re.footnote_gloss_es || re.nsm_65_decomposition || "" }, uiLocale).nsmHuman);
          return `<li data-realia-id="${escapeHtml(rId)}"><strong>${escapeHtml(rTitle)}:</strong> ${escapeHtml(rExp)}</li>`;
        })
        .join("") +
      metrologyEntries
        .map(
          (me) =>
            `<li data-metrology-unit="${escapeHtml(me.biblical_name || me.term_es)}"><strong>${escapeHtml(me.biblical_name || me.term_es)}:</strong> ${escapeHtml(me.modern_equivalent || me.si_equivalence)} (${escapeHtml(me.local_illustration || me.everyday_isomorphism || "")})</li>`,
        )
        .join("") +
      `</ul></div>`
      : "";

  const attribution = sanitizePublicAttribution(shard?.attribution);

  const includeInlineStrata = options.includeInlineStrata !== false;
  const includeRosettaInspector = options.includeRosettaInspector !== false;
  const activeOsisRef = `${book}.${chapter}.${activeVerseNum}`;
  const rosettaSummaryHtml = includeRosettaInspector
    ? renderPhilologyRosettaInspectorHtml(normalizedRows, {
      book,
      chapter,
      verse: activeVerseNum,
      activeOsis: activeOsisRef,
      rosettaIndex: options.rosettaIndex || shard?.rosettaIndex || null,
      rosettaQuery: options.rosettaQuery || "",
      rosettaCategory: options.rosettaCategory || "all",
      includeExplorer: options.includeExplorer !== false,
      uiLocale,
    })
    : "";

  const gmisSectionHtml = isGmisScope
    ? renderLeipzig4LineGmisHtml(matrixShard, {
      lang: options.lang || "stp",
      book,
      chapter,
      verse: activeVerseNum,
      wordOrder: options.wordOrder || "VSO",
      uiLocale,
    })
    : "";

  return (
    `<section class="study-14col-drawer" data-book="${escapeHtml(book)}" data-chapter="${chapter}" data-verse="${activeVerseNum}" data-scope="${effectiveScopeAttr}" data-rows-rendered="${normalizedRows.length}">` +
    scopeBarHtml +
    gmisSectionHtml +
    masterStripHtml +
    wordPagerHtml +
    `<div class="leipzig-14col-grid">` +
    wordCardsHtml +
    `</div>` +
    wordPagerHtml +
    rosettaSummaryHtml +
    (includeInlineStrata ? nsmHtml + realiaHtml : "") +
    `<footer class="study-attribution-footer"><p class="ek-meta ek-m-0">${escapeHtml(attribution)}</p></footer>` +
    `</section>`
  );
}

/**
 * Genera el HTML de los 3 estratos semánticos de ancho completo (`parryc/interlinear` + `GOLD-556`):
 *   1. `#nsm65StratumCard` — Primitivos Semánticos Universales NSM-65 (Wierzbicka / Youn et al. PNAS 2016)
 *   2. `#realiaMetrologyStratumCard` — Realia y 24 Unidades Metrológicas Cotidianas (Sabatini 2013)
 *   3. `#tskCrossRefsStratumCard` — Ecos Intertextuales AT↔NT (Treasury of Scripture Knowledge)
 */
export function renderStudyStrataCards(matrixShard, options = {}) {
  const shard = matrixShard?.matrixChapter || matrixShard;
  const uiLocale = String(options.uiLocale || options.locale || shard?.uiLocale || "es").trim().toLowerCase();
  const isEn = uiLocale.startsWith("en");
  const book = String(shard?.book || matrixShard?.book || options.book || "GEN").toUpperCase();
  const chapter = Number(shard?.chapter || matrixShard?.chapter || options.chapter) || 1;
  const rawVerse = Number(options.verse ?? matrixShard?.verse);
  const verse = rawVerse > 0 ? rawVerse : 1;
  const nsmLexicon = options.nsmLexicon || matrixShard?.nsmLexicon || null;
  const activeOsis = `${book}.${chapter}.${verse}`;

  const rawRows = Array.isArray(shard?.rows) ? shard.rows : [];
  const verseRows = [];
  for (const r of rawRows) {
    const norm = normalizeMatrixRowObject(r, book, chapter);
    if (!norm) continue;
    if (norm.verse === verse) verseRows.push(norm);
  }
  const activeRows =
    verseRows.length > 0
      ? verseRows
      : rawRows
        .slice(0, 8)
        .map((r) => normalizeMatrixRowObject(r, book, chapter))
        .filter(Boolean);

  const verseStrongSet = new Set();
  for (const r of activeRows) {
    if (r.c07_strong_id && r.c07_strong_id !== "∅") {
      verseStrongSet.add(String(r.c07_strong_id).toUpperCase());
      verseStrongSet.add(normalizeStrongKey(r.c07_strong_id));
    }
  }

  const uniqueNsm = new Map();
  for (const r of activeRows) {
    const key = `${r.c07_strong_id}|${r.c13_nsm_65}`;
    if (!uniqueNsm.has(key) && r.c13_nsm_65 && r.c13_nsm_65 !== "∅") uniqueNsm.set(key, r);
  }
  const { contentRows: nsmContent, functionRows: nsmFunc } = partitionContentAndFunctionRows(Array.from(uniqueNsm.values()), isClosedClassFunctionTag);
  const renderNsmLi = (r) => `<li data-nsm-strong="${escapeHtml(r.c07_strong_id)}"><strong>${escapeHtml(r.c05_orig_text)}</strong> · <span class="nsm-lexical-gloss">${escapeHtml(r.c12_gloss_es)}</span> <code>${escapeHtml(r.c07_strong_id)}</code> → <span class="nsm-human-gloss">${escapeHtml(formatNsmSentenceCase(formatHumanReadable15ColFields(r, uiLocale).nsmHuman))}</span></li>`;
  const nsmPrimary = (nsmContent.length > 0 ? nsmContent : nsmFunc).slice(0, 8);
  const nsmExtraFunc = nsmContent.length > 0 ? nsmFunc.slice(0, 6) : [];
  const nsmHeading = humanizeUiCopy(isEn ? `Universal Core Meanings (${book} ${chapter}:${verse})` : `Sentido básico universal (${book} ${chapter}:${verse})`, uiLocale);
  const nsmEmpty = humanizeUiCopy(isEn ? "No NSM-65 primitives recorded for this verse" : "Sin primitivos NSM-65 registrados en este versículo", uiLocale);
  const nsmHtml =
    `<div class="stratum-card nsm65-stratum" data-stratum="nsm65" data-ref="${escapeHtml(activeOsis)}">` +
    `<strong class="stratum-title">${svgIcon("compass", { size: 14 })} ${escapeHtml(nsmHeading)}</strong>` +
    (nsmPrimary.length > 0
      ? `<ul class="study-list stratum-list">${nsmPrimary.map(renderNsmLi).join("")}</ul>` +
      (nsmExtraFunc.length > 0 ? `<details class="r9-stratum-accordion ek-mt-xs"><summary class="ek-title-sm">${isEn ? `Grammatical particles (${nsmExtraFunc.length})` : `Partículas gramaticales (${nsmExtraFunc.length})`}</summary><ul class="study-list stratum-list">${nsmExtraFunc.map(renderNsmLi).join("")}</ul></details>` : "")
      : `<p class="stratum-empty-note">∅ (${escapeHtml(nsmEmpty)}).</p>`) +
    `</div>`;

  const rawShardRealia = Array.isArray(shard?.realia) ? shard.realia : [];
  const verseShardRealia = rawShardRealia.filter(
    (re) =>
      re.anchor_ref === activeOsis ||
      (re.strong_code && verseStrongSet.has(normalizeStrongKey(re.strong_code))) ||
      (!re.anchor_ref && Boolean(re.title))
  );
  const lexiconRealia = Array.isArray(nsmLexicon?.biblical_realia)
    ? nsmLexicon.biblical_realia
      .filter(
        (lr) =>
          lr.first_occurrence_ref === activeOsis ||
          (lr.strong_code && verseStrongSet.has(normalizeStrongKey(lr.strong_code)))
      )
      .slice(0, 4)
    : [];
  const combinedRealia = [...verseShardRealia, ...lexiconRealia].slice(0, 6);

  let metrologyEntries = [];
  if (Array.isArray(shard?.metrology) && shard.metrology.length > 0) {
    metrologyEntries = shard.metrology;
  } else if (Array.isArray(nsmLexicon?.metrology_units) && nsmLexicon.metrology_units.length > 0) {
    const matchedUnits = nsmLexicon.metrology_units.filter(
      (u) => u.sample_ref === activeOsis || (u.strong_code && verseStrongSet.has(normalizeStrongKey(u.strong_code)))
    );
    metrologyEntries = matchedUnits.slice(0, 4).map((u) => ({
      biblical_name: `${u.term_es} (${u.unit_id})`,
      modern_equivalent: u.si_equivalence,
      local_illustration: u.everyday_isomorphism,
    }));
  }

  const hydratedCulturalMap = getHydratedCulturalGlossesMap();
  const verseTerms = new Set(activeRows.flatMap((r) => [String(r.c12_gloss_es || "").toLowerCase(), String(r.c04_lemma || "").toLowerCase()]).filter((t) => t.length >= 3));
  const allCultural = Object.values(hydratedCulturalMap);
  const matchedCultural = allCultural.filter((cg) => {
    const tLow = String(cg?.term || "").toLowerCase();
    for (const vt of verseTerms) {
      if (tLow && (vt.includes(tLow) || tLow.includes(vt))) return true;
    }
    return false;
  }).slice(0, 4);
  const realiaHtml =
    `<div class="stratum-card realia-metrology-stratum" data-stratum="realia-metrology" data-ref="${escapeHtml(activeOsis)}">` +
    `<strong class="stratum-title">${svgIcon("layers", { size: 14 })} ${isEn ? `Biblical culture & everyday measures (${escapeHtml(book)} ${chapter}:${verse})` : `Cultura bíblica y medidas cotidianas (${escapeHtml(book)} ${chapter}:${verse})`}</strong>` +
    `<ul class="study-list stratum-list">` +
    combinedRealia
      .map((re) => {
        const rId = re.id || re.term_id || re.realia_id || re.title || re.surface_es || re.term_es || "realia";
        const rTitle =
          re.title ||
          `${re.surface_es || re.term_es || ""} (${re.lemma_original || re.original_lemma || re.strong_code || ""})`.trim();
        const rExp = formatNsmSentenceCase(formatHumanReadable15ColFields({ c13_nsm_65: re.explanation || re.footnote_gloss_es || re.nsm_65_decomposition || re.nsm_65_explanation || "" }, uiLocale).nsmHuman);
        return `<li data-realia-id="${escapeHtml(rId)}"><strong>${escapeHtml(rTitle)}:</strong> ${escapeHtml(rExp)}</li>`;
      })
      .join("") +
    matchedCultural
      .map((cg) => `<li data-cultural-gloss-term="${escapeHtml(cg.term)}"><strong>${escapeHtml(cg.term)}</strong> <span class="uls-badge cultural-gloss-cat">${escapeHtml(cg.category)}</span>: ${escapeHtml(cg.nsm_gloss_es)}</li>`)
      .join("") +
    metrologyEntries
      .map(
        (me) =>
          `<li data-metrology-unit="${escapeHtml(me.biblical_name)}"><strong>${escapeHtml(me.biblical_name)}:</strong> ${escapeHtml(me.modern_equivalent)} — <em>${escapeHtml(me.local_illustration || "")}</em></li>`
      )
      .join("") +
    `</ul>` +
    `<details id="studyCulturalGlossesCatalogAccordion" class="cultural-glosses-accordion">` +
    `<summary class="cultural-glosses-summary">${svgIcon("book", { size: 14 })} ${isEn ? `All Cultural Glosses (${allCultural.length} terms: Weights, Coins, Crafts & Realia)` : `Catálogo de Glosas Culturales (${allCultural.length} términos: Pesos, Monedas, Oficios y Realia)`}</summary>` +
    `<ul class="study-list stratum-list cultural-glosses-list">` +
    allCultural
      .map(
        (cg) =>
          `<li data-cultural-gloss-term="${escapeHtml(cg.term)}"><strong>${escapeHtml(cg.term)}</strong> <span class="uls-badge cultural-gloss-cat">${escapeHtml(cg.category)}</span>: ${escapeHtml(cg.nsm_gloss_es)}</li>`
      )
      .join("") +
    `</ul></details>` +
    `</div>`;

  const baseTsk = Array.isArray(shard?.tsk_refs)
    ? shard.tsk_refs
    : VERSE_SPECIFIC_TSK_ECHOES[activeOsis] ||
    CANONICAL_TSK_ECHOES[book] ||
    ["GEN.1.1", "PSA.23.1", "ISA.53.5", "JHN.1.14", "ROM.1.16"];
  const isLexicalRow = (r) => Boolean(r?.c07_strong_id && r.c07_strong_id !== "∅" && (String(r.c07_strong_id).includes("+") || !isClosedClassFunctionTag(r.c11_semantic_domain, r.c09_macula_role, r.c08_morph_code, r.c13_nsm_65)));
  const firstStrong = selectPrimaryLexicalToken(activeRows, isLexicalRow).strongId;
  const rosettaHtml = renderPhilologyRosettaInspectorHtml(activeRows, {
    book,
    chapter,
    verse,
    activeOsis,
    rosettaIndex: options.rosettaIndex || shard?.rosettaIndex || null,
    includeExplorer: false,
    uiLocale,
  });
  const includeInlineRosettaInTsk = Boolean(options.includeInlineRosettaInTsk);
  const tskHtml =
    `<div class="stratum-card tsk-crossrefs-stratum" data-stratum="tsk" data-ref="${escapeHtml(activeOsis)}" data-primary-strong="${escapeHtml(firstStrong)}">` +
    `<strong class="stratum-title">${svgIcon("link", { size: 14 })} ${isEn ? `OT↔NT parallel passages (${escapeHtml(book)} ${chapter}:${verse})` : `Pasajes paralelos AT↔NT (${escapeHtml(book)} ${chapter}:${verse})`}</strong>` +
    `<div class="tsk-pills-row">` +
    baseTsk
      .slice(0, 3)
      .map(
        (refStr) =>
          `<button type="button" class="uls-chip mostrador-tsk-pill" data-tsk-ref="${escapeHtml(refStr)}">${svgIcon("book", { size: 13 })} ${escapeHtml(refStr)}</button>`
      )
      .join("") +
    `</div>` +
    (includeInlineRosettaInTsk ? rosettaHtml : "") +
    `</div>`;

  return { nsmHtml, realiaHtml, tskHtml, rosettaHtml };
}

/**
 * Renderiza el Andamiaje Interlineal de 4 Líneas (GMIS, Reglas de Leipzig bdchauvette/leipzig.js)
 * para lenguas de Tier 3B y Tier 4 sin fingir palabras indígenas inexistentes (DEB-R23-09).
 */
export function renderLeipzig4LineGmisHtml(matrixShard, options = {}) {
  const shard = matrixShard?.matrixChapter || matrixShard;
  const uiLocale = String(options.uiLocale || options.locale || shard?.uiLocale || "es").trim().toLowerCase();
  const isEn = uiLocale.startsWith("en");
  const lang = String(options.lang || "tier4").trim();
  const book = String(shard?.book || matrixShard?.book || options.book || "GEN").toUpperCase();
  const chapter = Number(shard?.chapter || matrixShard?.chapter || options.chapter) || 1;
  const filterVerse = Number(options.verse) > 0 ? Number(options.verse) : null;
  const wordOrder = String(options.wordOrder || "SVO").toUpperCase();
  const maxVerses =
    Number(options.maxVerses) > 0
      ? Number(options.maxVerses)
      : filterVerse
        ? 25
        : Number.POSITIVE_INFINITY;

  const rawRows = Array.isArray(shard?.rows) ? shard.rows : [];
  const versesMap = new Map();
  for (const r of rawRows) {
    const norm = normalizeMatrixRowObject(r, book, chapter);
    if (!norm) continue;
    if (filterVerse && norm.verse !== filterVerse) continue;
    if (!versesMap.has(norm.verse)) {
      if (versesMap.size >= maxVerses) continue;
      versesMap.set(norm.verse, []);
    }
    versesMap.get(norm.verse).push(norm);
  }

  const verseBlocksHtml = Array.from(versesMap.entries())
    .map(([verseNum, words]) => {
      const unitsHtml = words
        .map((w) => {
            const wHuman = formatHumanReadable15ColFields(w, uiLocale);
          return (
            `<article class="leipzig-gmis-unit" data-ref="${escapeHtml(w.c02_ref)}" data-strong-id="${escapeHtml(w.c07_strong_id)}" data-morph-code="${escapeHtml(w.c08_morph_code)}">` +
            `<div class="gmis-line-1" data-gmis-line="1">` +
            `<span class="gmis-orig">${escapeHtml(w.c05_orig_text)}</span> ` +
            `<em class="gmis-translit">${escapeHtml(w.c06_translit)}</em>` +
            `</div>` +
            `<div class="gmis-line-2" data-gmis-line="2">` +
            `<code>${escapeHtml(w.c07_strong_id)}</code> · <span>${escapeHtml(wHuman.roleHuman)}</span> · <span>${escapeHtml(wHuman.domainHuman)}</span>` +
            `</div>` +
            `<div class="gmis-line-3" data-gmis-line="3">` +
            `${escapeHtml(humanizeUiCopy("NSM-65", uiLocale))}: ${escapeHtml(wHuman.nsmHuman)}` +
            `</div>` +
            `<div class="gmis-line-4" data-gmis-line="4">` +
            `<span class="gmis-bridge-gloss">${escapeHtml(w.c12_gloss_es)}</span>` +
            `<button type="button" class="gmis-elicitation-slot uls-chip" data-elicitation-slot="${escapeHtml(w.c07_strong_id)}" data-strong-id="${escapeHtml(w.c07_strong_id)}" data-osis-ref="${escapeHtml(w.c02_ref)}" data-jump-sheet="field">[___]</button>` +
            `</div>` +
            `</article>`
          );
        })
        .join("");
      return (
        `<article class="gmis-verse-row" data-verse="${verseNum}">` +
        `<div class="gmis-verse-heading">${escapeHtml(book)} ${chapter}:${verseNum} (${escapeHtml(wordOrder)})</div>` +
        `<div class="gmis-units-wrap">${unitsHtml}</div>` +
        `</article>`
      );
    })
    .join("");

  return `<section class="gmis-4line-scaffold" data-gmis-scaffold="true" data-lang="${escapeHtml(lang)}" data-book="${escapeHtml(book)}" data-chapter="${chapter}" data-word-order="${escapeHtml(wordOrder)}"><header class="gmis-scaffold-header"><strong>${svgIcon("study", { size: 14 })} ${isEn ? "4-Line Interlinear Analysis" : "Análisis Interlineal en 4 Líneas"}</strong> <div class="tech-details" data-advanced-audit="true"><code>${escapeHtml(isEn ? "4-Line Interlinear · Leipzig / WLC / SRGNT" : "Interlineal 4 líneas · Leipzig / WLC / SRGNT")}</code></div></header>${verseBlocksHtml}</section>`;
}

/**
 * Highlights and focuses in Drawer 1 the `.leipzig-14col-card` matching `strongId` (`D1-R37`, `D2-R37`).
 */
export function highlightStudyCardByStrongId(containerEl, strongId) {
  if (!containerEl || !strongId) return null;
  const targetUpper = String(strongId).trim().toUpperCase();
  if (!targetUpper) return null;
  const cards = typeof containerEl.querySelectorAll === "function" ? Array.from(containerEl.querySelectorAll(".leipzig-14col-card[data-strong-id]")) : [];
  const hasMasterStrip = Boolean(containerEl.querySelector?.(".md-master-strip"));
  let matchedCard = null;
  let matchedIdx = -1;
  cards.forEach((card, idx) => {
    const cardStrong = String((typeof card.getAttribute === "function" && card.getAttribute("data-strong-id")) || card.dataset?.strongId || "").trim().toUpperCase();
    const isHit = cardStrong === targetUpper;
    card.classList?.toggle?.("is-active-strong", isHit);
    card.setAttribute?.("aria-selected", isHit ? "true" : "false");
    if (isHit && !matchedCard) { matchedCard = card; matchedIdx = idx; }
  });
  if (hasMasterStrip && matchedIdx >= 0) selectStudyMasterWordIndex(containerEl, matchedIdx);
  if (matchedCard && typeof matchedCard.scrollIntoView === "function") matchedCard.scrollIntoView({ block: "nearest", behavior: "smooth" });
  return matchedCard;
}

export { renderDiglossicParallelBridge, resolveRegionalBridgeLanguage21 } from "./bridge_and_chapter.js";
export {
  detectContextualCulturalGlossesForVerse,
  hydrateCulturalGlossesLexicon,
  hydratePhilologyRosettaIndex,
  renderPhilologyRosettaExplorerHtml,
  renderPhilologyRosettaInspectorHtml,
  renderPhilologyRosettaResultsRowsHtml,
  resolveBicanonicalDivergence,
  resolveConsonantalRootFamily,
  resolveKetivQereResiduals,
  resolveLxxMtCognateBridge,
  resolveParatextEngOrgMapping,
  searchPhilologyRosettaIndex,
} from "./estudio_rosetta_and_realia.js";
