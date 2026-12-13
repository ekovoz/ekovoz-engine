import { escapeHtml as H } from "./bridge_and_chapter.js";
import * as C from "./evangelios_v2_core.js";
import { formatLocalizedNumeralWeb as F } from "./i18n.js";

const DROP = /^(Latn|Cyrl|Grek)$/, RTL = /^(Arab|Aran|Hebr|Syrc|Thaa|Nkoo)$/, UI_RTL = /^(ar|he|ur|fa|ps|sd|ug|yi|ku)/i;
const SEA = /^(Mymr|Deva|Beng|Guru|Gujr|Orya|Taml|Telu|Knda|Mlym|Sinh|Thai|Laoo|Khmr|Tibt)$/, OPEN = /^[“«¡¿—"'‘]/;

 const tr = C.trEva, vn = (n) => `<sup class="verse-num">${H(n)}</sup>`;
const btn = (c, a, l) => `<button type="button" class="e2b${c ? ` ${c}` : ""}" ${a}>${l}</button>`;
const act = (a, l, c = "", ex = "") => btn(c, `data-eva-action="${a}"${ex}`, l);
const ico = (id, sz) => `<svg width="${sz}" height="${sz}" aria-hidden="true"><use href="#${H(id)}"/></svg>`;
const myWbr = (s, x) => (s === "Mymr" ? x.replace(/([^\s\u1039\u103A])(?=[\u1000-\u102A](?![\u1039\u103A]))/g, "$1<wbr>") : x);
const bkT = (st, bk, l = st.lang) => C.resolveBookLabel(
  bk, l === st.lang ? st.bN : null, st.guardaTable || st.guarda, l, st.profilesTable || st.lp, st.otDoc,
);
const lNm = (st, c) => st.langOptions?.find(([k]) => k === c)?.[1] || c;
const rngL = (st, e, pre = "") => C.formatHumanRange(pre, e, st.lang, F);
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
   `<span class="e2h">${ico(C.EVA_BOOK_EMBLEMS[b.book] || "ico-book", 20)}`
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
   + `<div class="e2h">${act("retry-load", t("retryBtn", "↻"), "e2p")}${act("back-shelf", bbk)}</div></aside>`;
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
