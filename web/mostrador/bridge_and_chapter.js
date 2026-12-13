// ============================================================================
// web/mostrador/bridge_and_chapter.js — Pure Cross-Work Coordinate Bridge,
// Orthography Profile Transducer, Epistemic Seal & Chapter Preview Renderer
// Extracted via LCOM4 Clean Seam (D87 / D6-A++ · ARB-EKOVOZ-62, ∂_mut(C) = 0)
// ============================================================================

import { highlightSearchMatchHtml } from "./concordance_search.js";
import { CROSS_WORK_BRIDGE_TABLE, projectCrossWorkCoordinate } from "./cross_work_bridge.js";
import { MOSTRADOR_DOM_BINDINGS, STATUS } from "./data_layer.js";
import {
  applySpanish21DiachronicRegister,
  computeAnalyticalRegisterMetrics,
} from "./diachronic_register.js";
import { renderProgressiveTwoStrataDiglossicBridge } from "./diglossic_chapter_renderer.js";
import { detectContextualCulturalGlossesForVerse } from "./estudio.js";
import { resolveMasoreticPericopeBreaks } from "./evangelios.js";
import { formatLocalizedNumeralWeb, isRtlLocale } from "./i18n.js";
import { lookupIso639MacroRegionO1 } from "./lang_funnel.js";
import { createSingleFlightLoader, resolveHornOfAfricaOrRegionalBridge } from "./language_capability_core.js";
import {
  ReverseOrthographyMap,
  resolveCanonicalOrthoProfileId,
  resolveOrthoFamilyKey,
  resolveScriptioContinuaCodeForLang,
  segmentScriptioContinuaSyllables,
  transduceOrthographyWeb,
} from "./orthography_wfst.js";

import { svgIcon } from "./svg_icons.js";

export { CROSS_WORK_BRIDGE_TABLE, MOSTRADOR_DOM_BINDINGS, projectCrossWorkCoordinate };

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

import { SEED_PACKS_FALLBACK_COUNT } from "./catalog_counts_ssot.js";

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
    return isUiEn ? `${langLabel} · 18 languages` : `${langLabel} · 18 idiomas`;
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
  const isMultiOrtho = Boolean(familyKey) || MULTI_ORTHO_LANGS.has(String(state.lang || "").toLowerCase());
  orthoContainer.hidden = !isMultiOrtho;
  orthoContainer.setAttribute("data-ortho-visible", isMultiOrtho ? "true" : "false");
  orthoContainer.setAttribute("data-ortho-family", familyKey || "none");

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
export function renderInteractiveVerseTokensHtml(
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

