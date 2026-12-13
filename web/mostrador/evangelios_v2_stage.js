import { escapeHtml as H } from "./bridge_and_chapter.js";
import * as C from "./evangelios_v2_core.js";
import { renderEvangeliosReaderHtml, renderEvangeliosShelfHtml } from "./evangelios_v2_render.js";
import { formatLocalizedNumeralWeb as F } from "./i18n.js";
export { renderEvangeliosReaderHtml, renderEvangeliosShelfHtml };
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
 const cS = C.sanitizeInlineSymbolsSvg(rS);
 if (cS && doc?.body && doc.createElement && !doc.getElementById?.("evaV2Symbols")) {
  doc.body.appendChild(Object.assign(doc.createElement("div"), { id: "evaV2Symbols", hidden: true, innerHTML: cS }));
 }
 const lp = C.resolveLangProfileV2(lang, lD), all = (plan?.encounters || []).map(C.expandPlanEncounter), cM = {};
 const lO = async () => (st.otDoc ??= await q(dL.loadEvangeliosV2OtTitles?.()));
 const lC = async (l, b, k = `${l}:${b}`) => {
  if (cM[k]?.length) return cM[k];
  const ch = (await q(dL.loadBookText?.(l, b)))?.data?.chapters;
  return ch?.length ? (cM[k] = ch) : null;
 };
 const pm = {}, ec = catalog?.packs || lCat?.packs || Object.values(catalog || {});
 for (const x of ec) if (x?.lang) pm[x.lang] = x;
 const lg = Object.keys(lD?.p || {})
  .filter((k) => C.resolveLangProfileV2(k, lD).av.length > 0).map((k) => [k, pm[k]?.autonym || pm[k]?.name || k]);
 const shelf = C.summarizeEvangeliosShelf(all, lp.av.length ? null : { productMode: "excluded", availableBooks: [] }, ax, lang, lD);
 const fB = (bk) => shelf.books.find((b) => b.book === bk), iP = (bk) => !!fB(bk)?.isPortion;
 const evs = (e, c) => C.resolveEncounterVersesTolerant(e, c).verses, bO = (bk) => all.filter((x) => x.book === bk);
 const wkN = +(iW?.match?.(/(\d{1,2})/)?.[1] || 0);
 const wkS = wkN ? C.filterEncountersByPace(all.filter((x) => fB(x.book)), "1y") : [];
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
 const bL = (bk, l = lang) => C.resolveBookLabel(bk, l === lang ? st.bN : null, gD, l, lD, st.otDoc);
 const eB = (enc) => [...new Set([enc?.otRef, enc?.ntRef, enc?.synRef, enc?.locRef].map((r) => C.parseOsisRange(r)?.book).filter(Boolean))];
 const eO = async (enc, cL, anchor, raw = false) => {
  const v = vL(), fmtN = raw ? (n) => String(n) : F;
  await Promise.all(eB(enc).map((b) => lC(cL, b)));
  const otBk = cfg.diglossic && v !== cL ? C.parseOsisRange(enc?.otRef)?.book : null;
  if (otBk) await lC(v, otBk);
  const look = (l) => (r) => C.extractRangeVerseItems(r, cM[`${l}:${C.parseOsisRange(r)?.book}`]);
  return C.resolveEchoCascade4Level(enc, {
   lookupRangeText: look(cL), lookupVehicularRangeText: otBk ? look(v) : null,
   resolveEchoBookTitle: (r, bv) => C.formatOsisRangeLabel(r, (b) => bL(b, bv ? v : cL), bv ? v : cL, fmtN),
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
 const resG = (s = "") => C.resolveGuardaForLocale(gD, lang, uiLocale, lD, s, st.vehLang);
 let pQ = 0;
 async function paint() {
  const seq = ++pQ, stale = () => seq !== pQ || ac.signal.aborted;
  if (st.printOpen && !st.renderPrintSheet) {
   st.renderPrintSheet = (await import("./evangelios_v2_print_sheet.js")).renderEvangeliosPrintSheetHtml;
  }
  if (stale()) return;
  if (st.screen === "reader" && st.activeEncounter) {
   await lO();
   if (stale()) return;
   const e = st.activeEncounter, { mC, vC, ePor, pres } = await lB(e.book);
   if (stale()) return;
   const sl = C.filterEncountersByPace(bO(e.book), ePor ? "2y" : cfg.pace, { isPortion: ePor, presentIds: ePor ? pres : null });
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
   st.route = C.resolveHybridPdfRoute({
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
  const hd = !hit.length ? `${d0}${H(C.trEva(st, "noLangMatch", "— 0 —"))}</option>` : !hit.some(([c]) => c === st.lang) ? `${d0}—</option>` : "";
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
   return (await import("./evangelios_v2_wasm_export.js")).runEvangeliosWasmExport({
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
