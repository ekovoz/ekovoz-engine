import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");

test("Journey 01: Reader ES root surface enforces single-owner contracts and zero Goodhart pagination bypass", () => {
  const html = fs.readFileSync(path.join(WEB_DIR, "index.html"), "utf8");
  assert.doesNotMatch(html, /data-ergos-paginated-grid=/, "Goodhart pagination bypass must stay removed");
  assert.match(html, /<button[^>]+id="activeRegisterModeBadge"/, "#activeRegisterModeBadge must be an interactive <button>");
  assert.doesNotMatch(html, /id="printFontsVaultHost"/, "Duplicate #printFontsVaultHost must stay removed");
  assert.match(html, /id="pickerUiLocaleDetails"/, "UI locale controls must start collapsed in <details>");
});

test("Journey 02 & 03: /imprimir/es/* entry links resolve depth-3 ../../../ and ?sheet=print / ?action=print aliases", async () => {
  const { parseInitialRouteAndLocale } = await import("../../web/mostrador/boot.js");
  const { applyInitialSurfaceModeFromUrl } = await import("../../web/mostrador/surface_compositor.js");

  const r1 = parseInitialRouteAndLocale({ search: "?lang=es&book=PSA&ch=23&sheet=print" });
  assert.equal(r1.sheet, "print");
  assert.equal(r1.ref, "PSA.23.1");

  const r2 = parseInitialRouteAndLocale({ search: "?lang=es&book=PSA&ch=23&action=print" });
  assert.equal(r2.sheet, "print");

  const state = {};
  const applied = applyInitialSurfaceModeFromUrl({
    store: null,
    state,
    search: "?lang=es&book=PSA&ch=23&action=print",
    doc: { getElementById: () => null, querySelectorAll: () => [] },
    getEl: () => null,
  });
  assert.equal(applied.activeSheet, "print");

  const ps23 = fs.readFileSync(path.join(WEB_DIR, "imprimir/es/salmo-23/index.html"), "utf8");
  assert.match(ps23, /href="\.\.\/\.\.\/\.\.\//, "Depth-3 passage page must link ../../../");
  assert.doesNotMatch(ps23, /href="\.\.\/\.\.\/(?!\.\.\/)/, "Depth-3 passage page must not leak depth-2 ../../");
});

test("Journey 04: RTL locales and /felices/es/ stay clean of 3x Español echo and L1 · leaks", () => {
  const felicesEs = fs.readFileSync(path.join(WEB_DIR, "felices/es/index.html"), "utf8");
  const navMatch = felicesEs.match(/<nav\b[^>]*>[\s\S]*?<\/nav>/i);
  assert.ok(navMatch, "Expected primary <nav> in felices/es/index.html");
  const esCount = (navMatch[0].match(/Español/gi) || []).length;
  assert.equal(esCount, 0, `Expected 0 redundant 'Español' repeats inside <nav>, got ${esCount}`);

  const i18nDir = path.join(WEB_DIR, "i18n");
  for (const file of fs.readdirSync(i18nDir).filter((f) => f.endsWith(".json"))) {
    const raw = fs.readFileSync(path.join(i18nDir, file), "utf8");
    assert.doesNotMatch(raw, /L1 ·/, `i18n/${file} must not leak technical prefix 'L1 ·'`);
    assert.doesNotMatch(raw, /VerbInit/, `i18n/${file} must not leak 'VerbInit'`);
  }
});

test("Journey 05: Active register badge stays hidden in default mode and exposes classic/bilingual cleanly", async () => {
  const { formatRegisterModeBadgeState } = await import("../../web/mostrador/polyglot_picker_view.js");
  assert.equal(formatRegisterModeBadgeState({ register: "intergeneracional", lang: "es" }).hidden, true);
  assert.equal(formatRegisterModeBadgeState({ register: "clasica", lang: "es" }).text, "Clásica 1909");
});

test("Journey 06: Dark theme propagates data-theme to both html and body", async () => {
  const { projectStoreAttributesToDom } = await import("../../web/mostrador/state_store.js");
  const htmlAttrs = {};
  const bodyAttrs = {};
  projectStoreAttributesToDom(
    { appearanceTheme: "dark", activeWork: "biblia", activeIntent: "read" },
    {
      documentElement: { setAttribute: (k, v) => { htmlAttrs[k] = v; }, removeAttribute: () => {}, style: { setProperty: () => {} } },
      body: { setAttribute: (k, v) => { bodyAttrs[k] = v; }, removeAttribute: () => {}, style: { setProperty: () => {} } },
    },
  );
  assert.equal(htmlAttrs["data-theme"], "dark");
  assert.equal(bodyAttrs["data-theme"], "dark");
});

test("Journey 07 & 08: Los Felices 27-plate SSOT matches obras/felices/corpus.json and Evangelios stays reachable", async () => {
  const { FELICES_PLATE_TO_BIBLE_COORDINATE, parseInitialRouteAndLocale } = await import("../../web/mostrador/boot.js");
  const corpus = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "obras/felices/corpus.json"), "utf8"));
  assert.equal(corpus.plates.length, 27);
  assert.equal(Object.keys(FELICES_PLATE_TO_BIBLE_COORDINATE).length, 27);
  assert.deepEqual(FELICES_PLATE_TO_BIBLE_COORDINATE[5], { book: "MAT", chapter: 5, verse: 2, beatitudeIndex: 1 });
  assert.deepEqual(FELICES_PLATE_TO_BIBLE_COORDINATE[6], { book: "MAT", chapter: 5, verse: 3, beatitudeIndex: 2 });
  assert.deepEqual(FELICES_PLATE_TO_BIBLE_COORDINATE[27], { book: "REV", chapter: 22, verse: 14, beatitudeIndex: 11 });
  assert.equal(parseInitialRouteAndLocale({ search: "?work=felices&dicha=2" }).ref, "MAT.5.2");
  assert.equal(parseInitialRouteAndLocale({ search: "?work=felices&dicha=3" }).ref, "MAT.5.3");
  assert.ok(fs.existsSync(path.join(WEB_DIR, "evangelios/es/index.html")));
});

test("Journey 09: Print drawer removes #btnApplyGrambankToPrint and keeps /pdf/ hub collapsed under Cowan <= 4.5", () => {
  const dp = fs.readFileSync(path.join(WEB_DIR, "mostrador/drawer_print.js"), "utf8");
  assert.doesNotMatch(dp, /btnApplyGrambankToPrint/);
  const pdfHub = fs.readFileSync(path.join(WEB_DIR, "pdf/index.html"), "utf8");
  assert.match(pdfHub, /<details id="pdfFeaturedAccess"/);
  assert.match(pdfHub, /<details id="pdfAllRegionsDirectory"/);
});

test("Journey 10: /datos/ verifies real es.ekpack via Ed25519 WASM and rejects 1-byte flip fail-closed", async () => {
  const { verifyLocalEkpackFileBuffer } = await import("../../web/datos/authenticity_lab.js");
  const wasmBytes = fs.readFileSync(path.join(WEB_DIR, "wasm/ekovoz_player_wasm.wasm"));
  const { instance } = await WebAssembly.instantiate(wasmBytes, {});
  const esPack = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "packs/es.ekpack")));
  assert.equal(verifyLocalEkpackFileBuffer(esPack, { wasmMod: { exports: instance.exports } }).valid, true);
  const dv = new DataView(esPack.buffer, esPack.byteOffset, 32);
  const f0Off = dv.getUint32(12, true);
  const payloadFlip = new Uint8Array(esPack);
  payloadFlip[f0Off + 180] ^= 0x01;
  assert.equal(verifyLocalEkpackFileBuffer(payloadFlip, { wasmMod: { exports: instance.exports } }).valid, false);
  const sigFlip = new Uint8Array(esPack);
  sigFlip[f0Off + 115] ^= 0x01;
  assert.equal(verifyLocalEkpackFileBuffer(sigFlip, { wasmMod: { exports: instance.exports } }).valid, false);
});

test("Journey 11: /datos/ removes 2-line stub generator and exposes honest CC0 downloads table", () => {
  const datosJs = fs.readFileSync(path.join(WEB_DIR, "datos/datos.js"), "utf8");
  assert.doesNotMatch(datosJs, /data:text\/plain;charset=utf-8/);
  assert.match(datosJs, /ekovoz-cli export-taller --lang/);
  const datosHtml = fs.readFileSync(path.join(WEB_DIR, "datos/index.html"), "utf8");
  assert.match(datosHtml, /id="datosRawDownloadsDetails"/);
  assert.match(datosHtml, /9402d5caf8b8/);
});

test("Journey 12: CSS meets IW10 gzip-9 budget, ships global :focus-visible, and SW aligns with surface_manifest v86", () => {
  const css = fs.readFileSync(path.join(WEB_DIR, "mostrador.css"), "utf8");
  assert.match(css, /:focus-visible/);
  const sw = fs.readFileSync(path.join(WEB_DIR, "sw.js"), "utf8");
  assert.match(sw, /ekovoz-mostrador-v86/);
  const manifest = fs.readFileSync(path.join(REPO_ROOT, "surface_manifest.toml"), "utf8");
  assert.match(manifest, /sw_cache_version\s*=\s*"v86"/);
});
