import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const ROOT = path.resolve(import.meta.dirname, "../..");

function readText(rel) {
  return fs.readFileSync(path.join(ROOT, rel), "utf8");
}

test("INV-ERG-41: single unified #bibleProgressiveSheetDoors toolbar and single <main>", () => {
  const html = readText("web/index.html");
  assert.doesNotMatch(html, /id="desktopContextActionsBar"/);
  assert.match(html, /id="bibleProgressiveSheetDoors"/);
  assert.equal((html.match(/<main\b/g) || []).length, 1);
  assert.match(html, /<main\b[^>]*id="bibleSovereignSection"/);
  assert.match(html, /<section\b[^>]*id="felicesSovereignSection"/);
  for (const requiredId of [
    "corpusTierFilterBar",
    "verifiedBiblesFilterInput",
    "bibleSelectRegion",
    "bibleSelectCountry",
    "focalLocalizedPlateCard",
    "studyStrataPanelsHost",
  ]) {
    assert.match(html, new RegExp(`id="${requiredId}"`), `Missing SSR control #${requiredId}`);
  }
});

test("INV-ERG-42: CSS budget <= 52KB, 0 !important, valid calc(100% + 6px), 0 .desktop-context-bar", () => {
  const cssPath = path.join(ROOT, "web/mostrador.css");
  const cssStat = fs.statSync(cssPath);
  assert.ok(cssStat.size <= 52000, `mostrador.css (${cssStat.size} B) exceeds 52,000 B`);
  const css = fs.readFileSync(cssPath, "utf8");
  assert.equal((css.match(/!important/g) || []).length, 0);
  assert.match(css, /calc\(100%\s*\+\s*6px\)/);
  assert.doesNotMatch(css, /\.desktop-context-bar/);
});

test("INV-ERG-43: zero placeholder zenodo.ekovoz DOI and consumer print/share progressive disclosure", () => {
  for (const rel of [
    "web/index.html",
    "web/data/editorial_provenance.json",
    "web/mostrador/authenticity_sheet.js",
    "web/mostrador/provenance_and_support_panel.js",
  ]) {
    assert.doesNotMatch(readText(rel), /10\.5281\/zenodo\.ekovoz/, `Found zenodo placeholder in ${rel}`);
  }
  const printSrc = readText("web/mostrador/drawer_print.js");
  assert.match(printSrc, /printFieldKitsAndSamplesDetails/);
  assert.match(printSrc, /printMoreEditionsGroup/);
});

test("INV-ERG-44: generic 32-pack workshop loader, <400 LOC drawer, and live overlay projection", async () => {
  const drawerWorkshopLines = readText("web/mostrador/drawer_workshop.js").split(/\r?\n/).length;
  assert.ok(drawerWorkshopLines < 400, `drawer_workshop.js is ${drawerWorkshopLines} LOC (>= 400)`);
  const dlSrc = readText("web/mostrador/data_layer.js");
  assert.match(dlSrc, /packs\/taller\/\$\{safeLang\}\.json\.zst/);
  const { resolveLiveVerseWithOverlay, projectLiveChapterWithOverlays } = await import(
    "../../web/mostrador/workshop_live_overlay.js"
  );
  const overlayState = {
    uiLocale: "es",
    liveCascadeOverlays: {
      "ROM.1.16": { new_surface: "Propuesta tepehuana", level: "L1" },
    },
  };
  const patchedText = resolveLiveVerseWithOverlay(overlayState, "stp", "ROM.1.16", "Original");
  assert.equal(patchedText, "Propuesta tepehuana");
  const unchangedText = resolveLiveVerseWithOverlay({}, "stp", "ROM.1.17", "Base");
  assert.equal(unchangedText, "Base");
  const chapterProj = projectLiveChapterWithOverlays(overlayState, "stp", {
    book: "ROM",
    chapter: 1,
    verses: { 16: "Original" },
  });
  assert.equal(chapterProj.chapterForRender.verses[16], "Propuesta tepehuana");
  assert.equal(chapterProj.activeAuthority, "session_tray_preview");
  assert.match(chapterProj.bannerHtml, /workshop-live-preview-banner/);
});

test("INV-ERG-45: bilingual /datos/ & /pdf/, 32 taller selector, Berne form in datos, no Mertra or audit-external", () => {
  const datosHtml = readText("web/datos/index.html");
  const datosJs = readText("web/datos/datos.js");
  const pdfHtml = readText("web/pdf/index.html");
  assert.match(datosHtml, /id="datosUiToggleBtn"/);
  assert.match(datosHtml, /id="berneVerifyHost"/);
  assert.match(datosHtml, /id="datosTallerLangSelect"/);
  assert.doesNotMatch(datosHtml, /M[eé]tra/i);
  assert.doesNotMatch(datosJs, /M[eé]tra/i);
  assert.doesNotMatch(datosHtml + datosJs, /ekovoz-cli audit-external/);
  assert.match(datosJs, /TALLER_PACK_ZST_32_LANGS/);
  assert.match(datosJs, /renderEditorialProvenanceCardHtml/);
  assert.match(pdfHtml, /Printable Bible PDF/);
  assert.match(pdfHtml, /Biblia PDF para imprimir/);
});

test("INV-ERG-46: SW v65 precaches workshop_live_overlay.js and WASM <= 52KB enforces ABI guard", () => {
  const swCore = readText("web/mostrador/sw_routing_core.js");
  const swClassic = readText("web/sw.js");
  assert.match(swCore, /ekovoz-mostrador-v65/);
  assert.match(swClassic, /ekovoz-mostrador-v65/);
  assert.match(swCore, /\/mostrador\/workshop_live_overlay\.js/);
  assert.match(swClassic, /\/mostrador\/workshop_live_overlay\.js/);
  const wasmSize = fs.statSync(path.join(ROOT, "web/wasm/ekovoz_player_wasm.wasm")).size;
  assert.ok(wasmSize <= 52000, `ekovoz_player_wasm.wasm (${wasmSize} B) exceeds 52,000 B`);
  assert.match(readText("web/mostrador/data_layer.js"), /assertPlayerWasmAbiVersion/);
  assert.match(readText("web/mostrador/tanda_print_worker.js"), /ekovoz_wasm_abi_version/);
});
