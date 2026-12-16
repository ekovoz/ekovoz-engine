import { canonicalOrdinalOf, escapeHtml as H } from "./bridge_and_chapter.js";
import { formatLocalizedNumeralWeb as F } from "./i18n.js";

// --- [uax24_script_core.js] ---
// Detector UAX #24 compartido (29 escrituras, primeros 512 caracteres alfabéticos, 0 tabla ISO-639 estática).
const R = [
  ["Arab", 0x600, 0x6ff, 0x750, 0x77f, 0x8a0, 0x8ff], ["Jpan", 0x3040, 0x30ff, 0x31f0, 0x31ff],
  ["Hang", 0xac00, 0xd7af, 0x1100, 0x11ff], ["Hans", 0x4e00, 0x9fff, 0x3400, 0x4dbf],
  ["Grek", 0x370, 0x3ff, 0x1f00, 0x1fff], ["Latn", 0x41, 0x24f, 0x1e00, 0x1eff],
  ["Hebr", 0x590, 0x5ff], ["Syrc", 0x700, 0x74f], ["Thaa", 0x780, 0x7bf], ["Nkoo", 0x7c0, 0x7ff], ["Tibt", 0xf00, 0xfff],
  ["Mymr", 0x1000, 0x109f], ["Ethi", 0x1200, 0x137f], ["Tfng", 0x2d30, 0x2d7f], ["Geor", 0x10a0, 0x10ff],
  ["Armn", 0x530, 0x58f], ["Cyrl", 0x400, 0x52f], ["Deva", 0x900], ["Beng", 0x980], ["Guru", 0xa00],
  ["Gujr", 0xa80], ["Orya", 0xb00], ["Taml", 0xb80], ["Telu", 0xc00], ["Knda", 0xc80], ["Mlym", 0xd00],
  ["Sinh", 0xd80], ["Thai", 0xe00], ["Laoo", 0xe80], ["Khmr", 0x1780],
];
export function detectScriptUax24Js(sampleText = "") {
  const c = {};
  let seen = 0;
  for (const ch of String(sampleText || "")) {
    const cp = ch.codePointAt(0) || 0;
    if (cp <= 0x40 || (cp >= 0x5b && cp <= 0x60) || (cp >= 0x7b && cp <= 0xbf)) continue;
    outer: for (const [s, ...p] of R) {
      for (let i = 0; i < p.length; i += 2) {
        if (cp >= p[i] && cp <= (p[i + 1] ?? p[i] + 0x7f)) { c[s] = (c[s] || 0) + 1; break outer; }
      }
    }
    if (++seen >= 512) break;
  }
  if (c.Jpan) return "Jpan";
  if (c.Hang) return "Hang";
  let best = "Latn", bestVal = 0;
  for (const [k, v] of Object.entries(c)) if (v > bestVal) { bestVal = v; best = k; }
  return best;
}

// --- [evangelios_v2_core.js] ---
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

// --- [evangelios_v2_render.js] ---
const DROP = /^(Latn|Cyrl|Grek)$/, RTL = /^(Arab|Aran|Hebr|Syrc|Thaa|Nkoo)$/, UI_RTL = /^(ar|he|ur|fa|ps|sd|ug|yi|ku)/i;
const SEA = /^(Mymr|Deva|Beng|Guru|Gujr|Orya|Taml|Telu|Knda|Mlym|Sinh|Thai|Laoo|Khmr|Tibt)$/, OPEN = /^[“«¡¿—"'‘]/;

 const tr = trEva, vn = (n) => `<sup class="verse-num">${H(n)}</sup>`;
const btn = (c, a, l) => `<button type="button" class="e2b${c ? ` ${c}` : ""}" ${a}>${l}</button>`;
const act = (a, l, c = "", ex = "") => btn(c, `data-eva-action="${a}"${ex}`, l);
const ico = (id, sz) => `<svg width="${sz}" height="${sz}" aria-hidden="true"><use href="#${H(id)}"/></svg>`;
const myWbr = (s, x) => (s === "Mymr" ? x.replace(/([^\s\u1039\u103A])(?=[\u1000-\u102A](?![\u1039\u103A]))/g, "$1<wbr>") : x);
const bkT = (st, bk, l = st.lang) => resolveBookLabel(
  bk, l === st.lang ? st.bN : null, st.guardaTable || st.guarda, l, st.profilesTable || st.lp, st.otDoc,
);
const lNm = (st, c) => st.langOptions?.find(([k]) => k === c)?.[1] || c;
const rngL = (st, e, pre = "") => formatHumanRange(pre, e, st.lang, F);
const printBtn = (st) => (st.hs ? "" : act("toggle-print", H(tr(st, "printBtn", "PDF")), "e2p",
 ` id="evaV2PrintBtn" aria-expanded="${!!st.printOpen}" aria-controls="evaV2PrintSheet"`));
const selHtml = (c, list, cur, lb = "") => `<select class="e2s" data-eva-control="${c}"`
 + `${lb ? ` aria-label="${H(lb)}"` : ""}>${(list?.length ? list : [[cur, cur]])
  .map(([v, t]) => `<option value="${H(v)}"${v === cur ? " selected" : ""}>${H(t)}</option>`).join("")}</select>`;
const pillsHtml = (ctrl, lbl, items, active) => {
 const lb = lbl ? ` role="group" aria-label="${H(lbl)}"` : "";
 const row = `<div class="e2pl"${lb} data-eva-control="${ctrl}">${items.map(([v, t, d]) => btn("",
  `data-eva-set="${ctrl}:${v}" aria-pressed="${v === active}"${d ? " disabled" : ""}`, H(t))).join("")}</div>`;
 return lbl ? `<div class="e2t">${H(lbl)}${row}</div>` : row;
};
const uiR = (s) => UI_RTL.test(String(s.uiLocale || "es")), dirA = (b) => (b ? "rtl" : "ltr");
const wrap = (st, scr, body, ex = "") => `<section class="e2${ex}" data-eva-screen="${scr}" `
 + `dir="${dirA(uiR(st))}">${body}${(st.printOpen && st.renderPrintSheet?.(st)) || ""}</section>`;

function renderProseBlocks(verses = [], lang = "es", script = "Latn") {
 const groups = [], simple = DROP.test(script);
 for (const v of verses || []) {
  const p = groups.at(-1), cs = v.verse === 1 && p?.ch !== v.chapter;
  if (!p || cs || v.isAnchor || p.anchor || p.items.length >= 6 || p.ch !== v.chapter) {
   groups.push({ ch: v.chapter, anchor: !!v.isAnchor, cs, items: [v] });
  } else p.items.push(v);
 }
 let prevCh = null;
 return groups.map((g) => {
  const cap = g.cs ? `<span class="${simple ? "e2dc" : "e2cb"}">${H(F(g.ch, lang))}</span>` : "";
  const row = g.items.map((v, i) => {
   const lead = g.cs && i === 0, same = prevCh === null || v.chapter === prevCh || lead;
   const num = same ? F(v.verse, lang) : `${F(v.chapter, lang)}:${F(v.verse, lang)}`;
   prevCh = v.chapter;
   const sup = lead ? "" : vn(num);
   const raw = String(v.text || "").trim(), lp = simple && lead && OPEN.test(raw);
   const txt = myWbr(script, H(lp ? raw.slice(1) : raw));
   return `${sup}${lp ? `<span class="hang-punct">${H(raw[0])}</span>` : ""}${txt}`;
  }).join(" ");
  return `<p${g.anchor ? ' class="anchor-verse"' : ""}>${cap}${row}</p>`;
 }).join("");
}

export function renderEvangeliosShelfHtml(st) {
 const sh = st.shelf, full = sh?.productMode === "full_series", nf = (n) => F(n, st.lang), t = (k, d) => H(tr(st, k, d)), bks = sh?.books || [];
 const totE = sh?.totalEncounters || bks.reduce((a, b) => a + (+b.encounterCount || 0), 0) || (full ? 104 : 18);
 const uL = st.uiLocale || st.lang, nE = H(F(totE, uL)), nH = H(F(Math.ceil(totE / 2), uL));
 const cad = full ? t("cadenceFull", "52")
  : t("cadenceBook", `${nE}/${nH}`).replace("{enc}", nE).replace("{half}", nH).replace(/\b18\b|١٨/, nE).replace(/\b9\b|٩/, nH);
 const r = st.resumeItem, rAut = r?.lang && r.lang !== st.lang ? lNm(st, r.lang) : "", box = (b, c = "") => `<div class="e2bx"${c}>${b}</div>`;
 const cards = bks.map((b) => {
  const dn = [...(st.doneSet || [])].filter((x) => x.startsWith(`${b.book.toLowerCase()}-`)).length;
  const tg = b.isPortion ? `<span class="e2t">${t("portionTag", "Porción")}${b.portionPct ? ` ${nf(b.portionPct)}%` : ""}</span>` : "";
  return box(btn("e2c", `data-eva-open-enc="${H(b.firstEncounterId)}" data-eva-book="${H(b.book)}"`,
   `<span class="e2h">${ico(EVA_BOOK_EMBLEMS[b.book] || "ico-book", 20)}`
   + `<strong>${H(bkT(st, b.book))}</strong>${tg}</span><span class="e2t">${t("enc", "Encuentros")}: ${nf(b.encounterCount)} · ${nf(b.totalVerses)} `
   + `${t("versesAbbr", "vv.")}${dn ? ` · ✓ ${nf(dn)}/${nf(b.encounterCount)}` : ""} →</span>`));
 }).join("");
 const ph = tr(st, "langFilterPlaceholder", "Idioma"), hs = st.hs;
 const flt = `<input type="search" class="e2s" data-eva-filter="lang" aria-label="${H(ph)}" placeholder="${H(ph)}" value="${H(st.langFilter || "")}">`;
 const hdr = `<header class="e2h"><div><h2>${full ? t("seriesTitle", "Serie") : t("manualsTitle", "Evangelios")}</h2><p class="e2t">${cad}</p></div>`
  + `${hs ? "" : `<div class="e2h">${flt}${selHtml("lang", st.langOptions, st.lang, ph)}</div>`}</header>`;
 return wrap(st, "shelf", `${hdr}${r?.enc ? box(btn("e2p",
  `data-eva-open-enc="${H(r.enc)}"${r?.lang ? ` data-eva-resume-lang="${H(r.lang)}"` : ""}`,
  `${t("continueLabel", "Continuar")}${rAut ? ` · ${H(rAut)}` : ""} · ${H(bkT(st, r.book || "MRK", r.lang || st.lang))}`)) : ""}`
  + `${sh?.productMode === "excluded" ? box(`<p>${t("excludedNotice", "—")}</p>`, ' data-eva-empty="excluded"')
  : `<div class="e2g">${cards}</div>${hs ? "" : `<div class="e2h">${printBtn(st)}</div>`}`}`);
}

export function renderEvangeliosReaderHtml(st) {
 const e = st.activeEncounter, g = st.guarda || {}, c = st.cfg || {}, nf = (n) => F(n, st.lang);
 const r = (k, d) => tr(st, k, d), t = (k, d) => H(r(k, d)), bbk = t("booksBack", "‹"), sc = g.sc || "Latn";
 const vSc = g.vehSc || "Latn", vL = st.vehLang || "es";
 const ic = g.marks?.icons || ["★", "?", "→"], por = !!st.shelf?.books?.find((b) => b.book === e.book)?.isPortion;
 const stN = Math.min(4, Math.max(1, +e.station || 1)), cx = (i) => (g.rtl ? 45 - i * 13 : 6 + i * 13);
 const dLn = '<line x1="6" y1="6" x2="45" y2="6" stroke="var(--d)"/>';
 const aLn = stN > 1 ? `<line x1="${cx(0)}" y1="6" x2="${cx(stN - 1)}" y2="6" stroke="var(--a)"/>` : "";
 const cDots = [0, 1, 2, 3].map((i) =>
  `<circle cx="${cx(i)}" cy="6" r="${i === stN - 1 ? 4.2 : 3}" fill="var(--${i < stN ? "a" : "b"})" stroke="var(--${i < stN ? "a" : "d"})"/>`
 ).join("");
 const rail = `<svg class="ev2-compass" width="52" height="12" viewBox="0 0 52 12" `
  + `stroke-width="1.5" aria-hidden="true">${dLn}${aLn}${cDots}</svg>`;
 const pS = typeof e.pairSub === "string" ? e.pairSub : nf(e.pairSub || 1), msgs = [g.sh, g.q, g.st];
 const cmp = `${rail}<span class="e2t">${H(`${nf(e.station || 1)} · ${nf(e.annualWeek || 1)}·${pS}`)}</span>`;
 const isD = (x) => (x?.mergedIds?.length ? x.mergedIds : [x?.id]).every((id) => st.doneSet?.has?.(id));
 const encList = (st.bookEncounters || [e]).map((x, i) => [x.id,
  `${nf(!por && c.pace === "1y" ? i + 1 : (x.encounterInBook || i + 1))} · ${rngL(st, x)}${isD(x) ? " ✓" : ""}`]);
 const { pace = "1y", fontPt: fP = 11.5, diglossic: dG } = c;
 const paceBar = pillsHtml("pace", "", [["1y", r("pace1y", "1y"), por], ["2y", r("pace2y", "2y")]], por ? "2y" : pace);
 const pt = +fP >= 13 ? 13 : 11.5, ptBar = pillsHtml("fontPt", "", [["11.5", "11.5 pt"], ["13", "13 pt"]], String(pt));
 const digBar = pillsHtml("diglossic", r("diglossicLabel", "Diglósico"),
  [["0", r("noLabel", "No")], ["1", r("yesLabel", "1")]], dG ? "1" : "0");
 const vehSel = dG ? `<label class="e2t">${t("bridgeLabel", "↔")}`
  + `${selHtml("vehLang", (st.langOptions || []).filter(([k]) => k !== st.lang), st.vehLang)}</label>` : "";
 const vc = (s) => (DROP.test(s) ? " e2ser" : SEA.test(s) ? " e2sea" : "");
 const pb = (v, l, s, tag = "") => `<div class="e2v${vc(s)}" lang="${H(l)}" dir="${dirA(RTL.test(s))}">`
  + `${tag}${renderProseBlocks(v, l, s)}</div>`;
 let vv;
 if (st.offlineMissing || !st.verses?.length) {
  vv = `<aside class="e2bx" data-eva-empty="offline"><p>${t("offlineNotice", "—")}</p>`
   + `<div class="e2h">${act("retry-load", t("loadReadingBtn", "Cargar"))}${act("back-shelf", bbk)}</div></aside>`;
 } else if (dG && st.diglossicFallback) {
  vv = `<p class="e2t" data-eva-notice="diglossic-fallback">${t("diglossicFallbackNotice", "—")}`
   + `</p>${pb(st.verses, st.lang, sc)}`;
 } else if (dG) {
  const ms = st.verses, vs = st.vehVerses || [], sz = ms.length <= 6 ? ms.length : 5, blks = [];
  const cv = (x) => (x ? x.chapter * 1e3 + x.verse : 0), lb = (l) => `<b class="e2t">${H(lNm(st, l))}</b>`;
  for (let i = 0, pMax = -1; i < ms.length; i += sz) {
   const mS = ms.slice(i, i + sz), min = i ? pMax + 1 : 0, max = i + sz >= ms.length ? Infinity : (cv(mS.at(-1)) || Infinity);
   pMax = max;
   const vS = ms.length <= 6 ? vs : vs.filter((x) => cv(x) >= min && cv(x) <= max);
   blks.push(`<div class="e2dgb">${pb(mS, st.lang, sc, lb(st.lang))}${pb(vS, vL, vSc, lb(vL))}</div>`);
  }
  vv = `<div class="e2dg">${blks.join("")}</div>`;
 } else vv = pb(st.verses, st.lang, sc);
 const tipI = st.activeTip ?? 0, done = isD(e), ret = g.r || r("retellFallback", "Recontar");
 const chips = `<span role="radiogroup" aria-label="${H(ret)}" class="e2h">${ic.map((m, i) => btn("e2k",
  `role="radio" aria-checked="${i === tipI}" tabindex="${i === tipI ? 0 : -1}" data-eva-chip="${i}"`,
  `${m} ${H(msgs[i] || "")}`)).join("")}</span>`;
 const arw = uiR(st) ? ["›", "‹", "→"] : ["‹", "›", "←"];
 const nav = (id, ch, lb, dir) => (id ? btn("", `data-eva-nav="${dir}" data-eva-open-enc="${H(id)}" aria-label="${lb}"`, ch) : "");
 const tip = `<aside class="e2bx ph-mark-tip" data-eva-mark-tip="1" dir="${dirA(g.textRtl)}"><div class="e2h"><span class="e2t">`
  + `${ico("ico-retell", 14)} 1·${H(ret)} · 2·</span>${chips}</div></aside>`;
 const foot = `<div class="e2h e2f1">${nav(st.prevId, arw[0], t("prevEncAria", arw[0]), "prev")}`
  + `${act("toggle-done", `${done ? "✓ " : ""}${t(done ? "markedDoneBtn" : "markDoneBtn", "Leído")}`, done ? "e2p" : "", ` aria-pressed="${done}"`)}`
  + `${nav(st.nextId, arw[1], t("nextEncAria", arw[1]), "next")}</div>`
  + `<div class="e2h e2f2">${printBtn(st)}${act("share-enc", t("shareBtn", "↗"))}`
  + `${st.onOpenBible ? btn("", `data-eva-open-bible="${H(e.startRef)}"`, t("bibleBtn", "Biblia")) : ""}`
  + `${st.shareNote ? `<span class="e2t">${t("copiedLink", "Copiado")}</span>` : ""}</div>`;
 const hdr = `<header class="e2h e2rh">${act("back-shelf", `${arw[2]} ${bbk}`)}${selHtml("encounter", encList, e.id, r("bookLabel", "Evangelio"))}`
  + `${act("toggle-opts", "...", "", ` aria-expanded="${!!st.optsOpen}" aria-label="${t("optsAria", "Opciones de lectura")}"`)}</header>`;
 const ec = st.echo, eL3 = ec?.level === 3, eL = eL3 ? vL : st.lang, eSc = eL3 ? vSc : sc;
 const eBody = ec?.verses?.length
  ? ec.verses.map((v) => `${vn(F(v.verse, eL))}${myWbr(eSc, H(v.text))}`).join(" ")
  : myWbr(eSc, H(ec?.text || ""));
 return wrap(st, "reader", `${hdr}<div class="e2h e2aa"${st.optsOpen ? "" : " hidden"}>${paceBar}${ptBar}${digBar}${vehSel}</div>`
  + `<div class="e2h">${ico(e.symbolId, 22)}<strong>${H(rngL(st, e, bkT(st, e.book)))}</strong>${cmp}</div>`
  + `<aside class="e2bx e2e" lang="${H(eL)}" dir="${dirA(RTL.test(eSc))}"><strong>${H(ec?.label || "")}</strong>`
  + `<p${DROP.test(eSc) ? ' class="e2it"' : ""}>${eBody}</p></aside>`
  + `${vv}${tip}${foot}`, pt >= 13 ? " e2lg" : "");
}

// --- [evangelios_v2_stage.js] ---

const G = globalThis;
const ls = (k, v) => { try {
 const s = G.localStorage, fk = `evangelios_v2_${k}`;
 return v !== undefined ? s?.setItem?.(fk, JSON.stringify(v)) : JSON.parse(s?.getItem?.(fk) || "null");
} catch {} };
export async function mountEvangeliosV2Stage({
 rootEl, dataLayer: dL, dispatchWorker: dw = null, lang = "es", uiLocale = "es", hostedShell: hs = false,
 initialEncounterId: iE = "", initialWeek: iW = "", catalog = null, doc: dA = null,
 t = null, onOpenBible = null, onChangeLang = null, onRouteChange = null,
} = {}) {
 const doc = dA || rootEl?.ownerDocument || G.document, nav = G.navigator, q = (p) => p?.catch(() => null);
 const qs = (s) => rootEl.querySelector?.(s);
 const [plan, gD, lD, ax, bN, rS, lCat] = await Promise.all([
  dL.loadEvangeliosV2Plan(), dL.loadEvangeliosV2Guarda(), q(dL.loadEvangeliosV2ShelfProfiles?.()),
  q(dL.loadEvangeliosV2ArchiveIndex?.()), q(dL.loadBookNames?.(lang)), q(dL.loadEvangeliosV2SymbolDefs?.()),
  !catalog?.packs && q(dL.loadOfflinePacksCatalog?.()),
 ]);
 const cS = sanitizeInlineSymbolsSvg(rS);
 if (cS && doc?.body && doc.createElement && !doc.getElementById?.("evaV2Symbols")) {
  doc.body.appendChild(Object.assign(doc.createElement("div"), { id: "evaV2Symbols", hidden: true, innerHTML: cS }));
 }
 const lp = resolveLangProfileV2(lang, lD), all = (plan?.encounters || []).map(expandPlanEncounter), cM = {};
 const lO = async () => (st.otDoc ??= await q(dL.loadEvangeliosV2OtTitles?.()));
 const lC = async (l, b, k = `${l}:${b}`) => {
  if (cM[k]?.length) return cM[k];
  const ch = (await q(dL.loadBookText?.(l, b)))?.data?.chapters;
  return ch?.length ? (cM[k] = ch) : null;
 };
 const pm = {}, ec = catalog?.packs || lCat?.packs || Object.values(catalog || {});
 for (const x of ec) if (x?.lang) pm[x.lang] = x;
 const lg = Object.keys(lD?.p || {})
  .filter((k) => resolveLangProfileV2(k, lD).av.length > 0).map((k) => [k, pm[k]?.autonym || pm[k]?.name || k]);
 const shelf = summarizeEvangeliosShelf(all, lp.av.length ? null : { productMode: "excluded", availableBooks: [] }, ax, lang, lD);
 const fB = (bk) => shelf.books.find((b) => b.book === bk), iP = (bk) => !!fB(bk)?.isPortion;
 const evs = (e, c) => resolveEncounterVersesTolerant(e, c).verses, bO = (bk) => all.filter((x) => x.book === bk);
 const wkN = +(iW?.match?.(/(\d{1,2})/)?.[1] || 0);
 const wkS = wkN ? filterEncountersByPace(all.filter((x) => fB(x.book)), "1y") : [];
 const ss = rootEl?._evaStash?.lang === lang ? rootEl._evaStash : null;
 const rE = iE && (!ss || iE !== ss.enc) ? iE : ss?.enc || iE;
 const enc0 = all.find((x) => x.id === rE && fB(x.book)) || wkS.find((x) => x.annualWeek === Math.min(52, wkN)) || wkS[0] || null;
 const last = ls("last"), sG = ls("cfg") || {}, sc = ss || sG, qL = /[?&]format=letter\b/i.test(G.location?.search || "");
 const okL = !last?.lang || last.lang === lang ? fB(last?.book) : lg.some(([c]) => c === last.lang);
 const resumeItem = last?.enc && last?.book && okL && all.some((x) => x.id === last.enc) ? last : null;
 const cfg = {
  ...sc, pace: (ss?.pace || last?.pace || sG.pace) === "2y" ? "2y" : "1y",
  fontPt: +(ss?.fontPt || last?.fontPt || sG.fontPt) >= 13 ? 13 : 11.5,
  paper: qL ? "letter" : sc.paper === "letter" ? "letter" : "a4", booklet4n: !!sc.booklet4n, diglossic: !!sc.diglossic,
 };
 const pickV = (c) => (c && c !== lang ? c : lg.find(([k]) => k !== lang)?.[0] || (lang === "es" ? "en" : "es"));
 const d0 = ls("done") || {}, doneSet = new Set(d0[lang] || []);
 const fb = shelf.books[0]?.book || "MRK";
 const st = {
  lang, uiLocale, hs: !!hs, lp, profilesTable: lD, guardaTable: gD, vehLang: pickV(sc.vehLang || lp.br), bN, t, shelf,
  resumeItem, doneSet, langOptions: lg.length ? lg : [[lang, lang]], screen: enc0 ? "reader" : (ss?.screen || "shelf"),
  activeEncounter: enc0, printBook: ss?.printBook || enc0?.book || fb, printOpen: !!ss?.printOpen,
  optsOpen: !!ss?.optsOpen, activeTip: ss?.activeTip || 0, cfg, pdfLinks: [], onOpenBible: !!onOpenBible,
 };
 const sC = () => ls("cfg", { ...cfg, vehLang: st.vehLang });
 const vL = () => pickV(st.vehLang || lp.br);
 const cX = () => {
  st.pdfLinks.forEach((p) => p?.url?.startsWith("blob:") && URL?.revokeObjectURL?.(p.url)); st.pdfLinks = []; st.wasmStatus = "";
 };
 const lB = async (bk, batch = false, extra = []) => {
  const need = [...new Set([bk, ...extra].filter((b) => b && !(`${lang}:${b}` in cM)))];
  if (batch && dL.loadEvangeliosManualBooksBatched && need.length) {
   const mr = await q(dL.loadEvangeliosManualBooksBatched(lang, need, 3));
   for (const b of need) {
    const ch = (mr?.get?.(b) || mr?.[b])?.data?.chapters;
    if (ch) cM[`${lang}:${b}`] = ch;
   }
  }
  const v = vL(), [mC, vC] = await Promise.all([lC(lang, bk), cfg.diglossic && v !== lang ? lC(v, bk) : null]);
  const bkAll = bO(bk), ePor = iP(bk);
  const pres = mC ? new Set(bkAll.filter((x) => evs(x, mC).length > 0).map((x) => x.id)) : null;
  return { mC, vC, bkAll, ePor, pres };
 };
 const bL = (bk, l = lang) => resolveBookLabel(bk, l === lang ? st.bN : null, gD, l, lD, st.otDoc);
 const eB = (enc) => [...new Set([enc?.otRef, enc?.ntRef, enc?.synRef, enc?.locRef].map((r) => parseOsisRange(r)?.book).filter(Boolean))];
 const eO = async (enc, cL, anchor, raw = false) => {
  const v = vL(), fmtN = raw ? (n) => String(n) : F;
  await Promise.all(eB(enc).map((b) => lC(cL, b)));
  const otBk = cfg.diglossic && v !== cL ? parseOsisRange(enc?.otRef)?.book : null;
  if (otBk) await lC(v, otBk);
  const look = (l) => (r) => extractRangeVerseItems(r, cM[`${l}:${parseOsisRange(r)?.book}`]);
  return resolveEchoCascade4Level(enc, {
   lookupRangeText: look(cL), lookupVehicularRangeText: otBk ? look(v) : null,
   resolveEchoBookTitle: (r, bv) => formatOsisRangeLabel(r, (b) => bL(b, bv ? v : cL), bv ? v : cL, fmtN),
   guardaLocale: st.guarda, anchorText: anchor,
  });
 };
 const gR = (enc = "") => onRouteChange?.({ lang, encounterId: enc, weekId: "", push: true });
 const chL = (l, e) => (cX(), rootEl && (rootEl._evaStash = null), onChangeLang?.(l, e));
 const sE = (f) => f && ls("last", (st.resumeItem = { v: 2, lang, book: f.book, enc: f.id, pace: cfg.pace, fontPt: cfg.fontPt }));
 const oE = (id) => {
  const f = st.bookEncounters?.find((x) => x.id === id) || all.find((x) => x.id === id);
  if (f) { st.activeEncounter = f; st.printBook = f.book; st.screen = "reader"; st.shareNote = ""; sE(f); gR(f.id); }
 };
 const EK = ["nav", "action", "set", "set-book", "chip", "open-enc", "control", "filter"];
 const resG = (s = "") => resolveGuardaForLocale(gD, lang, uiLocale, lD, s, st.vehLang);
 let pQ = 0;
 async function paint() {
  const seq = ++pQ, stale = () => seq !== pQ || ac.signal.aborted;
  if (st.printOpen && !st.renderPrintSheet) {
   st.renderPrintSheet = (await import("./evangelios.js")).renderEvangeliosPrintSheetHtml;
  }
  if (stale()) return;
  if (st.screen === "reader" && st.activeEncounter) {
   await lO();
   if (stale()) return;
   const e = st.activeEncounter, { mC, vC, ePor, pres } = await lB(e.book);
   if (stale()) return;
   const sl = filterEncountersByPace(bO(e.book), ePor ? "2y" : cfg.pace, { isPortion: ePor, presentIds: ePor ? pres : null });
   const m0 = sl.find((x) => x.id === e.id || x.mergedIds?.includes(e.id)) || sl[0] || e;
   st.activeEncounter = m0;
   st.verses = evs(m0, mC);
   st.vehVerses = vC ? evs(m0, vC) : [];
   st.offlineMissing = !mC;
   st.diglossicFallback = !!(mC && cfg.diglossic && vL() !== lang && (!vC || !st.vehVerses.length));
   st.guarda = resG(st.verses.slice(0, 4).map((v) => v.text || "").join(" "));
   st.echo = await eO(m0, lang, st.verses.find((x) => x.isAnchor)?.text || "");
   if (stale()) return;
   const idx = sl.findIndex((x) => x.id === m0.id);
   st.bookEncounters = sl;
   st.prevId = sl[idx - 1]?.id || "";
   st.nextId = sl[idx + 1]?.id || "";
  } else st.guarda = resG();
  if (st.printOpen) {
   st.route = resolveHybridPdfRoute({
    lang, bookCode: st.printBook || fb, archiveIndex: ax, online: nav?.onLine !== false, ...cfg,
   });
  }
  if (rootEl) rootEl._evaStash = {
   ...cfg, lang, screen: st.screen, enc: st.activeEncounter?.id || "", printBook: st.printBook, printOpen: st.printOpen,
   optsOpen: st.optsOpen, activeTip: st.activeTip, vehLang: st.vehLang,
  };
  const fEl = doc?.activeElement, fk = EK.find((k) => fEl?.getAttribute?.(`data-eva-${k}`)), fv = fk && fEl.getAttribute(`data-eva-${fk}`);
  const wasIn = !!(fv && (!rootEl.contains || rootEl.contains(fEl)));
  rootEl.innerHTML = (st.screen === "reader" ? renderEvangeliosReaderHtml : renderEvangeliosShelfHtml)(st);
  if (wasIn) (qs(`[data-eva-${fk}="${fv}"]`)
   || qs(st.screen === "reader" ? '[data-eva-control="encounter"]' : `[data-eva-book="${st.activeEncounter?.book}"]`)
   || selL())?.focus?.();
 }
 const selL = () => qs('[data-eva-control="lang"]');
 const sT = (idx) => {
  st.activeTip = idx;
  if (rootEl?._evaStash) rootEl._evaStash.activeTip = idx;
  for (let i = 0, c; i < 3; i += 1) if ((c = qs(`[data-eva-chip="${i}"]`))) {
   c.setAttribute?.("aria-checked", `${i === idx}`);
   c.setAttribute?.("tabindex", `${i === idx ? 0 : -1}`);
  }
 };
 rootEl._evaAc?.abort?.();
 const ac = new AbortController(), on = (t, ev, fn) => t.addEventListener(ev, fn, { signal: ac.signal });
 rootEl._evaAc = ac;
 on(rootEl, "input", (ev) => {
  if (ev.target?.dataset?.evaFilter !== "lang") return;
  const raw = String(ev.target.value || ""), q = raw.trim().toLowerCase(), sel = selL();
  st.langFilter = raw; if (!sel) return;
  const hit = st.langOptions.filter(([c, n]) => !q || c.toLowerCase().includes(q) || n.toLowerCase().includes(q)), d0 = '<option value="" disabled selected>';
  st._fltHit = hit;
  const hd = !hit.length ? `${d0}${H(trEva(st, "noLangMatch", "— 0 —"))}</option>` : !hit.some(([c]) => c === st.lang) ? `${d0}—</option>` : "";
  sel.innerHTML = hd + hit.map(([c, n]) => `<option value="${H(c)}"${c === st.lang ? " selected" : ""}>${H(n)}</option>`).join("");
 });
 on(rootEl, "change", async (ev) => {
  const k = ev.target?.dataset?.evaControl, v = ev.target?.value;
  if (k === "lang") return v && chL(v);
  if (k === "vehLang" && v) { st.vehLang = pickV(v); cX(); sC(); }
  if (k === "encounter") oE(v);
  await paint();
 });
 on(doc?.addEventListener ? doc : rootEl, "keydown", async (ev) => {
  if (rootEl.isConnected === false || rootEl.hidden || rootEl.closest?.("[hidden]")) return;
  const el = ev.target, tg = el?.tagName, isR = el?.getAttribute?.("role") === "radio", lr = /^Arrow(Left|Right)$/.test(ev.key);
  if ((el?.nodeType === 1 && rootEl.contains && !rootEl.contains(el)) || doc?.querySelector?.("dialog[open]")) return;
  const fwd = (isR ? st.guarda?.textRtl : st.guarda?.rtl) ? ev.key === "ArrowLeft" : ev.key === "ArrowRight";
  if (ev.key === "Enter" && el?.dataset?.evaFilter === "lang" && st._fltHit?.length === 1) {
   const hL = st._fltHit[0][0];
   if (hL && hL !== st.lang) return ev.preventDefault?.(), chL(hL);
  }
  if (ev.altKey || ev.ctrlKey || ev.metaKey || st.screen !== "reader" || /^(INPUT|SELECT|TEXTAREA)$/.test(tg)) return;
  if (isR && (lr || /^Arrow(Up|Down)$/.test(ev.key))) {
   ev.preventDefault?.();
   sT(((st.activeTip || 0) + (ev.key === "ArrowDown" || (lr && fwd) ? 1 : 2)) % 3);
   qs(`[data-eva-chip="${st.activeTip}"]`)?.focus?.();
  } else if (!isR && lr && (fwd ? st.nextId : st.prevId)) {
   ev.preventDefault?.(); oE(fwd ? st.nextId : st.prevId); await paint();
  }
 });
 const cl = `${EK.slice(0, 6).map((k) => `[data-eva-${k}]`).join(",")},[data-eva-open-bible]`;
 on(rootEl, "click", async (ev) => {
  const d = (ev.target?.closest?.(cl) || ev.target)?.dataset, a = d?.evaAction, ae = st.activeEncounter;
  if (!d) return;
  let hd = true;
  if (d.evaResumeLang && d.evaResumeLang !== lang && onChangeLang) return chL(d.evaResumeLang, d.evaOpenEnc);
  if (d.evaOpenEnc) oE(d.evaOpenEnc);
  else if (d.evaSetBook) { st.printBook = d.evaSetBook; cX(); } else if (d.evaSet) {
   const [k, v] = d.evaSet.split(":"); cX();
   if (k === "pace") cfg.pace = v; else if (k === "fontPt") cfg.fontPt = +v >= 13 ? 13 : 11.5;
   else if (k === "binding") { cfg.booklet4n = v[0] === "4"; cfg.paper = v.endsWith("r") ? "letter" : "a4"; }
   else cfg[k] = v === "1";
   sC();
   if (k === "pace" || k === "fontPt") ae ? sE(ae) : last && ls("last", { ...last, pace: cfg.pace, fontPt: cfg.fontPt });
  } else if (a === "toggle-done" && ae) {
   const ids = ae.mergedIds?.length ? ae.mergedIds : [ae.id], allD = ids.every((id) => st.doneSet.has(id));
   for (const id of ids) st.doneSet[allD ? "delete" : "add"](id);
   d0[lang] = [...st.doneSet]; ls("done", d0);
  } else if (a === "share-enc" && ae) {
   const u = G.location?.href || `?work=evangelios&lang=${lang}&enc=${ae.id}`;
   try { st.shareNote = nav?.share ? (await nav.share({ url: u }), 1) : nav?.clipboard?.writeText ? (await nav.clipboard.writeText(u), 1) : 0; }
   catch { st.shareNote = 0; }
  } else if (a === "retry-load" && ae) {
   for (const b of [ae.book, ...eB(ae)]) for (const l of [lang, vL()]) delete cM[`${l}:${b}`];
  } else if (a === "back-shelf") { st.screen = "shelf"; st.activeEncounter = null; st.shareNote = ""; gR(""); }
  else if (a === "toggle-print") st.printOpen = !st.printOpen;
  else if (a === "toggle-opts") st.optsOpen = !st.optsOpen;
  else if (a?.startsWith("run-wasm") || a === "pin-offline") {
   return (await import("./evangelios.js")).runEvangeliosWasmExport({
    ...pC(), single: a.endsWith("single"), pin: a === "pin-offline",
   });
  } else if (d.evaOpenBible && onOpenBible) onOpenBible(d.evaOpenBible);
  else if (d.evaChip != null) { sT(+d.evaChip); hd = false; }
  else hd = false;
  if (hd) await paint();
 });
  const pC = () => ({ st, dw, echoBks: eB, fb, vL, bkOf: bO, bkLabel: bL, loadOt: lO, clearExport: cX, loadBk: lB, evs, echoOf: eO, paint });
  await paint();
  return {
   getState: () => st,
   getPrintContext: pC,
   paint,
   unmount: () => { cX(); ac.abort(); },
  };
}
