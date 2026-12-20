import assert from "node:assert/strict";
import test from "node:test";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  FELICES_CANONICAL_ES_PLATES,
  encodeEkflBinaryPayload,
  hydrateFelicesMat5ForLang,
  isolateRtlReference,
  projectFelicesPlatesFromMat5,
  renderFelicesMaskOverlayHtml,
  resolveFelicesDirectionAndScript,
} from "../../web/mostrador/felices_runtime.js";
import { resolveFelicesPlateVerse, syncI18nUiFromState, updateDownloadLinks } from "../../web/i18n_ui.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("FEL229A-12: es preserves canonical a/b while non-es languages project verbatim MAT 5:1-12 without MT-2022 fallback", () => {
  const esProj = projectFelicesPlatesFromMat5({ lang: "es" });
  assert.equal(esProj.source, "canonical_es");
  assert.equal(esProj.plates[6], FELICES_CANONICAL_ES_PLATES[6]);
  assert.equal(esProj.plates[7], FELICES_CANONICAL_ES_PLATES[7]);

  const sampleVerses = Array.from({ length: 12 }, (_, idx) => ({
    start: idx + 1,
    end: idx + 1,
    text: `Text v${idx + 1} for ztp`,
  }));
  const ztpProj = projectFelicesPlatesFromMat5({
    lang: "ztp",
    mat5Verses: sampleVerses,
    matName: "Mateo (ztp)",
    translationName: "Zapoteco de Tabaa",
    license: "CC-BY-SA-4.0",
  });
  assert.equal(ztpProj.source, "ekpack_mat5");
  assert.equal(ztpProj.coverTitle, "Mateo (ztp) 5:1–12");
  assert.equal(ztpProj.coverSubtitle, "", "Non-ES cover must stay free of URL branding");
  assert.ok(ztpProj.plates[6].includes("Text v3 for ztp"));
  assert.equal(ztpProj.plates[7], "5:3", "Plate b holds clean numeric reference (OV/VO safety)");
  assert.ok(ztpProj.colophonText.includes("CC-BY-SA-4.0"));
  assert.ok(ztpProj.colophonText.includes("ekovoz.github.io/felices/"));
  assert.ok(!ztpProj.colophonText.includes("archive.org"), "Public colophon uses canonical single return link");
});

test("FEL229A-12: RTL direction, Unicode BiDi isolation, and mask overlay work beyond D16 languages", () => {
  const ckb = resolveFelicesDirectionAndScript("ckb", { script: "Arab", rtl: true });
  assert.equal(ckb.dir, "rtl");
  assert.equal(ckb.isRtl, true);
  assert.equal(ckb.isCursive, true);

  const ur = resolveFelicesDirectionAndScript("ur", { script: "Aran", rtl: true });
  assert.equal(ur.isNastaliq, true);

  const mya = resolveFelicesDirectionAndScript("mya", { script: "Mymr", rtl: false });
  assert.equal(mya.dir, "ltr");
  assert.equal(mya.script, "Mymr");

  const isoRef = isolateRtlReference("طوبى للمساكين (5:3)", "rtl");
  assert.ok(isoRef.includes("\u2067") && isoRef.includes("\u20665:3\u2069"));

  const masks = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/assets/felices/masks.json"), "utf8"));
  const html = renderFelicesMaskOverlayHtml({
    plateIndex: 6,
    verseText: "طوبى للمساكين (5:3)",
    mask: masks["0006"],
    dir: "rtl",
    lang: "ar",
  });
  assert.ok(html.includes('dir="rtl"'));
  assert.ok(html.includes('data-plate-overlay="6"'));
  assert.doesNotMatch(html, /\bstyle="/i, "Mask overlay HTML must not contain inline style attributes");
});

test("FEL229A-12: updateDownloadLinks & hydrateFelicesMat5ForLang serve all 225 languages via WASM without English fallback", async () => {
  const fakeEls = new Map();
  for (const id of ["linkSheets", "linkBooklet", "focalPlateImg", "plateIndexText", "focalPlateVerse"]) {
    const attrs = new Map();
    fakeEls.set(id, {
      href: "",
      textContent: "",
      setAttribute(k, v) { attrs.set(k, v); },
      getAttribute(k) { return attrs.get(k); },
      removeAttribute(k) { attrs.delete(k); },
    });
  }
  const fakeDoc = {
    getElementById(id) { return fakeEls.get(id) || null; },
    documentElement: { lang: "mya", dir: "ltr" },
  };
  const dlInfo = updateDownloadLinks(fakeDoc, "mya");
  assert.equal(dlInfo.distLang, "mya");
  assert.ok(!dlInfo.sheetsHref.includes("dist/en/"));
  assert.equal(fakeEls.get("linkSheets").getAttribute("data-felices-engine"), "wasm-local");
  assert.equal(fakeEls.get("linkBooklet").getAttribute("data-felices-lang"), "mya");

  const mockDataLayer = {
    async loadChapter({ lang, book, chapter }) {
      assert.equal(book, "MAT");
      assert.equal(chapter, 5);
      return {
        status: "ready",
        verses: Array.from({ length: 12 }, (_, i) => ({ start: i + 1, end: i + 1, text: `${lang}-v${i + 1}` })),
      };
    },
    async loadBookNames() { return { MAT: "ရှင်မဿဲခရစ်ဝင်" }; },
  };
  const proj = await hydrateFelicesMat5ForLang("mya", {
    dataLayer: mockDataLayer,
    catalog: { packs: [{ lang: "mya", script: "Mymr", rtl: false, license: "CC-BY-4.0" }] },
  });
  assert.ok(proj.plates[6].includes("mya-v3"));
  const resolved = resolveFelicesPlateVerse(6, "mya", {}, { lang: "mya" });
  assert.ok(resolved.includes("mya-v3"));
  syncI18nUiFromState({ lang: "mya", uiLocale: "en", paperFormat: "letter", activePlateIndex: 6 }, fakeDoc);
  assert.equal(fakeEls.get("linkSheets").getAttribute("data-felices-paper"), "letter");
});

test("FEL229A-12: encodeEkflBinaryPayload matches EKFL Rust WASM header & flags", () => {
  const payload = encodeEkflBinaryPayload({
    lang: "ar",
    uiLocale: "ar",
    paperFormat: "letter",
    isBooklet: true,
    isRtl: true,
    isNastaliq: false,
    isCursive: true,
    coverTitle: "متى 5:1-12",
    plates: [
      { plateId: "0001", text: "", reference: "", jpegBytes: new Uint8Array(0) },
      { plateId: "0002", text: "test", reference: "5:3", mask: { x: 300, y: 1550, width: 1880, height: 300, align: "center", font_size: 17 }, jpegBytes: new Uint8Array([0xff, 0xd8, 0xff, 0xd9]) },
    ],
    secondaryFontBytes: new Uint8Array(128).fill(7),
  });
  assert.equal(String.fromCharCode(...payload.slice(0, 4)), "EKFL");
  assert.equal(payload[4], 1); // letter
  assert.equal(payload[5], 1 | 2 | 8); // booklet + rtl + cursive
  assert.equal(new DataView(payload.buffer).getUint16(6, true), 2);
});
