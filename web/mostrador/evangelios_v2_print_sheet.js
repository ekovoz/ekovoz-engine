import { escapeHtml as H } from "./bridge_and_chapter.js";
import * as C from "./evangelios_v2_boot.js";
import { formatLocalizedNumeralWeb as F } from "./i18n.js";
import { renderImpositionDuplexSvgDiagram as dupSvg } from "./print_imposition_and_duplex_svg.js";

const tr = (s, k, e, d = e) => C.trEva(s, k, e, d);
const btn = (cls, attr, lbl) => `<button type="button" class="e2b${cls ? ` ${cls}` : ""}" ${attr}>${lbl}</button>`;
const bkT = (st, bk) => C.resolveBookLabel(bk, st.bN, st.guardaTable || st.guarda, st.lang, st.profilesTable || st.lp, st.otDoc);
const rg = (st, e) => C.formatHumanRange("", e, st.lang, F);

export function estimatePrintPagesAndSheets({ totalVerses: tv = 900, booklet4n: b4 = false, fontPt: fp = 11.5,
 diglossic: dg = false, single = false } = {}) {
 const vpp = fp >= 13 ? (dg ? 6.5 : 13) : dg ? 8.5 : 17, c = Math.ceil;
 const raw = Math.max(single ? 2 : 4, c((+tv || (single ? 30 : 600)) / vpp) + (single ? 1 : 6));
 const ep = b4 ? Math.max(4, c(raw / 4) * 4) : raw + (raw % 2);
 return { estimatedPages: ep, estimatedSheets: b4 ? ep / 4 : c(ep / 2) };
}

export function compute4nSheetPairs(totalPages = 4, rtl = false) {
 const n = Math.max(4, Math.ceil((+totalPages || 4) / 4) * 4), out = [];
 for (let k = 1; k <= n / 4; k++) {
  const hi = n - 2 * (k - 1), lo = 2 * k - 1, hi2 = n - 2 * k + 1, lo2 = 2 * k;
  out.push({ sheet: k, front: rtl ? [lo, hi] : [hi, lo], back: rtl ? [hi2, lo2] : [lo2, hi2] });
 }
 return out;
}

export function renderEvangeliosPrintSheetHtml(st) {
 const t = (k, e0, d = e0) => H(tr(st, k, e0, d)), c = st.cfg || {}, paper = c.paper === "letter" ? "letter" : "a4";
 const pt = +c.fontPt >= 13 ? 13 : 11.5, bks = st.shelf?.books || [], e = st.activeEncounter;
 const cur = st.printBook || e?.book || bks[0]?.book || "MRK";
 const bI = bks.find((b) => b.book === cur), nf = (n) => F(n, st.lang);
 const inp = { totalVerses: bI?.totalVerses, booklet4n: c.booklet4n, fontPt: pt, diglossic: c.diglossic };
 const rec = st.advice || C.computeBookletPartsRecommendation(inp), estP = estimatePrintPagesAndSheets(inp);
 const fast = st.route?.mode === "fast-path", act = `${c.booklet4n ? "4n" : "book"}-${paper}`;
 const fmts = [
  ["book-a4", t("formatBookA4", "Continuous book A4", "Libro continuo A4")],
  ["book-letter", t("formatBookLetter", "Continuous book Letter", "Libro continuo Carta")],
  ["4n-a4", t("format4nA4", "Folded booklet A4", "Cuadernillo para doblar A4")],
  ["4n-letter", t("format4nLetter", "Folded booklet Letter", "Cuadernillo para doblar Carta")],
 ];
 const fmtRow = `<div class="e2t">${t("formatLabel", "Format", "Formato")}`
  + `<div class="e2pl" role="group" aria-label="${t("formatLabel", "Format", "Formato")}" data-eva-control="binding">`
  + `${fmts.map(([v, l]) => btn("", `data-eva-set="binding:${v}" aria-pressed="${v === act}"`, l)).join("")}</div></div>`;
 const bkS = bks.length ? `<div class="e2t">${t("bookLabel", "Gospel", "Evangelio")}`
  + `<div class="e2pl" role="group" aria-label="${t("bookLabel", "Gospel", "Evangelio")}" data-eva-control="book">`
  + `${bks.map((b) => btn("", `data-eva-set-book="${H(b.book)}" aria-pressed="${b.book === cur}"`, H(bkT(st, b.book)))).join("")}</div></div>` : "";
 const adv = c.booklet4n && rec.recommendLibro1N
  ? `<p class="e2t">${btn("", `data-eva-set="binding:book-${paper}"`, `${nf(rec.estimatedParts)}× — ${t("recommendLibro1N", "use Continuous book", "conviene Libro continuo")}`)}</p>` : "";
 const realP = (st.pdfLinks || []).reduce((s, p) => s + (+p.totalPages || 0), 0);
 const pgCnt = realP ? (c.booklet4n ? realP * 2 : realP) : estP.estimatedPages;
 const shCnt = realP ? Math.ceil(realP / 2) : estP.estimatedSheets;
 const pgU = t("pagesUnit", "pp.", "págs."), shU = t("sheetsUnit", "sheets", "hojas");
 const pLbl = paper === "letter" ? tr(st, "formatBookLetter", "Letter", "Carta").replace(/^(?:1\.\.N|Continuous book|Libro continuo)\s*/i, "") : "A4";
 const vCd = st.vehLang || "es", vNm = st.langOptions?.find(([k]) => k === vCd)?.[1] || vCd;
 const dgLbl = c.diglossic ? ` · ${tr(st, "diglossicLabel", "Diglossic", "Diglósico")} (${vNm})` : "";
 const rcpt = `<aside class="e2bx ev2-receipt e2t">${H(bkT(st, cur))} (${nf(bI?.encounterCount || 18)}) · `
  + `${c.booklet4n ? "4N" : "1..N"} ${H(pLbl)} · ${nf(pt)} pt${H(dgLbl)} · `
  + `${realP ? "" : "~"}${nf(pgCnt)} ${pgU} · ${realP ? "" : "~"}${nf(shCnt)} ${shU}</aside>`;
 const isRtl = Boolean(st.guarda?.rtl);
 const svgLabels = {
  sideA: tr(st, "svgSideA", "Side A (Front)", "Cara A (Frente)"),
  sideB: tr(st, "svgSideB", "Side B (Back)", "Cara B (Reverso)"),
  flipShort: tr(st, "svgFlipShort", "Flip short edge", "Volteo por borde corto"),
  flipLong: tr(st, "svgFlipLong", "Flip long edge", "Volteo por borde largo"),
  singleSide: tr(st, "svgSingleSide", "Single side only", "Solo 1 cara"),
  foldHalf: tr(st, "svgFoldHalf", "Fold in half", "Doblar por la mitad"),
  dirLtr: tr(st, "svgDirLtr", "Left-to-right", "Lectura izq. a der."),
  dirRtl: tr(st, "svgDirRtl", "Right-to-left", "Lectura der. a izq."),
  coverFront: tr(st, "svgCoverFront", "Front", "Portada"),
  coverBack: tr(st, "svgCoverBack", "Back", "Contraportada"),
  inside: tr(st, "svgInside", "Inside", "Interior"),
  blank: tr(st, "svgBlank", "[blank]", "[en blanco]"),
  orientLandscape: tr(st, "svgOrientLandscape", "Landscape", "Horizontal"),
  duplexDouble: tr(st, "svgDuplexDouble", "Double-sided", "Doble cara"),
  scaleActual: tr(st, "svgScaleActual", "100% actual size", "100% tamaño real"),
  paperLetter: pLbl,
 };
 const dup = c.booklet4n ? dupSvg({ uiLocale: st.uiLocale, dir: isRtl ? "rtl" : "ltr", paperFormat: paper,
  orientation: "landscape", totalPages: pgCnt, simpleCaption: true, labels: svgLabels, nf }) : "";
 const maxBookletPages = 64;
 const partsEst = Math.max(1, Number(rec.estimatedParts) || Math.ceil(pgCnt / maxBookletPages));
 const samplePages = pgCnt > maxBookletPages ? Math.max(4, Math.ceil((pgCnt / partsEst) / 4) * 4) : pgCnt;
 const pairs = c.booklet4n ? compute4nSheetPairs(samplePages, isRtl) : [];
 const bookletNote = partsEst > 1
  ? `<p class="e2t">${nf(1)}/${nf(partsEst)} · ${nf(samplePages)}/${nf(pgCnt)} ${pgU} (${nf(shCnt)} ${shU})</p>` : "";
 const tbl = pairs.length ? `<details class="e2t"><summary>${t("impositionTableTitle", "Folded booklet sheets", "Pliegos para doblar")} `
  + `(${nf(pairs.length)}/${nf(shCnt)})</summary>${bookletNote}<table class="e2t"><thead><tr><th>#</th>`
  + `<th>${H(svgLabels.sideA)}</th><th>${H(svgLabels.sideB)}</th></tr></thead><tbody>${pairs.map((r) => `<tr><td>${nf(r.sheet)}</td><td>`
  + `${nf(r.front[0])}|${nf(r.front[1])}</td><td>${nf(r.back[0])}|${nf(r.back[1])}</td></tr>`).join("")}</tbody></table></details>` : "";
 const cta = fast
  ? `<a class="e2b e2p" href="${H(st.route.url)}" target="_blank" rel="noopener">${t("readyPdfBtn", "Ready PDF", "PDF · 1 clic")}</a>`
  : btn("e2p", 'data-eva-action="run-wasm-pdf"', t("compileLocalBtn", "Compile locally", "Compilar local"));
 const sEnc = e && e.book === cur ? rg(st, e) : "";
 const sEst = sEnc ? estimatePrintPagesAndSheets({
  totalVerses: e.verseCount || 30, fontPt: pt, diglossic: c.diglossic, single: true,
 }) : null;
 const singleBtn = sEnc ? btn("", 'data-eva-action="run-wasm-single"',
  `${t("singleEncBtn", "This encounter", "Solo este encuentro")} (${H(sEnc)} · ~${nf(sEst.estimatedPages)} ${pgU})`) : "";
 const vLbl = t("viewPdfBtn", "View PDF", "Ver PDF");
 const links = (st.pdfLinks || []).map((p) => `<a class="e2b" href="${H(p.url)}" download="${H(p.name)}">${H(p.label)}`
  + `${p.totalPages ? ` (${nf(p.totalPages)} ${pgU})` : ""}</a>`
  + `<a class="e2b" href="${H(p.url)}" target="_blank" rel="noopener">${vLbl}</a>`).join("");
 const pinBtn = btn("", 'data-eva-action="pin-offline"', `${t("saveOfflineBtn", "Save offline", "Guardar offline")}${st.pinStatus ? ` ${H(st.pinStatus)}` : ""}`);
 const studyBtn = c.booklet4n ? btn("", `data-eva-set="studyNotes:${c.studyNotes ? 0 : 1}" aria-pressed="${!!c.studyNotes}"`,
  t("studyNotes4nBtn", "Back notes", "Notas atrás")) : "";
 const mirrorLinks = (st.mirrorZipUrls || []).slice(0, 2)
  .map((m) => `<a class="e2b" href="${H(m.url)}" target="_blank" rel="noopener">${H(m.label || "ZIP")}</a>`).join("");
 return `<div id="evaV2PrintSheet" class="e2bx">${bkS}${fmtRow}${studyBtn}${adv}${rcpt}${dup}${tbl}`
  + `<div class="e2h">${cta}${singleBtn}${pinBtn}${links}${mirrorLinks}${st.wasmStatus ? `<span class="e2t">${H(st.wasmStatus)}</span>` : ""}</div></div>`;
}
