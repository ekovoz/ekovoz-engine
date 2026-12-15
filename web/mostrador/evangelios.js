import * as C from "./evangelios_v2_boot.js";
import { parseInitialRouteAndLocale as parseRouteCore, FELICES_PLATE_TO_BIBLE_COORDINATE, resolveWorkSurfaceContract } from "./boot.js";
import { escapeHtml as H, svgIcon } from "./bridge_and_chapter.js";
import { mountEvangeliosV2Stage } from "./evangelios_v2_core.js";
import { formatLocalizedNumeralWeb as F } from "./i18n.js";
import { parseBiblicalCoordinateReference, ROSETTA_66_BOOKS } from "./orthography_wfst.js";
import { renderImpositionDuplexSvgDiagram as dupSvg } from "./print_guide_and_imposition.js";
import { WORK_REGISTRY } from "./state_store.js";
import { projectUnifiedHeaderActions } from "./surface_compositor.js";

// --- [sister_works_controller.js] ---
// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D8-R37 (8A) | sister_works_controller.js]
// web/mostrador/sister_works_controller.js — Controlador de Obras Hermanas (Los Felices + Evangelios V2)
// ============================================================================

/**
 * Sincroniza la visibilidad Harel XOR entre las 3 obras hermanas (`biblia`, `felices`, `evangelios`) (`D8-R37`).
 */
export function syncSisterWorksTabsDom(cleanWork = "biblia", getElFn) {
  if (typeof getElFn !== "function") return cleanWork;
  const contract = resolveWorkSurfaceContract(cleanWork);
  const workEntry = WORK_REGISTRY[contract.workId] || WORK_REGISTRY.biblia;
  const evaSec = getElFn("evangeliosSovereignSection");
  const drawersHost = getElFn("sovereignGlobalDrawersHost");

  projectUnifiedHeaderActions({ activeWork: workEntry.workId }, globalThis.document || null, getElFn);

  const isEv = workEntry.workId === "evangelios";
  for (const ctrlId of ["btnFontSerif", "btnFontSans", "btnScaleDown", "btnScaleUp", "toggleRollMode"]) {
    const ctrlEl = getElFn(ctrlId);
    if (ctrlEl) ctrlEl.hidden = false;
  }
  if (!isEv && typeof evaSec?._evaUnmount === "function") {
    evaSec._evaUnmount();
  }
  const hasDrawerAdapter = Array.isArray(contract.availableDoors) && contract.availableDoors.length > 0;
  const showGlobalDrawers =
    hasDrawerAdapter || Boolean(drawersHost?.getAttribute?.("data-inspector-open") === "true");
  if (drawersHost) {
    drawersHost.hidden = !showGlobalDrawers;
    drawersHost.setAttribute?.("data-active-work", showGlobalDrawers ? "true" : "false");
  }
  return workEntry.workId;
}

/**
 * Enlaza la cinta de perícopas de Biblia, tarjeta socrática de Los Felices e isla Evangelios V2.
 */
export function bindSisterWorksStageEvents(ctx = {}) {
  const {
    state,
    dataLayer,
    targetDoc,
    getEl,
    navigate,
    selectVerse,
    switchWork,
    hydrateBookAndChapterSelectors,
    syncActiveCorpusLabelDom,
    syncUrlFromState,
    t,
  } = ctx;

  const pericopesRibbon = getEl("bibleChapterPericopesRibbon", targetDoc);
  if (pericopesRibbon && typeof pericopesRibbon.addEventListener === "function") {
    pericopesRibbon.addEventListener("click", async (e) => {
      const synBtn = e?.target?.closest
        ? e.target.closest("[data-synoptic-jump]")
        : e?.target?.getAttribute?.("data-synoptic-jump")
          ? e.target
          : null;
      const synRef = synBtn?.getAttribute?.("data-synoptic-jump");
      if (synRef) {
        const parsedSyn = parseBiblicalCoordinateReference(synRef);
        if (parsedSyn && parsedSyn.bookCode) {
          await navigate(
            {
              book: parsedSyn.bookCode,
              chapter: parsedSyn.chapter || 1,
              verse: parsedSyn.verse || 1,
            },
            targetDoc,
          );
          hydrateBookAndChapterSelectors(targetDoc);
        }
        return;
      }
      const vBtn = e?.target?.closest
        ? e.target.closest("[data-pericope-verse]")
        : e?.target?.getAttribute?.("data-pericope-verse")
          ? e.target
          : null;
      const vNum = Number(vBtn?.getAttribute?.("data-pericope-verse"));
      if (Number.isFinite(vNum) && vNum >= 1) {
        await selectVerse(vNum, targetDoc);
      }
    });
  }

  let activeEvangeliosWorker = null;
  let activeEvangeliosReject = null;
  const dispatchEvangeliosWorker = async (job = {}, onProgress = null) => {
    if (typeof globalThis.Worker === "function" && typeof globalThis.window !== "undefined") {
      return new Promise((resolve, reject) => {
        const worker = new globalThis.Worker(new URL("./tanda_print_worker.js", import.meta.url), { type: "module" });
        activeEvangeliosWorker = worker;
        let settled = false;
        const done = (fn, val) => {
          if (settled) return;
          settled = true;
          if (activeEvangeliosWorker === worker) {
            activeEvangeliosWorker = null;
            activeEvangeliosReject = null;
          }
          try { worker.terminate(); } catch { /* Non-fatal */ }
          fn(val);
        };
        activeEvangeliosReject = (err) => done(reject, err);
        const jobId = `eva2-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
        worker.addEventListener("message", (ev) => {
          const d = ev?.data;
          if (d?.type === "evangelios-v2-progress") onProgress?.(d);
          else if (d?.type === "evangelios-v2-complete" || d?.type === "evangelios-v2-offline-notice") done(resolve, d);
          else if (d?.type === "tanda-error") done(reject, new Error(d.error || "Worker error"));
        });
        worker.addEventListener("error", (err) => done(reject, err?.error || new Error(err?.message || "Worker error")));
        worker.postMessage({ ...job, jobId });
      });
    }
    const workerMod = await import("./tanda_print_worker.js");
    return workerMod.runEvangeliosV2WorkerJob(job, onProgress);
  };

  const hydrateEvangeliosSection = async (_quarterFilter = "", weekOrEnc = state.evangeliosEncounterId || state.evangeliosWeekId || "") => {
    const evSec = getEl("evangeliosSovereignSection", targetDoc);
    if (!evSec) return null;
    if (typeof evSec._evaUnmount === "function") evSec._evaUnmount();
    const hostEl = getEl("evangeliosV2Host", targetDoc) || evSec;
    const activeEvLang = String(state.lang || state.evangeliosLang || "es").trim() || "es";
    state.evangeliosLang = activeEvLang;

    const initialWeekExplicit = String(
      weekOrEnc && weekOrEnc !== "work"
        ? weekOrEnc
        : state.evangeliosWeekId && state.evangeliosWeekId !== "work"
          ? state.evangeliosWeekId
          : "",
    );
    const resolvedCatalog = (state.offlinePacksCatalog?.packs ? state.offlinePacksCatalog : null)
      || dataLayer.getHydratedOfflinePacksCatalog?.()
      || (state.catalog?.packs ? state.catalog : null);
    const [{ mountEvangeliosV2Stage }, { renderEvangeliosPrintSheetHtml }] = await Promise.all([
      import("./evangelios_v2_boot.js"),
      import("./evangelios.js"),
    ]);
    state.renderEvangeliosPrintSheetHtml = renderEvangeliosPrintSheetHtml;
    const mounted = await mountEvangeliosV2Stage({
      rootEl: hostEl,
      doc: targetDoc,
      dataLayer,
      dispatchWorker: dispatchEvangeliosWorker,
      lang: activeEvLang,
      uiLocale: state.uiLocale || "es",
      hostedShell: true,
      fontPt: Number(state.fontSizePt) >= 13 ? 13 : 11.5,
      initialEncounterId: state.evangeliosEncounterId || (/^(mrk|mat|luk|jhn)-/i.test(initialWeekExplicit) ? initialWeekExplicit : ""),
      initialWeek: initialWeekExplicit,
      catalog: resolvedCatalog,
      t: typeof t === "function" ? t : null,
      onRouteChange: ({ lang: rLang, encounterId = "", weekId = "", startRef = "", push = true } = {}) => {
        if (rLang) {
          state.lang = String(rLang);
          state.evangeliosLang = String(rLang);
        }
        state.evangeliosEncounterId = String(encounterId || "");
        state.evangeliosWeekId = String(weekId || "");
        if (startRef) {
          const parsedStart = parseBiblicalCoordinateReference(startRef);
          if (parsedStart?.bookCode) {
            state.book = parsedStart.bookCode;
            state.chapter = parsedStart.chapter || 1;
            state.verse = parsedStart.verse || 1;
          }
        }
        syncUrlFromState?.(targetDoc, { push: Boolean(push) });
      },
      onChangeLang: async (newLang, targetEnc = "") => {
        const nextL = String(newLang || "").trim();
        if (!nextL || (nextL === state.lang && !targetEnc)) return;
        state.lang = nextL;
        state.evangeliosLang = nextL;
        state.evangeliosEncounterId = String(targetEnc || "");
        state.evangeliosWeekId = "";
        const sel = getEl("bibleSelectLang", targetDoc);
        if (sel) sel.value = nextL;
        syncActiveCorpusLabelDom?.(targetDoc);
        syncUrlFromState?.(targetDoc, { push: true });
        await hydrateEvangeliosSection("", state.evangeliosEncounterId);
      },
      onOpenBible: async (refStr) => {
        const parsed = parseBiblicalCoordinateReference(refStr);
        if (parsed?.bookCode) {
          await switchWork("biblia", targetDoc);
          await navigate(
            { book: parsed.bookCode, chapter: parsed.chapter || 1, verse: parsed.verse || 1 },
            targetDoc,
          );
          hydrateBookAndChapterSelectors(targetDoc);
        }
      },
    });
    state.dispatchEvangeliosWorker = dispatchEvangeliosWorker;
    state.evangeliosStageSession = {
      hostedShell: true,
      lang: activeEvLang,
      getState: () => mounted?.getState?.() || null,
      getPrintContext: () => mounted?.getPrintContext?.() || null,
      paint: () => mounted?.paint?.(),
      dispatchWorker: dispatchEvangeliosWorker,
    };
    evSec._evaUnmount = () => {
      const pendingReject = activeEvangeliosReject;
      activeEvangeliosReject = null;
      if (activeEvangeliosWorker) {
        try { activeEvangeliosWorker.terminate(); } catch { /* Non-fatal */ }
        activeEvangeliosWorker = null;
      }
      pendingReject?.(new Error("ABORTED"));
      mounted?.unmount?.();
      if (state.evangeliosStageSession?.getState === mounted?.getState) {
        state.evangeliosStageSession = null;
      }
      evSec._evaUnmount = null;
    };
    return mounted;
  };

  state.hydrateEvangeliosSection = hydrateEvangeliosSection;
  return hydrateEvangeliosSection;
}

// --- [evangelios_v2_route_tiny.js] ---
export const resolveEvangeliosRehydrateTarget = (s = {}) => {
  const w = String(s.evangeliosWeekId || "").trim();
  return [
    String(s.evangeliosQuarter || "").trim() || "T1",
    String(s.evangeliosEncounterId || "").trim() || (w !== "work" ? w : ""),
  ];
};

// --- [evangelios_v2_print_sheet.js] ---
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
  ? `<p class="e2t">${btn("", `data-eva-set="binding:book-${paper}"`,
    `${nf(rec.estimatedParts)}× — ${t("recommendLibro1N", "use Continuous book", "conviene Libro continuo")}`)}</p>`
  : "";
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
 const pinBtn = btn("", 'data-eva-action="pin-offline"',
  `${t("saveOfflineBtn", "Save offline", "Guardar offline")}${st.pinStatus ? ` ${H(st.pinStatus)}` : ""}`);
 const studyBtn = c.booklet4n ? btn("", `data-eva-set="studyNotes:${c.studyNotes ? 0 : 1}" aria-pressed="${!!c.studyNotes}"`,
  t("studyNotes4nBtn", "Back notes", "Notas atrás")) : "";
 const mirrorLinks = (st.mirrorZipUrls || []).slice(0, 2)
  .map((m) => `<a class="e2b" href="${H(m.url)}" target="_blank" rel="noopener">${H(m.label || "ZIP")}</a>`).join("");
 return `<div id="evaV2PrintSheet" class="e2bx">${bkS}${fmtRow}${studyBtn}${adv}${rcpt}${dup}${tbl}`
  + `<div class="e2h">${cta}${singleBtn}${pinBtn}${links}${mirrorLinks}${st.wasmStatus ? `<span class="e2t">${H(st.wasmStatus)}</span>` : ""}</div></div>`;
}

// --- [evangelios_v2_wasm_export.js] ---
let wasmBusy = false;

export async function runEvangeliosWasmExport(x) {
 const { st, dw, single, vL, curBk, bkOf, bkLabel, loadOt, clearExport, loadBk, evs, echoOf, paint } = x;
 if (x.pin) {
  const pBk = st.printBook || st.activeEncounter?.book || x.fb || "MRK";
  await loadBk(pBk, true, [...new Set(bkOf(pBk).flatMap(x.echoBks))]);
  st.pinStatus = "✓";
  return paint();
 }
 const lang = x.lang || st.lang, m = (k, e, d = e, n = "") => C.trEva(st, k, e, d).replace("{n}", n);
 if (!dw) { st.wasmStatus = m("noWorker", "No worker"); return paint(); }
 if (wasmBusy) return;
 wasmBusy = true;
 try {
  await loadOt(); clearExport();
  const act = st.activeEncounter, bk = single && act ? act.book : curBk ? curBk() : st.printBook || st.shelf?.books?.[0]?.book || "MRK";
  const v = vL(), bkAll = bkOf(bk), c = st.cfg || {};
  const srcSlots = single && act ? (act.mergedSources?.length ? act.mergedSources : [act]) : bkAll;
  const eBks = [...new Set(srcSlots.flatMap((y) => [y.otRef, y.ntRef, y.synRef, y.locRef].map((r) => C.parseOsisRange(r)?.book).filter(Boolean)))];
  const { mC: chs, vC, ePor, pres } = await loadBk(bk, true, eBks), pSet = pres || new Set();
  const subMap = new Map(C.assignChronologicalPairSubs(bkAll).map((e) => [e.id, e.pairSub]));
  const slots = single && act ? srcSlots : C.filterEncountersByPace(bkAll, "2y", { isPortion: ePor, presentIds: pSet });
  const pack = async (cm, l) => (await Promise.all(slots.map(async (ec) => {
   const vs = evs(ec, cm);
   if (!vs.length) return null;
   const o = await echoOf(ec, l, vs.find((y) => y.isAnchor)?.text || "", true);
   const pairSub = Number(ec.pairSub) === 2 || subMap.get(ec.id) === 2 ? 2 : 1;
   return { ...ec, pairSub, rangeLabel: C.formatHumanRange("", ec), echoLabel: o.label, echoText: o.text, verses: vs };
  }))).filter(Boolean);
  const packedEncs = await pack(chs, lang);
  if (!packedEncs.length) {
   st.wasmStatus = m("offlineBookNotice", "Offline data unavailable for this passage.");
   return paint();
  }
  st.wasmStatus = "..."; await paint();
  const presVerses = packedEncs.reduce((s, e) => s + (e.verses?.length || 0), 0);
  const canonVerses = slots.reduce((s, e) => s + (Number(e.verseCount) || 1), 0);
  const pcEntry = st.profilesTable?.pc?.[lang]?.[bk];
  const pct = pcEntry ? pcEntry[0] : (canonVerses ? Math.min(100, Math.round((presVerses * 100) / canonVerses)) : 100);
  const g = st.guarda, por = ePor || pct < 85;
  const rng = slots[0] ? C.formatHumanRange("", { start: slots[0].start, end: slots.at(-1).end }) : "";
  const res = await dw({
   type: "RENDER_EVANGELIOS_V2", langCode: lang, vehicularLangCode: v, bookCode: bk, bookTitle: bkLabel(bk, lang),
   rangeSubtitle: rng, isPortion: por, portionLabel: por ? `${pct}% · ${pSet.size || packedEncs.length}/${bkAll.length}` : "", script: g.sc,
   marksMode: st.lp?.marks, editionId: c.diglossic ? 18 : 17, booklet4n: !single && c.booklet4n, letter: c.paper === "letter",
   largePrint13pt: c.fontPt >= 13, studyLayerV21: Boolean(!single && c.booklet4n && c.studyNotes),
   guarda: { marks: g.marks, retell: g.r, shine: g.sh, question: g.q, step: g.st, isRtl: g.rtl, textIsRtl: g.textRtl },
   encounters: packedEncs, vehicularEncounters: vC ? await pack(vC, v) : undefined,
  }, (p) => { if (p?.totalParts) { st.wasmStatus = `${p.partIndex}/${p.totalParts}`; paint(); } });
  if (res?.type === "evangelios-v2-offline-notice") {
   st.wasmStatus = m("offlineFontNotice", "Connect once to download the font ({script}).")
    .replace("{script}", res.detectedScript || g.sc || "Latn");
   return paint();
  }
  const ps = res?.type === "evangelios-v2-complete" && Array.isArray(res.parts) ? res.parts : res?.pdfBytes ? [res] : [];
  if (!ps.length) throw res?.error || m("wasmError", "PDF error");
  st.pdfLinks = ps.map((p, i) => ({
   url: URL.createObjectURL(new Blob([p.pdfBytes], { type: "application/pdf" })),
   name: `${lang}_${bk.toLowerCase()}${single ? `_${act.id || "e"}` : `_p${i + 1}`}.pdf`,
   label: ps.length > 1 ? `PDF ${i + 1}/${ps.length}` : "PDF", totalPages: +p.totalPages || 0,
  }));
  st.wasmStatus = m("pdfCount", "{n} PDF", "{n} PDF", ps.length);
 } catch (err) {
  if (err?.message !== "ABORTED") st.wasmStatus = String(err?.message || err || m("wasmError", "PDF error"));
 } finally { wasmBusy = false; }
 await paint();
}

// --- [evangelios.js] ---
// web/mostrador/evangelios.js — Perícopas Masoréticas (Petuhah פ / Setumah ס) y las 12 Dichas Soberanas (`D4-R+`, `D7-B+`, `D8-B+`).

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
  1: {
    book: "MAT", chapter: 5, verse: 1,
    title: "Dicha 1 · Jesús sube al Monte con sus Discípulos (Mt 5:1)",
    title_en: "Saying 1 · Jesus Goes Up the Mountain with His Disciples (Matt 5:1)",
  },
  2: { book: "MAT", chapter: 5, verse: 3, title: "Dicha 2 · Los Pobres en Espíritu", title_en: "Saying 2 · The Poor in Spirit" },
  3: { book: "MAT", chapter: 5, verse: 4, title: "Dicha 3 · Los que Lloran (Consuelo)", title_en: "Saying 3 · Those Who Mourn (Comfort)" },
  4: { book: "MAT", chapter: 5, verse: 5, title: "Dicha 4 · Los Mansos (Herencia de la Tierra)", title_en: "Saying 4 · The Meek (Inheriting the Earth)" },
  5: { book: "MAT", chapter: 5, verse: 6, title: "Dicha 5 · Hambre y Sed de Justicia", title_en: "Saying 5 · Hunger and Thirst for Righteousness" },
  6: { book: "MAT", chapter: 5, verse: 7, title: "Dicha 6 · Los Misericordiosos", title_en: "Saying 6 · The Merciful" },
  7: { book: "MAT", chapter: 5, verse: 8, title: "Dicha 7 · Los de Limpio Corazón (Verán a Dios)", title_en: "Saying 7 · The Pure in Heart (Shall See God)" },
  8: { book: "MAT", chapter: 5, verse: 9, title: "Dicha 8 · Los Pacificadores (Hijos de Dios)", title_en: "Saying 8 · The Peacemakers (Children of God)" },
  9: { book: "MAT", chapter: 5, verse: 10, title: "Dicha 9 · Perseguidos por Causa de la Justicia", title_en: "Saying 9 · Persecuted for Righteousness' Sake" },
  10: {
    book: "MAT", chapter: 5, verse: 11,
    title: "Dicha 10 · Insultados y perseguidos por causa de Jesús (Mt 5:11)",
    title_en: "Saying 10 · Insulted and Persecuted for Jesus' Sake (Matt 5:11)",
  },
  11: {
    book: "MAT", chapter: 5, verse: 12,
    title: "Dicha 11 · Alégrense y celebren (Mt 5:12 · Galardón en los Cielos)",
    title_en: "Saying 11 · Rejoice and Be Glad (Matt 5:12 · Reward in Heaven)",
  },
  12: {
    book: "REV", chapter: 22, verse: 14,
    title: "Dicha 12 · Los que Lavan sus Ropas (Árbol de la Vida)",
    title_en: "Saying 12 · Those Who Wash Their Robes (Tree of Life)",
  },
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
    `<span class="uls-badge felices-wonder-cite-badge" data-wonder-cite="${escapeHtml(citaStr)}">` +
    `${svgIcon("book", { size: 13 })} ${escapeHtml(readableCita)} (${escapeHtml(typeStr)})</span>` +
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

export { bindFelicesStageEvents, FELICES_PLATE_TO_BIBLE_COORDINATE, resolveDefaultCorpusLangForUi, serializeMostradorRouteQuery } from "./boot.js";
