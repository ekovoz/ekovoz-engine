import { canonicalOrdinalOf } from "./canonical_versification.js";
import { detectScriptUax24Js } from "./uax24_script_core.js";

const BKS = ["MRK", "MAT", "LUK", "JHN"];
export const EVA_BOOK_EMBLEMS = { MRK: "sym-boat-net", MAT: "sym-mount-wheat", LUK: "sym-lamp-road", JHN: "sym-water-vine" };
const ST_D = {
 "PSA.30.1-PSA.30.5": "PSA.30.2-PSA.30.6", "PSA.22.1-PSA.22.8": "PSA.22.2-PSA.22.9",
 "PSA.41.7-PSA.41.10": "PSA.41.8-PSA.41.11", "PSA.22.14-PSA.22.18": "PSA.22.15-PSA.22.19",
 "MIC.5.2-MIC.5.4": "MIC.5.1-MIC.5.3", "PSA.89.8-PSA.89.11": "PSA.89.9-PSA.89.12",
 "EXO.8.18-EXO.8.19": "EXO.8.14-EXO.8.15", "PSA.51.15-PSA.51.17": "PSA.51.17-PSA.51.19",
 "JOL.2.28-JOL.2.32": "JOL.3.1-JOL.3.5", "PSA.42.5-PSA.42.8": "PSA.42.6-PSA.42.9",
 "PSA.41.7-PSA.41.9": "PSA.41.8-PSA.41.10", "PSA.80.8-PSA.80.15": "PSA.80.9-PSA.80.16",
};
export { ST_D as EVA_OT_ENG_TO_ORG_DELTAS };

const trim = (s) => String(s || "").trim(), up = (s, d = "") => String(s || d).toUpperCase();
const vTxt = (it) => trim(typeof it === "string" ? it : it?.[2] ?? it?.text);
const coord = (r = "") => {
 const m = trim(r).match(/^([1-3]?[A-Z]{2,3})\.(\d+)\.(\d+)$/i);
 return m ? { book: up(m[1]), chapter: +m[2] || 1, verse: +m[3] || 1 } : null;
};

export const parseOsisRange = (raw = "") => {
 const [a, b] = trim(raw).split("-"), s = coord(a);
 return s ? { book: s.book, start: s, end: (b && coord(b)) || s } : null;
};

const se = (x) => { const s = x?.start || coord(x?.startRef); return s ? [s, x?.end || coord(x?.endRef) || s] : []; };
const exp = (a) => (a || []).map((e) => (e.start ? e : expandPlanEncounter(e)));

export function formatHumanRange(lbl, enc, lang = "es", fmt = String) {
 const [s, e] = se(enc);
 if (!s) return lbl;
 const sameC = s.chapter === e.chapter, fn = (n) => fmt(n, lang);
 const tl = sameC && s.verse === e.verse ? "" : `–${sameC ? fn(e.verse) : `${fn(e.chapter)}:${fn(e.verse)}`}`;
 return `${lbl ? `${lbl} ` : ""}${fn(s.chapter)}:${fn(s.verse)}${tl}`;
}

export const formatOsisRangeLabel = (raw = "", res = null, lang = "es", fmt = String) => {
 const r = parseOsisRange(raw);
 return r ? formatHumanRange(res ? res(r.book) : r.book, r, lang, fmt) : trim(raw);
};

function scanRange(chs, s, e, chk = false) {
 const ord = (c, v) => (chk ? canonicalOrdinalOf(s.book, c, v) : 0);
 const minO = ord(s.chapter, s.verse), maxO = ord(e.chapter, e.verse), out = [];
 for (let ch = s.chapter; ch <= e.chapter; ch += 1) {
  const row = Array.isArray(chs?.[ch - 1]) ? chs[ch - 1] : chs?.[ch];
  if (!row) continue;
  const v1 = ch === s.chapter ? Math.max(1, s.verse) : 1;
  const v2 = ch === e.chapter ? Math.min(row.length, e.verse) : row.length;
  for (let v = v1; v <= v2; v += 1) {
   const o = minO && maxO ? ord(ch, v) : 0;
   const t = !minO || !maxO || (o >= minO - 2 && o <= maxO + 2) ? vTxt(row[v - 1]) : "";
   if (t) out.push({ chapter: ch, verse: v, text: t });
  }
 }
 return out;
}

export const extractRangeVerseItems = (r, c) => { const p = parseOsisRange(r); return p && c ? scanRange(c, p.start, p.end) : []; };

const sc = (s, hant) => (s === "Hans" && hant ? "Hant" : s);
const ALT = Object.fromEntries((
 "es-1909:es bn-bd:bn bn-in:bn zh-hans:zh-Hans zh-hant:zh-Hant spa:es eng:en fra:fr por:pt deu:de ita:it rus:ru arb:ar "
 + "hin:hi ben:bn urd:ur pes:fa heb:he zho:zh jpn:ja kor:ko ind:id swa:sw vie:vi tha:th tur:tr pol:pl ukr:uk nld:nl ell:el ron:ro tam:ta tel:te"
).split(" ").map((x) => x.split(":")));

export function expandPlanEncounter(raw = {}) {
 const sc0 = coord(raw.s) || { book: up(raw.b, "MRK"), chapter: 1, verse: 1 }, g = (k) => raw[k] || "";
 return {
  id: g("id"), book: up(raw.b, sc0.book), encounterInBook: +raw.n || 1, station: +raw.st || 1,
  annualWeek: +raw.w || 1, annualPrimary: (raw.annualPrimary ?? raw.ap) === true, startRef: g("s"), endRef: g("e"),
  start: sc0, end: coord(raw.e) || sc0, verseCount: +raw.vc || 1, symbolId: raw.sym || "sym-lamp-road",
  anchorRef: raw.anc || g("s"), otRef: g("ot"), synRef: g("syn"), ntRef: g("nt"), locRef: g("loc"),
 };
}

export function resolveEncounterVersesTolerant(enc, chs = null, skip = false) {
 const [s, e] = se(enc), vs = enc?.mergedSources?.length > 1
  ? enc.mergedSources.flatMap((u) => resolveEncounterVersesTolerant({ ...u, anchorRef: enc.anchorRef || enc.mergedSources[0]?.anchorRef || "" }, chs, 1).verses)
  : s && chs ? scanRange(chs, s, e, 1).map((v) => ({ ...v, isAnchor: `${s.book}.${v.chapter}.${v.verse}` === enc.anchorRef })) : [];
 if (!skip && vs.length && !vs.some((v) => v.isAnchor)) vs[0].isAnchor = true;
 const ratio = Math.min(1, vs.length / Math.max(1, +enc?.verseCount || 1));
 return { verses: vs, coverageRatio: ratio, isPortion: ratio < 0.85 };
}

export function resolveEchoCascade4Level(
 enc,
 { lookupRangeText: lr, lookupVehicularRangeText: lv, resolveEchoBookTitle: rt, guardaLocale: gd, anchorText = "" } = {},
) {
 const fmt = (r, v = false) => (rt ? rt(r, v) : r);
 const hit = (w) => Array.isArray(w) && w.length ? { text: w.map((x) => x.text).join(" "), verses: w }
  : (w = trim(typeof w === "string" ? w : "")) ? { text: w } : null;
 const look = (fn, r, c = r && fn ? trim(r) : "") => (c && (hit(fn(c)) || (ST_D[c] && hit(fn(ST_D[c]))))) || null;
 for (const [lvl, fn, r, v] of [[1, lr, enc?.otRef], [2, lr, enc?.ntRef], [2, lr, enc?.synRef], [3, lv, enc?.otRef, true]]) {
  const h = look(fn, r);
  if (h) return { level: lvl, label: fmt(r, v), ...h };
 }
 const loc = look(lr, enc?.locRef), txt = loc?.text || trim(anchorText);
 const fRef = txt ? enc?.locRef || enc?.anchorRef || enc?.startRef || "" : String(enc?.otRef || enc?.synRef || enc?.anchorRef || "Guarda");
 return {
  level: 4, label: fmt(fRef), text: txt || [gd?.sh, gd?.q].filter(Boolean).join(" · ") || "Recontar.",
  ...(loc?.verses ? { verses: loc.verses } : {}),
 };
}

export function assignChronologicalPairSubs(encs = []) {
 const seen = new Map();
 return (encs || []).map((e) => {
  if (e?.mergedSources?.length > 1) return { ...e, pairSub: "1+2" };
  const n = (seen.get(e.annualWeek) || 0) + 1;
  seen.set(e.annualWeek, n);
  return { ...e, pairSub: n >= 2 ? 2 : 1 };
 });
}

export function filterEncountersByPace(encs = [], pace = "1y", { isPortion = false, presentIds = null } = {}) {
 let list = exp(encs);
 if (presentIds instanceof Set) list = list.filter((e) => presentIds.has(e.id));
 if (isPortion || String(pace) !== "1y") return assignChronologicalPairSubs(list);
 const byWk = new Map();
 for (const e of list) byWk.set(e.annualWeek, [...(byWk.get(e.annualWeek) || []), e]);
 return [...byWk.keys()].sort((a, b) => a - b).map((wk) => {
  const p = byWk.get(wk).sort((a, b) => a.encounterInBook - b.encounterInBook), pri = p.find((x) => x.annualPrimary) || p[0], a = p[0], b = p.at(-1);
  return {
   ...pri, pairSub: p.length > 1 ? "1+2" : 1, start: a.start, end: b.end, startRef: a.startRef,
   endRef: b.endRef, verseCount: p.reduce((s, x) => s + x.verseCount, 0), mergedIds: p.map((x) => x.id), mergedSources: p,
  };
 });
}

export const resolveClosureMarksForScript = (sc = "Latn") => {
 const a = sc === "Arab" || sc === "Aran", rtl = a || /^(Hebr|Syrc|Thaa|Nkoo)$/.test(sc);
 return { icons: ["★", a ? "؟" : "?", rtl ? "←" : "→"], rtl };
};

export function decodeShelfProfileTuple(raw, ot = {}) {
 if (!Array.isArray(raw)) return null;
 const sc = String(raw[0] || "Latn"), cm = resolveClosureMarksForScript(sc), pm = +raw[3] || 0;
 const bk = Object.fromEntries(BKS.map((k, i) => [k, raw[5 + i]]).filter(([, v]) => v));
 return { sc, rtl: !!raw[1], marks: cm.icons, br: raw[2] || "en", por: pm !== 0, porMask: pm,
  av: BKS.filter((_, i) => raw[4] & (1 << i)), bk, ot };
}

const pMap = (lp) => lp?.p || {};
export function resolveLangProfileV2(lang = "es", lp = null, sample = "", otDoc = null) {
 const c = trim(lang), lc = c.toLowerCase().replace(/_/g, "-"), pm = pMap(lp), alt = ALT[lc] || "";
 const raw = pm[c] || pm[lc] || (alt && pm[alt]), ot = otDoc?.ot?.[c] || otDoc?.ot?.[alt] || {};
 const txt = trim(sample), hant = /hant|-tw|-hk|-mo/.test(lc);
 const mk = (x) => { const f = sc(x, hant), k = resolveClosureMarksForScript(f); return { sc: f, rtl: k.rtl, marks: k.icons }; };
 if (raw) {
  const d = decodeShelfProfileTuple(raw, ot);
  return txt ? { ...d, ...mk(detectScriptUax24Js(txt)) } : { ...d, sc: sc(d.sc, hant) };
 }
 return { ...mk(txt ? detectScriptUax24Js(txt) : hant ? "Hant" : "Latn"), br: "en", por: false, porMask: 0, av: [], bk: {}, ot };
}

export function resolveBookLabel(bookCode, bn = null, gd = null, lang = "es", lp = null, otDoc = null) {
 const bk = up(bookCode, "MRK"), ok = (s) => s && (up(s) !== bk || (bk === "JOB" && trim(s) === "Job"));
 const rp = (l) => resolveLangProfileV2(l, lp, "", otDoc), prof = lp?.p ? rp(lang) : lp?.bk ? lp : null, br = prof?.br && lp?.p ? rp(prof.br) : null;
 const hit = bn?.books?.find((b) => up(b?.code) === bk)?.name, gTab = gd?.book_titles ? gd : null, bt = gTab?.book_titles;
 const pos = gTab?.book_order?.indexOf(bk) ?? -1, row = bt?.[gTab?.book_title_aliases?.[lang] || lang] || bt?.[lang];
 return [prof?.bk?.[bk], hit, pos >= 0 && row?.[pos], prof?.ot?.[bk] || otDoc?.ot?.[lang]?.[bk], br?.bk?.[bk], br?.ot?.[bk]].find(ok) || bk;
}

export function resolveGuardaForLocale(gd = null, lang = "es", uiLocale = "es", lp = null, sample = "", vehOvr = "") {
 const prof = resolveLangProfileV2(lang, lp, sample), locs = gd?.locales || {}, al = gd?.locale_aliases || {};
 const l = trim(lang), u = trim(uiLocale) || "es";
 const e = locs[[l, al[l], prof.br, u, al[u], "es", "en"].find((x) => x && locs[x])]
  || { sc: "Latn", r: "Recontar", sh: "Brilla", q: "Pregunta", st: "Paso" };
 const s = prof.sc !== "Latn" || pMap(lp)[l] ? prof.sc : e.sc, m = resolveClosureMarksForScript(s);
 const vehSc = lp ? resolveLangProfileV2(trim(vehOvr || prof.br || "en"), lp).sc : "Latn";
 return { ...e, sc: s, rtl: m.rtl, textRtl: !!e.rtl, marks: m, vehSc };
}

export function computeBookletPartsRecommendation({ totalVerses: tv = 900, booklet4n: b = false, fontPt: f = 11.5, diglossic: d = false } = {}) {
 const v = f >= 13 ? 13 : 17, vpp = d ? v / 2 : v, est = b ? Math.max(1, Math.ceil(Math.max(12, Math.ceil((+tv || 600) / vpp) + 6) / 60)) : 1;
 return { estimatedParts: est, recommendLibro1N: !!(b && est > 3) };
}

export function resolveHybridPdfRoute({
 lang = "es", bookCode = "MRK", archiveIndex: ax = null, online: on = true, paper: p = "a4", fontPt: f = 11.5, diglossic: d = false, booklet4n: b = false,
} = {}) {
 const raw = ax?.languages?.[trim(lang) || "es"]?.[up(bookCode, "MRK")] || null, en = raw && Number(raw.engine_rev || 1) >= 2 ? raw : null;
 return on && p === "a4" && +f <= 11.5 && !d && !b && en?.archive_pdf_url ? { mode: "fast-path", url: en.archive_pdf_url, entry: en } : { mode: "wasm-custom" };
}

export const sanitizeInlineSymbolsSvg = (raw = "") => {
 const s = trim(raw);
 return /^<svg[\s\S]*<defs>[\s\S]*<\/svg>/.test(s) && !/<script|foreignObject|on\w+=/i.test(s) ? s : "";
};

export const trEva = (s, k, d, d2) => {
 const p = `evangelios.${k}`, v = s?.t?.(p, "");
 return v && v !== p ? v : d2 ?? d;
};

export const resolveEvangeliosRehydrateTarget = (s = {}) => {
 const w = trim(s.evangeliosWeekId);
 return [trim(s.evangeliosQuarter) || "T1", trim(s.evangeliosEncounterId) || (w !== "work" ? w : "")];
};

export function summarizeEvangeliosShelf(encs = [], evaCaps = null, archiveIndex = null, lang = "es", lp = null) {
 const list = exp(encs), prof = lp ? resolveLangProfileV2(lang, lp) : null;
 const avail = new Set(evaCaps?.availableBooks ?? (prof ? prof.av : BKS));
 const books = BKS.filter((b) => avail.has(b)).map((b) => {
  const items = list.filter((e) => e.book === b), arch = archiveIndex?.languages?.[lang]?.[b], v2 = +arch?.engine_rev >= 2;
  const pc = lp?.pc?.[lang]?.[b], porLp = lp?.cols?.[3] === "pm" ? (prof?.porMask || 0) & (1 << BKS.indexOf(b)) : prof?.por;
  const isPortion = Boolean((v2 ? arch?.is_portion : null) ?? evaCaps?.isPortionByBook?.[b] ?? porLp);
  return {
   book: b, encounterCount: pc ? pc[1] : items.length, firstEncounterId: items[0]?.id || `${b.toLowerCase()}-01`,
   totalVerses: items.reduce((a, e) => a + e.verseCount, 0), isPortion, portionPct: pc ? pc[0] : (isPortion ? 0 : 100),
   fastPathUrl: v2 ? (arch?.archive_pdf_url || "") : "",
  };
 });
 return {
  productMode: evaCaps?.productMode || (books.length === 4 ? "full_series" : books.length ? "individual_manuals" : "excluded"),
  books, totalEncounters: books.reduce((a, b) => a + b.encounterCount, 0),
 };
}
