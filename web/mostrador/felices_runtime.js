// ============================================================================
// web/mostrador/felices_runtime.js — Runtime Vivo 225+ Idiomas para Los Felices
// (`SLICE-FEL229A-05`, `ARB-EKOVOZ-165`):
// - Proyección determinista de MAT 5:1-12 desde `.ekpack` (corte `a/b` solo en `es`).
// - Dirección RTL/LTR real + aislamiento Unicode BiDi desde catálogo del pack.
// - Superposición tipográfica 1:1 sobre cajas `masks.json` en láminas mudas.
// - Codificador binario `EKFL` hacia `ekovoz_typeset_worker.wasm` (Carta/A4 offline)
//   y enlace espejo opcional desde `data/archive_felices.json`.
// ============================================================================

export const FELICES_CANONICAL_ES_PLATES = Object.freeze({
  1: "Los felices del Señor Jesús",
  2: "Guarda / Respeto",
  3: "Separador Gráfico",
  4: "Página de Cortesía",
  5: "«y abriendo Su boca, les enseñaba diciendo:» (Mt 5:2)",
  6: "«Felices los pobres de espíritu…» (Mt 5:3a)",
  7: "«…pues ellos son el reino del cielo» (Mt 5:3b)",
  8: "«Felices los afligidos…» (Mt 5:4a)",
  9: "«…pues serán reconfortados» (Mt 5:4b)",
  10: "«Felices los humildes…» (Mt 5:5a)",
  11: "«…pues serán herederos de la tierra» (Mt 5:5b)",
  12: "«Felices los hambrientos y sedientos de la rectitud…» (Mt 5:6a)",
  13: "«…pues serán satisfechos» (Mt 5:6b)",
  14: "«Felices los compasivos…» (Mt 5:7a)",
  15: "«…pues ellos recibirán compasión» (Mt 5:7b)",
  16: "«Felices los de limpio corazón…» (Mt 5:8a)",
  17: "«…pues ellos verán a Dios» (Mt 5:8b)",
  18: "«Felices los pacificadores…» (Mt 5:9a)",
  19: "«…pues serán llamados hijos de Dios» (Mt 5:9b)",
  20: "«Felices los perseguidos debido a la rectitud…» (Mt 5:10a)",
  21: "«…pues ellos son el reino del cielo» (Mt 5:10b)",
  22: "«Felices son cuando los insultan, persiguen y falsamente dicen toda maldad contra ustedes debido a Mí» (Mt 5:11)",
  23: "«Alégrense y celebren, porque grande es su recompensa en el cielo…» (Mt 5:12a)",
  24: "«…porque de esta forma persiguieron a los portavoces antes que ustedes» (Mt 5:12b)",
  25: "«Cuando vio a las multitudes, subió a la colina y tomó asiento» (Mt 5:1a)",
  26: "«Sus alumnos se acercaron a Él,» (Mt 5:1b)",
  27: "Él indicó que esta obra sea compartida libremente entre sus felices.",
});

const FELICES_PLATE_TO_MAT5_MAP = Object.freeze({
  5: { verse: 2, role: "full", pairB: null },
  6: { verse: 3, role: "a", pairB: 7 },
  7: { verse: 3, role: "b", pairB: null },
  8: { verse: 4, role: "a", pairB: 9 },
  9: { verse: 4, role: "b", pairB: null },
  10: { verse: 5, role: "a", pairB: 11 },
  11: { verse: 5, role: "b", pairB: null },
  12: { verse: 6, role: "a", pairB: 13 },
  13: { verse: 6, role: "b", pairB: null },
  14: { verse: 7, role: "a", pairB: 15 },
  15: { verse: 7, role: "b", pairB: null },
  16: { verse: 8, role: "a", pairB: 17 },
  17: { verse: 8, role: "b", pairB: null },
  18: { verse: 9, role: "a", pairB: 19 },
  19: { verse: 9, role: "b", pairB: null },
  20: { verse: 10, role: "a", pairB: 21 },
  21: { verse: 10, role: "b", pairB: null },
  22: { verse: 11, role: "full", pairB: null },
  23: { verse: 12, role: "a", pairB: 24 },
  24: { verse: 12, role: "b", pairB: null },
  25: { verse: 1, role: "a", pairB: 26 },
  26: { verse: 1, role: "b", pairB: null },
});

const RTL_LANG_RE = /^(?:ar|arb|fa|fas|pes|ur|urd|he|heb|hbo|ps|pus|sd|snd|ug|uig|syc|dv|div|ckb|prs|azb|pnb|skr|bal|arc)(?:-|$)/i;
const RTL_SCRIPTS = new Set(["Arab", "Aran", "Hebr", "Syrc", "Thaa", "Nkoo"]);
const NASTALIQ_RE = /^(?:ur|urd|pnb|skr|ks|kas)(?:-|$)/i;
const CURSIVE_SCRIPTS = new Set(["Arab", "Aran", "Syrc"]);

const mat5ProjectionCache = new Map();
const mat5InFlight = new Map();
let cachedMasksJson = null;
let masksInFlight = null;
let cachedArchiveFelices = null;
let archiveFelicesInFlight = null;

function escHtml(s) {
  return String(s ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function normalizeLangCode(lang = "es") {
  return String(lang || "es").trim() || "es";
}

export function resolveFelicesDirectionAndScript(lang = "es", meta = null) {
  const clean = normalizeLangCode(lang);
  const script = String(meta?.script || "").trim();
  const isRtl =
    typeof meta?.rtl === "boolean"
      ? meta.rtl
      : String(meta?.dir || "").toLowerCase() === "rtl"
        ? true
        : RTL_SCRIPTS.has(script) || RTL_LANG_RE.test(clean);
  return {
    lang: clean,
    dir: isRtl ? "rtl" : "ltr",
    isRtl,
    script: script || (isRtl ? (NASTALIQ_RE.test(clean) ? "Aran" : "Arab") : "Latn"),
    isNastaliq: NASTALIQ_RE.test(clean) || script === "Aran",
    isCursive: CURSIVE_SCRIPTS.has(script) || RTL_LANG_RE.test(clean),
  };
}

export function isolateRtlReference(text = "", dir = "ltr") {
  const s = String(text || "");
  if (dir !== "rtl") return s;
  return s.replace(
    /\(([^()]*?\d+:\d+[^()]*?)\)/g,
    (_, inner) => `\u2067(${inner.replace(/ /g, "\u00A0").replace(/\d+:\d+[a-z]?/gi, (m) => `\u2066${m}\u2069`)})\u2069`,
  );
}

/**
 * Proyecta las 27 láminas de *Los Felices* desde versículos de `MAT 5:1–12` del `.ekpack`
 * aplicando `ARB-EKOVOZ-165`: corte poético `a/b` solo en `es`; en el resto de idiomas,
 * versículo íntegro en lámina `a` y referencia numérica limpia en lámina `b`.
 */
const MAT_BOOK_NAME_BY_LANG = Object.freeze({
  es: "Mateo", "es-1909": "Mateo", en: "Matthew", fr: "Matthieu", pt: "Mateus", it: "Matteo",
  de: "Matthäus", tr: "Matta", id: "Matius", ru: "Матфея", ar: "متى", arb: "متى",
  fa: "متی", pes: "متی", ur: "متی", urd: "متی", he: "מתי", hi: "मत्ती", bn: "মথি",
  "bn-bd": "মথি", "bn-in": "মথি", npi: "मत्ती", ja: "マタイ", ko: "마태복음",
  "zh-hans": "马太福音", "zh-hant": "馬太福音", sw: "Mathayo", hau: "Matiyu",
});

const COLOPHON_FREE_COPY_BY_LANG = Object.freeze({
  es: "Copia libre sin anuncios", en: "Free ad-free copy", fr: "Copie libre sans publicité",
  pt: "Cópia livre sem anúncios", it: "Copia libera senza pubblicità",
  ar: "نسخة مجانية بدون إعلانات", arb: "نسخة مجانية بدون إعلانات",
  fa: "نسخه رایگان بدون تبلیغات", pes: "نسخه رایگان بدون تبلیغات",
  ur: "اشتہار کے بغیر مفت نسخہ", urd: "اشتہار کے بغیر مفت نسخہ",
  he: "עותק חופשי ללא פרסומות", ru: "Бесплатная копия без рекламы",
  hi: "विज्ञापन-मुक्त निःशुल्क प्रति", bn: "বিজ্ঞাপনমুক্ত বিনামূল্যে কপি",
});

function resolveLocalizedMatBookName(lang = "es", bookNames = null) {
  const fromPack = String(bookNames?.MAT || bookNames?.names?.MAT || "").trim();
  if (fromPack && !/^MAT$/i.test(fromPack)) return fromPack;
  const clean = normalizeLangCode(lang).toLowerCase();
  const base = clean.split("-")[0];
  return MAT_BOOK_NAME_BY_LANG[clean] || MAT_BOOK_NAME_BY_LANG[base] || "Matthew";
}

function buildLocalizedColophonText(lang, translationName, license) {
  const clean = normalizeLangCode(lang).toLowerCase();
  const base = clean.split("-")[0];
  const prefix = COLOPHON_FREE_COPY_BY_LANG[clean] || COLOPHON_FREE_COPY_BY_LANG[base] || "Free ad-free copy";
  return `${prefix} · ekovoz.github.io/felices/ · ${translationName || lang} · ${license || "CC-BY-SA-4.0"}`;
}

export function projectFelicesPlatesFromMat5({
  lang = "es",
  mat5Verses = [],
  matName = "",
  translationName = "",
  license = "CC-BY-SA-4.0",
  colophonMode = "public_share",
} = {}) {
  const cleanLang = normalizeLangCode(lang);
  const resolvedMat = String(matName || "").trim() || resolveLocalizedMatBookName(cleanLang);
  const isStealthZero = colophonMode === "stealth_zero";
  if (cleanLang === "es" || cleanLang === "es-1909") {
    const plates = cleanLang === "es"
      ? { ...FELICES_CANONICAL_ES_PLATES }
      : projectVersesMap(cleanLang, mat5Verses, resolvedMat, translationName, license, colophonMode);
    if (isStealthZero) {
      plates[27] = "";
    }
    return {
      lang: cleanLang,
      source: cleanLang === "es" ? "canonical_es" : "ekpack_mat5",
      coverTitle: FELICES_CANONICAL_ES_PLATES[1],
      coverSubtitle: "Mateo 5:1–12",
      colophonMode: isStealthZero ? "stealth_zero" : "public_share",
      colophonText: isStealthZero
        ? ""
        : `${FELICES_CANONICAL_ES_PLATES[27]} · Copia libre sin anuncios · ekovoz.github.io/felices/es/`,
      plates,
    };
  }
  return {
    lang: cleanLang,
    source: "ekpack_mat5",
    coverTitle: `${resolvedMat} 5:1–12`,
    coverSubtitle: "",
    colophonMode: isStealthZero ? "stealth_zero" : "public_share",
    colophonText: isStealthZero
      ? ""
      : buildLocalizedColophonText(cleanLang, translationName, license),
    plates: projectVersesMap(cleanLang, mat5Verses, resolvedMat, translationName, license, colophonMode),
  };
}

function projectVersesMap(lang, verses, matName, translationName, license, colophonMode = "public_share") {
  const isStealthZero = colophonMode === "stealth_zero";
  const resolvedMat = String(matName || "").trim() || resolveLocalizedMatBookName(lang);
  const byVerse = new Map();
  for (const row of Array.isArray(verses) ? verses : []) {
    const st = Number(row?.start);
    const en = Number(row?.end ?? row?.start);
    const txt = String(row?.text || "").trim();
    if (!Number.isFinite(st) || !txt) continue;
    for (let v = st; v <= en; v += 1) {
      byVerse.set(v, { start: st, end: en, text: v === st ? txt : "" });
    }
  }
  const plates = {
    1: `${resolvedMat} 5:1–12`,
    2: "",
    3: "",
    4: "",
    27: isStealthZero
      ? ""
      : buildLocalizedColophonText(lang, translationName, license),
  };
  for (const [pKey, meta] of Object.entries(FELICES_PLATE_TO_MAT5_MAP)) {
    const pIdx = Number(pKey);
    const entry = byVerse.get(meta.verse);
    if (!entry) {
      plates[pIdx] = `5:${meta.verse}`;
      continue;
    }
    const refStr = entry.end > entry.start ? `5:${entry.start}-${entry.end}` : `5:${meta.verse}`;
    if (meta.role === "b" || !entry.text) {
      plates[pIdx] = refStr;
    } else {
      plates[pIdx] = `${entry.text} (${refStr})`;
    }
  }
  return plates;
}

export function getCachedFelicesProjection(lang = "es") {
  return mat5ProjectionCache.get(normalizeLangCode(lang)) || null;
}

export async function hydrateFelicesMat5ForLang(lang = "es", { dataLayer = null, catalog = null } = {}) {
  const cleanLang = normalizeLangCode(lang);
  if (cleanLang === "es") {
    const esProj = projectFelicesPlatesFromMat5({ lang: "es" });
    mat5ProjectionCache.set("es", esProj);
    return esProj;
  }
  if (mat5ProjectionCache.has(cleanLang)) return mat5ProjectionCache.get(cleanLang);
  if (!dataLayer || typeof dataLayer.loadChapter !== "function") return null;
  if (mat5InFlight.has(cleanLang)) return mat5InFlight.get(cleanLang);

  const task = (async () => {
    try {
      const [chapRes, bookNames] = await Promise.all([
        dataLayer.loadChapter({ lang: cleanLang, book: "MAT", chapter: 5 }),
        typeof dataLayer.loadBookNames === "function" ? dataLayer.loadBookNames(cleanLang).catch(() => null) : Promise.resolve(null),
      ]);
      if (!chapRes || chapRes.status !== "ready" || !Array.isArray(chapRes.verses)) return null;
      const packsList = Array.isArray(catalog?.packs) ? catalog.packs : [];
      const meta = packsList.find((p) => String(p?.lang || "").toLowerCase() === cleanLang.toLowerCase()) || null;
      const matName = resolveLocalizedMatBookName(cleanLang, bookNames);
      const proj = projectFelicesPlatesFromMat5({
        lang: cleanLang,
        mat5Verses: chapRes.verses,
        matName,
        translationName: meta?.translation_name || meta?.translation || meta?.name || cleanLang,
        license: meta?.license || meta?.spdx || "CC-BY-SA-4.0",
      });
      proj.dirMeta = resolveFelicesDirectionAndScript(cleanLang, meta);
      mat5ProjectionCache.set(cleanLang, proj);
      return proj;
    } catch {
      return null;
    } finally {
      mat5InFlight.delete(cleanLang);
    }
  })();

  mat5InFlight.set(cleanLang, task);
  return task;
}

export async function loadFelicesMasksOnce(fetchImpl = typeof fetch === "function" ? fetch : null) {
  if (cachedMasksJson) return cachedMasksJson;
  if (typeof fetchImpl !== "function") return null;
  if (!masksInFlight) {
    masksInFlight = fetchImpl("assets/felices/masks.json")
      .then((r) => (r && r.ok ? r.json() : null))
      .then((doc) => {
        if (doc && typeof doc === "object") cachedMasksJson = doc;
        return cachedMasksJson;
      })
      .catch(() => null)
      .finally(() => { masksInFlight = null; });
  }
  return masksInFlight;
}

export async function loadArchiveFelicesIndex(fetchImpl = typeof fetch === "function" ? fetch : null) {
  if (cachedArchiveFelices) return cachedArchiveFelices;
  if (typeof fetchImpl !== "function") return null;
  if (!archiveFelicesInFlight) {
    archiveFelicesInFlight = fetchImpl("data/archive_felices.json")
      .then((r) => (r && r.ok ? r.json() : null))
      .then((doc) => {
        if (doc && typeof doc === "object" && doc.items) cachedArchiveFelices = doc;
        return cachedArchiveFelices;
      })
      .catch(() => null)
      .finally(() => { archiveFelicesInFlight = null; });
  }
  return archiveFelicesInFlight;
}

export function renderFelicesMaskOverlayHtml({
  plateIndex = 1,
  verseText = "",
  mask = null,
  dir = "ltr",
  lang = "es",
} = {}) {
  const txt = String(verseText || "").trim();
  if (!mask || !txt) return "";
  const leftPct = (((Number(mask.x) || 0) / 2480) * 100).toFixed(2);
  const topPct = (((Number(mask.y) || 0) / 3509) * 100).toFixed(2);
  const widthPct = (((Number(mask.width) || 1800) / 2480) * 100).toFixed(2);
  const heightPct = (((Number(mask.height) || 300) / 3509) * 100).toFixed(2);
  const alignCss = dir === "rtl" ? "right" : (mask.align || "center");
  const isolated = isolateRtlReference(txt, dir);
  return (
    `<div class="felices-plate-mask-overlay" lang="${escHtml(lang)}" dir="${dir === "rtl" ? "rtl" : "ltr"}" ` +
    `data-plate-overlay="${Number(plateIndex) || 1}" ` +
    `data-mask-left="${leftPct}%" data-mask-top="${topPct}%" ` +
    `data-mask-width="${widthPct}%" data-mask-height="${heightPct}%" data-mask-align="${escHtml(alignCss)}">` +
    `<span class="felices-plate-mask-text">${escHtml(isolated)}</span>` +
    `</div>`
  );
}

function applyFelicesMaskOverlayGeometry(hostEl) {
  const box = hostEl?.querySelector?.(".felices-plate-mask-overlay");
  if (!box?.style) return;
  const ds = box.dataset || {};
  const g = (attr, dsKey) => ds[dsKey] || box.getAttribute?.(attr) || "";
  Object.assign(box.style, {
    position: "absolute",
    left: g("data-mask-left", "maskLeft") || "0%",
    top: g("data-mask-top", "maskTop") || "0%",
    width: g("data-mask-width", "maskWidth") || "72%",
    height: g("data-mask-height", "maskHeight") || "8.5%",
    background: "#fff",
    alignContent: "center",
    padding: "4px 8px",
    boxSizing: "border-box",
    textAlign: g("data-mask-align", "maskAlign") || "center",
    color: "#111",
    lineHeight: "1.4",
  });
  const span = box.querySelector?.(".felices-plate-mask-text");
  if (span?.style) {
    Object.assign(span.style, {
      fontSize: "clamp(11px,1.8vw,18px)",
      overflowWrap: "anywhere",
    });
  }
}

export function applyFelicesDownloadLinksToDoc({
  doc,
  lang = "es",
  fallbackLang = "",
  paperFormat = "a4",
  activeArchiveIdx = null,
} = {}) {
  const pL = String(lang || "es").trim() || "es";
  const f = paperFormat === "letter" ? "letter" : "a4";
  const sH = `#felices-${pL}-sheets-${f}`;
  const bH = `#felices-${pL}-booklet-${f}`;
  const archEntry = activeArchiveIdx?.items?.[pL] || (fallbackLang && activeArchiveIdx?.items?.[fallbackLang]) || null;
  for (const [id, h, fn, md] of [
    ["linkSheets", sH, `felices-${pL}-v2-sheets-${f}.pdf`, "sheets"],
    ["linkBooklet", bH, `felices-${pL}-v2-booklet-${f}.pdf`, "booklet"],
  ]) {
    const e = doc?.getElementById?.(id);
    if (!e) continue;
    e.href = h;
    e.setAttribute?.("download", fn);
    e.setAttribute?.("data-felices-lang", pL);
    e.setAttribute?.("data-felices-mode", md);
    e.setAttribute?.("data-felices-paper", f);
    e.setAttribute?.("data-felices-engine", "wasm-local");
    if (archEntry?.[`${md}_url`]) e.setAttribute?.("data-archive-mirror", archEntry[`${md}_url`]);
    else e.removeAttribute?.("data-archive-mirror");
  }
  return { distLang: pL, sheetsHref: sH, bookletHref: bH, paperFormat: f, archiveUrl: archEntry?.item_url || "" };
}

export function syncLocalizedFelicesArtHost({
  doc,
  frameEl,
  imgEl,
  plateIndex = 1,
  totalPlates = 27,
  lang = "es",
  uiLocale = "es",
  verseText = "",
  refLabel = "",
  dir = "ltr",
  activeMasks = null,
  renderCardHtml = null,
} = {}) {
  const isEs = String(lang || "es").trim().toLowerCase().startsWith("es");
  const hideSpanishCover = plateIndex === 1 && !isEs;
  if (imgEl) imgEl.hidden = hideSpanishCover;
  let loc = doc?.getElementById?.("focalPlateLocalizedArt");
  if (!loc && frameEl && doc?.createElement) {
    loc = doc.createElement("div");
    loc.id = "focalPlateLocalizedArt";
    loc.className = "felices-localized-plate-host";
    frameEl.insertBefore?.(loc, imgEl?.nextSibling || null);
  }
  if (!loc) return;
  if (hideSpanishCover && typeof renderCardHtml === "function") {
    loc.innerHTML = renderCardHtml({ plateIndex, totalPlates, lang, uiLocale, verseText, refLabel, dir });
    loc.hidden = false;
    return;
  }
  const mask = activeMasks?.[String(plateIndex).padStart(4, "0")];
  if (!isEs && plateIndex >= 5 && plateIndex <= 26 && mask) {
    loc.innerHTML = renderFelicesMaskOverlayHtml({ plateIndex, verseText, mask, dir, lang });
    applyFelicesMaskOverlayGeometry(loc);
    loc.hidden = false;
  } else {
    loc.hidden = true;
  }
}

/**
 * Codifica payload binario `EKFL` idéntico al decodificador `crates/ekovoz-player-wasm/src/felices_pdf.rs`.
 */
export function encodeEkflBinaryPayload({
  lang = "es",
  uiLocale = "es",
  paperFormat = "a4",
  isBooklet = false,
  isRtl = false,
  isNastaliq = false,
  isCursive = false,
  coverTitle = "Mateo 5:1–12",
  coverSubtitle = "Los Felices",
  colophonMode = "public_share",
  colophonText = "Copia libre sin anuncios · ekovoz.github.io/felices/es/",
  plates = [],
  secondaryFontBytes = null,
} = {}) {
  const isStealthZero = colophonMode === "stealth_zero";
  const effectiveCoverSubtitle = isStealthZero && /ekovoz|github\.io|archive\.org/i.test(String(coverSubtitle || ""))
    ? ""
    : String(coverSubtitle || "");
  const effectiveColophonText = isStealthZero ? "" : String(colophonText || "");
  const enc = new TextEncoder();
  const strChunks = [];
  const pushU16Str = (arr, s) => {
    const b = enc.encode(String(s || ""));
    const hdr = new Uint8Array(2);
    new DataView(hdr.buffer).setUint16(0, Math.min(65535, b.byteLength), true);
    arr.push(hdr, b.subarray(0, 65535));
  };
  const head = new Uint8Array(8);
  head.set([0x45, 0x4b, 0x46, 0x4c], 0); // "EKFL"
  head[4] = paperFormat === "letter" ? 1 : 0;
  head[5] = (isBooklet ? 1 : 0) | (isRtl ? 2 : 0) | (isNastaliq ? 4 : 0) | (isCursive ? 8 : 0) | (isStealthZero ? 16 : 0);
  new DataView(head.buffer).setUint16(6, plates.length, true);
  strChunks.push(head);
  for (const s of [lang, uiLocale, coverTitle, effectiveCoverSubtitle, effectiveColophonText]) pushU16Str(strChunks, s);

  for (const pl of plates) {
    pushU16Str(strChunks, pl.plateId || "0001");
    pushU16Str(strChunks, pl.text || "");
    pushU16Str(strChunks, pl.reference || "");
    const pairByte = new Uint8Array([pl.pairedBIndex !== null && pl.pairedBIndex !== undefined ? pl.pairedBIndex : 0xff]);
    strChunks.push(pairByte);
    if (pl.mask) {
      const mBuf = new Uint8Array(12);
      const mdv = new DataView(mBuf.buffer);
      mBuf[0] = 1;
      mdv.setUint16(1, Math.round(Number(pl.mask.x) || 0), true);
      mdv.setUint16(3, Math.round(Number(pl.mask.y) || 0), true);
      mdv.setUint16(5, Math.round(Number(pl.mask.width) || 1800), true);
      mdv.setUint16(7, Math.round(Number(pl.mask.height) || 300), true);
      mBuf[9] = pl.mask.align === "left" ? 1 : pl.mask.align === "right" ? 2 : 0;
      mdv.setUint16(10, Math.round((Number(pl.mask.font_size) || 17) * 10), true);
      strChunks.push(mBuf);
    } else {
      strChunks.push(new Uint8Array([0]));
    }
    const jpg = pl.jpegBytes instanceof Uint8Array ? pl.jpegBytes : new Uint8Array(0);
    const lenBuf = new Uint8Array(4);
    new DataView(lenBuf.buffer).setUint32(0, jpg.byteLength, true);
    strChunks.push(lenBuf, jpg);
  }
  if (secondaryFontBytes instanceof Uint8Array && secondaryFontBytes.byteLength >= 64) {
    const f2Len = new Uint8Array(4);
    new DataView(f2Len.buffer).setUint32(0, secondaryFontBytes.byteLength, true);
    strChunks.push(f2Len, secondaryFontBytes);
  }
  const total = strChunks.reduce((acc, c) => acc + c.byteLength, 0);
  const out = new Uint8Array(total);
  let off = 0;
  for (const c of strChunks) {
    out.set(c, off);
    off += c.byteLength;
  }
  return out;
}

export async function compileFelicesPdfInBrowser({
  lang = "es",
  uiLocale = "es",
  paperFormat = "a4",
  mode = "sheets",
  colophonMode = "public_share",
  dataLayer = null,
  catalog = null,
  fetchImpl = typeof fetch === "function" ? fetch : null,
  workerRunner = null,
} = {}) {
  const cleanLang = normalizeLangCode(lang);
  const isStealthZero = colophonMode === "stealth_zero";
  const [proj, masks] = await Promise.all([
    hydrateFelicesMat5ForLang(cleanLang, { dataLayer, catalog }),
    loadFelicesMasksOnce(fetchImpl),
  ]);
  const activeProj = proj || projectFelicesPlatesFromMat5({ lang: cleanLang, colophonMode });
  const dirMeta = activeProj.dirMeta || resolveFelicesDirectionAndScript(cleanLang, null);

  const plateJpegs = await Promise.all(
    Array.from({ length: 27 }, async (_, idx) => {
      if (idx === 0 || typeof fetchImpl !== "function") return new Uint8Array(0);
      const num = String(idx + 1).padStart(2, "0");
      try {
        const res = await fetchImpl(`assets/felices/plates/${num}.jpg`);
        return res && res.ok ? new Uint8Array(await res.arrayBuffer()) : new Uint8Array(0);
      } catch {
        return new Uint8Array(0);
      }
    }),
  );

  const plates = Array.from({ length: 27 }, (_, idx) => {
    const pNum = idx + 1;
    const pid = String(pNum).padStart(4, "0");
    const mapMeta = FELICES_PLATE_TO_MAT5_MAP[pNum];
    return {
      plateId: pid,
      text: activeProj.plates[pNum] || "",
      reference: mapMeta ? `Mt 5:${mapMeta.verse}` : "",
      pairedBIndex: mapMeta?.pairB ? mapMeta.pairB - 1 : null,
      mask: masks?.[pid] || null,
      jpegBytes: plateJpegs[idx],
    };
  });

  const jobPayload = {
    type: "RENDER_FELICES_PDF",
    lang: cleanLang,
    uiLocale,
    paperFormat: paperFormat === "letter" ? "letter" : "a4",
    isBooklet: mode === "booklet",
    isRtl: dirMeta.isRtl,
    isNastaliq: dirMeta.isNastaliq,
    isCursive: dirMeta.isCursive,
    script: dirMeta.script,
    coverTitle: activeProj.coverTitle,
    coverSubtitle: isStealthZero ? "" : activeProj.coverSubtitle,
    colophonMode: isStealthZero ? "stealth_zero" : "public_share",
    colophonText: isStealthZero ? "" : activeProj.colophonText,
    plates: isStealthZero
      ? plates.map((pl, idx) => (idx === plates.length - 1 && /ekovoz|github\.io|archive\.org/i.test(pl.text) ? { ...pl, text: "" } : pl))
      : plates,
  };

  if (typeof workerRunner === "function") return workerRunner(jobPayload);
  if (typeof Worker !== "function") return null;

  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL("./tanda_print_worker.js", import.meta.url), { type: "module" });
    worker.addEventListener("message", (ev) => {
      const msg = ev?.data || {};
      if (msg.type === "felices-pdf-complete") {
        worker.terminate();
        resolve(msg);
      } else if (msg.type === "tanda-error") {
        worker.terminate();
        reject(new Error(msg.error || "Felices WASM PDF error"));
      }
    });
    worker.addEventListener("error", (err) => {
      worker.terminate();
      reject(new Error(err?.message || "Worker error"));
    });
    worker.postMessage(jobPayload);
  });
}
