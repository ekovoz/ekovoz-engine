import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { runEvangeliosV2WorkerJob } from "../../web/mostrador/tanda_print_worker.js";
import { expandPlanEncounter, formatHumanRange } from "../../web/mostrador/evangelios_v2_core.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");
const FONT_PATH = path.join(REPO_ROOT, "assets/fonts/CharisSIL-Regular.ttf");
const WASM_PATH = path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm");

function buildRealEncounters(planDoc, count = 1) {
  return planDoc.encounters
    .filter((e) => e.b === "MRK")
    .slice(0, count)
    .map((raw) => {
      const e = expandPlanEncounter(raw);
      const verses = [];
      const pushRange = (ch, fromV, toV) => {
        for (let v = fromV; v <= toV; v += 1) {
          verses.push({
            chapter: ch,
            verse: v,
            isAnchor: `${e.book}.${ch}.${v}` === e.anchorRef,
            text: `Principio de las buenas noticias acerca de Jesucristo versiculo ${v} para caminar en obediencia fiel.`,
          });
        }
      };
      if (e.end.chapter > e.start.chapter) {
        pushRange(e.start.chapter, e.start.verse, e.start.verse + 5);
        pushRange(e.end.chapter, 1, e.end.verse);
      } else {
        pushRange(e.start.chapter, e.start.verse, e.end.verse);
      }
      return {
        ...e,
        rangeLabel: formatHumanRange("", e, "es").trim(),
        echoLabel: e.otRef || e.anchorRef || "ISA.40.3",
        echoText: "Voz que clama en el desierto: preparen el camino del Senor.",
        verses,
      };
    });
}

function extractFirstMediaBox(pdfBytes) {
  const txt = Buffer.from(pdfBytes).toString("latin1");
  const m = txt.match(/\/MediaBox\s*\[\s*0\s+0\s+([0-9.]+)\s+([0-9.]+)\s*\]/);
  assert.ok(m, "PDF must expose /MediaBox [0 0 W H]");
  return { w: Number(m[1]), h: Number(m[2]) };
}

test("SLICE_EV2C_13_real_wasm_worker_e2e_a4_letter_13pt_and_4n_booklet", async () => {
  const archIdx = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/archive_evangelios_v2.json"), "utf8"));
  assert.ok(archIdx?.languages?.es?.MRK?.archive_pdf_url, "archive_evangelios_v2.json must index es/MRK");

  const planDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"), "utf8"));
  const wasmBytes = new Uint8Array(fs.readFileSync(WASM_PATH));
  const fontBytes = new Uint8Array(fs.readFileSync(FONT_PATH));
  const mrkOne = buildRealEncounters(planDoc, 1);
  const mrkFour = buildRealEncounters(planDoc, 4);

  const basePayload = {
    type: "RENDER_EVANGELIOS_V2",
    wasmBytes,
    fontBytes,
    langCode: "es",
    bookCode: "MRK",
    bookTitle: "Marcos",
    script: "Latn",
    editionId: 17,
    guarda: { stepLabel: "Paso", retell: "Recontar", shine: "Brilla", question: "Pregunta", step: "Paso", isRtl: false },
  };

  const progressUpdates = [];
  const a4Res = await runEvangeliosV2WorkerJob(
    { ...basePayload, encounters: mrkOne, letter: false, largePrint13pt: false, booklet4n: false },
    (p) => progressUpdates.push(p),
  );
  assert.equal(a4Res.type, "evangelios-v2-complete");
  assert.equal(a4Res.parts.length, 1);
  assert.ok(progressUpdates.length >= 1 && progressUpdates[0].type === "evangelios-v2-progress");
  assert.ok(progressUpdates[0].partIndex >= 1 && progressUpdates[0].totalParts >= 1 && progressUpdates[0].bytes > 1000);
  const a4Pdf = a4Res.parts[0];
  assert.equal(Buffer.from(a4Pdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  assert.ok(a4Pdf.totalPages >= 2, `A4 mrk-01 expected >= 2 pages, got ${a4Pdf.totalPages}`);
  const a4Box = extractFirstMediaBox(a4Pdf.pdfBytes);
  assert.ok(Math.abs(a4Box.w - 595.28) < 2, `Expected A4 width ~595.28, got ${a4Box.w}`);

  const letterRes = await runEvangeliosV2WorkerJob({ ...basePayload, encounters: mrkOne, letter: true, largePrint13pt: false, booklet4n: false });
  const letterPdf = letterRes.parts[0];
  assert.equal(Buffer.from(letterPdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  const letterBox = extractFirstMediaBox(letterPdf.pdfBytes);
  assert.ok(Math.abs(letterBox.w - 612) < 2, `Expected Letter width ~612, got ${letterBox.w}`);
  assert.notEqual(Math.round(letterBox.w), Math.round(a4Box.w), "Letter MediaBox must differ from A4 MediaBox");

  const pt13Res = await runEvangeliosV2WorkerJob({ ...basePayload, encounters: mrkOne, letter: false, largePrint13pt: true, booklet4n: false });
  const pt13Pdf = pt13Res.parts[0];
  assert.equal(Buffer.from(pt13Pdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  assert.ok(pt13Pdf.totalPages >= a4Pdf.totalPages, `13pt (${pt13Pdf.totalPages}p) should be >= 11.5pt (${a4Pdf.totalPages}p)`);

  const n4Res = await runEvangeliosV2WorkerJob({ ...basePayload, encounters: mrkFour, letter: false, largePrint13pt: false, booklet4n: true });
  assert.ok(n4Res.parts.length >= 1);
  const n4Pdf = n4Res.parts[0];
  assert.equal(Buffer.from(n4Pdf.pdfBytes.slice(0, 5)).toString("latin1"), "%PDF-");
  assert.ok(n4Pdf.totalPages >= 2 && n4Pdf.totalPages % 2 === 0, `4N imposed PDF must have even front/back sheet count >= 2, got ${n4Pdf.totalPages}`);
  const n4Box = extractFirstMediaBox(n4Pdf.pdfBytes);
  assert.ok(n4Box.w > 800, `4N imposed sheet must be A4 landscape (~841.89 pt wide), got ${n4Box.w}`);
});

test("SLICE_EV2H_13_stage_bindings_switch_work_no_implicit_s01", async () => {
  for (const modName of ["stage_dom_bindings.js", "polyglot_picker_view.js", "chrome_static_i18n.js"]) {
    const src = fs.readFileSync(path.join(WEB_DIR, "mostrador", modName), "utf8");
    assert.equal(/\|\|\s*"s01"/.test(src), false, `${modName} must not fall back to implicit "s01"`);
    assert.match(src, /resolveEvangeliosRehydrateTarget/, `${modName} must use resolveEvangeliosRehydrateTarget`);
  }
});

test("SLICE_EV2I_04_worker_marksMode_and_elastic_12mib_retry", async () => {
  const { encodeEvangeliosV2TsvPayload } = await import("../../web/mostrador/tanda_print_worker.js");
  const tsv = new TextDecoder().decode(
    encodeEvangeliosV2TsvPayload({ langCode: "ckb", script: "Latn", marksMode: ["★", "؟", "←"] }, "Latn"),
  );
  assert.match(tsv, /GUARDA\t؟\t/, "encodeEvangeliosV2TsvPayload must honor req.marksMode when guarda.marks is absent");
  const workerSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador/tanda_print_worker.js"), "utf8");
  assert.match(workerSrc, /12 \* 1024 \* 1024/);
  assert.match(workerSrc, /WASM PDF truncated/);
  assert.equal(/if \(!written\) break;/.test(workerSrc), false, "Worker must not silently break on empty/overflow PDF");
});

test("SLICE_EV2I_15_boot_data_assets_under_15kb_gzip", async () => {
  const zlib = await import("node:zlib");
  const assets = [
    path.join(WEB_DIR, "data/evangelios/plan_evangelios_v2.json"),
    path.join(WEB_DIR, "data/evangelios/guarda_3_v2.json"),
    path.join(WEB_DIR, "data/evangelios/profiles_shelf_v2.json"),
    path.join(WEB_DIR, "data/evangelios/symbols_defs_v2.svg"),
  ];
  const gzBytes = zlib.gzipSync(Buffer.concat(assets.map((p) => fs.readFileSync(p))), { level: 9 }).length;
  assert.ok(gzBytes <= 15000, `Boot data gzip ${gzBytes} B > 15000 B`);
});

test("SLICE_EV2J_12_14_autonym_receipt_calibrated_single_portion_and_v21_boundary", async () => {
  const { renderEvangeliosPrintSheetHtml, estimatePrintPagesAndSheets } = await import("../../web/mostrador/evangelios_v2_print_sheet.js");
  const { renderEvangeliosReaderHtml } = await import("../../web/mostrador/evangelios_v2_render.js");
  const singleEst = estimatePrintPagesAndSheets({ totalVerses: 25, fontPt: 11.5, diglossic: false, single: true });
  assert.ok(singleEst.estimatedPages >= 2 && singleEst.estimatedPages <= 4, `Expected 2..4 single pages, got ${singleEst.estimatedPages}`);

  const html = renderEvangeliosPrintSheetHtml({
    lang: "es", uiLocale: "es", printBook: "MRK", vehLang: "ar",
    langOptions: [["es", "Español"], ["ar", "العربية"]],
    shelf: { productMode: "full_series", books: [{ book: "MRK", encounterCount: 18, totalVerses: 678 }] },
    activeEncounter: { id: "mrk-01", book: "MRK", startRef: "MRK.1.1", endRef: "MRK.1.20", verseCount: 20 },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: true, booklet4n: false, paper: "a4" },
  });
  assert.match(html, /Diglósico \(العربية\)/, "Diglossic receipt must display autonym instead of raw ISO code");

  const porReader = renderEvangeliosReaderHtml({
    lang: "nay", uiLocale: "es", guarda: { sc: "Latn", rtl: false },
    shelf: { productMode: "individual_manuals", books: [{ book: "JHN", encounterCount: 5, totalVerses: 150, isPortion: true }] },
    activeEncounter: { id: "jhn-03", book: "JHN", encounterInBook: 5, station: 1, annualWeek: 1, startRef: "JHN.3.1", endRef: "JHN.3.16" },
    bookEncounters: [{ id: "jhn-03", book: "JHN", encounterInBook: 5, startRef: "JHN.3.1", endRef: "JHN.3.16" }],
    verses: [{ chapter: 3, verse: 1, text: "Había", isAnchor: true }],
    echo: { level: 4, label: "JHN", text: "Había" },
    cfg: { pace: "1y", fontPt: 11.5, diglossic: false },
  });
  assert.match(porReader, /<option value="jhn-03" selected>5 · /, "Portion selector must use encounterInBook even if cfg.pace===1y");

  // [V2.1] Zero dark-matter guard across all 5 Evangelios V2 JS modules
  for (const mod of [
    "evangelios_v2_core.js", "evangelios_v2_render.js", "evangelios_v2_stage.js",
    "evangelios_v2_print_sheet.js", "evangelios_v2_wasm_export.js",
  ]) {
    const src = fs.readFileSync(path.join(WEB_DIR, "mostrador", mod), "utf8");
    assert.equal(/roots_|evangelios_g3/.test(src), false, `[V2.1] boundary violation in ${mod}`);
  }
});

test("SLICE_EV2KB_01_font_script_ssot_rust_manifest_worker_bijection", async () => {
  const { resolveFontFileForLangOrScript } = await import("../../web/mostrador/tanda_print_worker.js");
  const manifest = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "fonts_zst_manifest.json"), "utf8"));
  const rustSrc = fs.readFileSync(
    path.join(REPO_ROOT, "crates", "editorial-typeset", "src", "font_closure_zst.rs"),
    "utf8",
  );
  const blockMatch = rustSrc.match(/pub const CANONICAL_ISO15924_TO_ZST_FONTS[\s\S]*?\];/);
  assert.ok(blockMatch, "Missing CANONICAL_ISO15924_TO_ZST_FONTS in Rust");
  const rustEntries = [...blockMatch[0].matchAll(/\("([A-Za-z]+)",\s*&\["([^"]+\.ttf)\.zst"/g)];
  assert.equal(rustEntries.length, 31);
  assert.ok(manifest.script_fonts && Object.keys(manifest.script_fonts).length === 31);
  for (const [, sc, fontFile] of rustEntries) {
    assert.equal(manifest.script_fonts[sc], fontFile, `manifest.script_fonts[${sc}] drift`);
    assert.equal(resolveFontFileForLangOrScript("und", sc), fontFile, `worker font[${sc}] drift`);
  }
});

test("SLICE-HIG17B-04: evangeliosPlugin connects real renderEvangeliosPrintSheetHtml with STUDY_LAYER_V21 OFF and closes Aa", async () => {
  const { getWorkPlugin } = await import("../../web/mostrador/work_plugins.js");
  const eva = getWorkPlugin("evangelios");
  const hostEl = { id: "evangeliosHostedPrintSheetHost", innerHTML: "", hidden: true, setAttribute() {}, addEventListener() {} };
  const sheetEl = { id: "biblePrintEditionsSheet", attrs: {}, setAttribute: (k, v) => { sheetEl.attrs[k] = v; }, insertBefore() {} };
  const byId = { biblePrintEditionsSheet: sheetEl, evangeliosHostedPrintSheetHost: hostEl };
  let closedAa = 0;
  const res = eva.mountPrint({
    state: { uiLocale: "es", lang: "es", book: "MRK", closeAppearancePopover: () => { closedAa += 1; } },
    getEl: (id) => byId[id] || null,
    targetDoc: { getElementById: (id) => byId[id] || null },
  });
  assert.equal(res.mounted, true);
  assert.equal(res.studyLayerOff, true);
  assert.equal(closedAa, 1);
  assert.match(hostEl.innerHTML, /4N/);
});
