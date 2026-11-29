// @req[BIB-V2-19] SLICE-EKO-V2LD-07..09: Impresión PDF Multi-Script WASM sin <0000> tofu
// (árabe, hindi Devanagari y edición 05_interlineal_estudio AT/NT con /F2 dinámico).
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import zlib from "node:zlib";
import { fileURLToPath } from "node:url";

import {
  mountOfflineFontNoticeWithLocalImporter,
  resolveEditionSubstrateForProfile,
} from "../../web/mostrador/drawer_print.js";
import { runWorkerTandaJob } from "../../web/mostrador/tanda_print_worker.js";

const ROOT_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(ROOT_DIR, "web");

function extractPdfContentStreams(pdfBytes) {
  const buf = Buffer.from(pdfBytes);
  let out = "";
  let pos = 0;
  while (pos < buf.length) {
    const idx = buf.indexOf("stream", pos, "latin1");
    if (idx < 0) break;
    let s = idx + 6;
    if (buf[s] === 13) s += 1;
    if (buf[s] === 10) s += 1;
    const end = buf.indexOf("endstream", s, "latin1");
    if (end < 0) break;
    const raw = buf.subarray(s, end);
    let txt = "";
    try {
      txt = zlib.inflateSync(raw).toString("latin1");
    } catch {
      txt = raw.toString("latin1");
    }
    if (!txt.includes("begincodespacerange") && txt.includes("BT")) {
      out += txt + "\n";
    }
    pos = end + 9;
  }
  return out;
}

test("SLICE_EKO_V2LD_08_interlinear_05_routes_cardo_ot_and_garamond_nt_without_tofu", async () => {
  const otSubstrate = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    curLang: "es",
    activeBook: "GEN",
    activeChapter: 1,
    state: { lastNavResult: { chapter: { verses: { 1: "En el principio" } } } },
  });
  assert.equal(otSubstrate.bridgeFontFile, "Cardo-Hebrew-Biblical.ttf");
  assert.equal(otSubstrate.tertiaryFontFile, "EBGaramond-Greek-Biblical.ttf");

  const ntSubstrate = await resolveEditionSubstrateForProfile("05_interlineal_estudio", {
    curLang: "es",
    activeBook: "JHN",
    activeChapter: 1,
    state: { lastNavResult: { chapter: { verses: { 1: "En el principio era el Verbo" } } } },
  });
  assert.equal(ntSubstrate.bridgeFontFile, "EBGaramond-Greek-Biblical.ttf");
  assert.equal(ntSubstrate.tertiaryFontFile, "Cardo-Hebrew-Biblical.ttf");

  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const charis = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const arab = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const deva = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoSansDevanagari-Regular.ttf")));
  const cardoHb = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/Cardo-Hebrew-Biblical.ttf")));
  const garaGk = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/EBGaramond-Greek-Biblical.ttf")));

  const jobs = [
    {
      name: "arab",
      lang: "ar",
      book: "GEN",
      dir: "rtl",
      fontBytes: arab,
      bridgeFontBytes: charis,
      verses: [{ ref: "GEN 1:1", text: "فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ." }],
    },
    {
      name: "deva",
      lang: "hi",
      book: "GEN",
      dir: "ltr",
      fontBytes: deva,
      bridgeFontBytes: charis,
      verses: [{ ref: "GEN 1:1", text: "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।" }],
    },
    {
      name: "interlinear_ot",
      lang: "es",
      book: "GEN",
      dir: "ltr",
      fontBytes: charis,
      bridgeFontBytes: cardoHb,
      bridgeFontFile: "Cardo-Hebrew-Biblical.ttf",
      verses: [{ ref: "GEN 1:1", text: "En el principio ‖ [בְּרֵאשִׁית|H7225|principio]" }],
    },
    {
      name: "interlinear_nt",
      lang: "es",
      book: "JHN",
      dir: "ltr",
      fontBytes: charis,
      bridgeFontBytes: garaGk,
      bridgeFontFile: "EBGaramond-Greek-Biblical.ttf",
      verses: [{ ref: "JHN 1:1", text: "En el principio ‖ [Ἐν|G1722|en] [ἀρχῇ|G0746|principio]" }],
    },
  ];

  for (const job of jobs) {
    const res = await runWorkerTandaJob({
      lang: job.lang,
      book: job.book,
      chapter: 1,
      dir: job.dir,
      columns: 1,
      maxPagesPerTanda: 2,
      wasmBytes,
      fontBytes: job.fontBytes,
      bridgeFontBytes: job.bridgeFontBytes,
      bridgeFontFile: job.bridgeFontFile || "",
      verses: job.verses,
    });
    assert.ok(res.pdfBytes instanceof Uint8Array && res.pdfBytes.byteLength > 500, `${job.name} must emit PDF`);
    const streams = extractPdfContentStreams(res.pdfBytes);
    assert.equal(streams.includes("<0000>"), false, `${job.name} must emit 0 <0000> glyphs in PDF streams`);
    assert.ok(streams.includes("/F1 ") && streams.includes("/F2 "), `${job.name} must route both /F1 and /F2`);
  }
});

test("SLICE_EKO_V2LEA_12_dyslexia_ed12_non_cursive_tc_positive_latin_and_zero_arabic_hindi", async () => {
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const charis = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const arab = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoNaskhArabic-Regular.ttf")));
  const deva = new Uint8Array(fs.readFileSync(path.join(ROOT_DIR, "assets/fonts/NotoSansDevanagari-Regular.ttf")));

  const latinRes = await runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    editionId: "12_dislexia_espaciado_amplio",
    columns: 1,
    fontPt: 12.5,
    paper: "letter",
    maxPagesPerTanda: 2,
    wasmBytes,
    fontBytes: charis,
    verses: [{ ref: "GEN 1:1", text: "En el principio creó Dios los cielos y la tierra." }],
  });
  const latinStreams = extractPdfContentStreams(latinRes.pdfBytes);
  assert.match(latinStreams, /1\.000 Tc /, "Ed. 12 Latin Dyslexia must emit +0.08 em Tc tracking");
  assert.match(latinStreams, / 0 Tc\b/, "Ed. 12 Latin Dyslexia must reset 0 Tc");

  for (const [langCode, dir, fontBytes, text] of [
    ["ar", "rtl", arab, "فِي الْبَدْءِ خَلَقَ اللَّهُ السَّمَاوَاتِ وَالْأَرْضَ."],
    ["hi", "ltr", deva, "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।"],
  ]) {
    const curRes = await runWorkerTandaJob({
      lang: langCode,
      book: "GEN",
      chapter: 1,
      dir,
      editionId: "12_dislexia_espaciado_amplio",
      columns: 1,
      fontPt: 12.5,
      paper: "letter",
      maxPagesPerTanda: 2,
      wasmBytes,
      fontBytes,
      bridgeFontBytes: charis,
      verses: [{ ref: "GEN 1:1", text }],
    });
    const curStreams = extractPdfContentStreams(curRes.pdfBytes);
    assert.equal(
      /1\.000 Tc/.test(curStreams),
      false,
      `Ed. 12 cursive script '${langCode}' must keep Tc = 0.0 em`,
    );
  }
});

test("SLICE_EKO_V2LFB_04_triscript_latn_hebr_grek_f1_f2_f4_and_local_font_importer", async () => {
  const wasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "mostrador/ekovoz_typeset_worker.wasm")));
  const playerWasmBytes = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "wasm/ekovoz_player_wasm.wasm")));
  const playerMod = (await WebAssembly.instantiate(playerWasmBytes, {})).instance;
  const charis = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/CharisSIL-Regular.ttf")));
  const cardoHb = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/Cardo-Hebrew-Biblical.ttf")));
  const garaGk = new Uint8Array(fs.readFileSync(path.join(WEB_DIR, "assets/fonts/EBGaramond-Greek-Biblical.ttf")));
  const triText = "En el principio ‖ [בְּרֵאשִׁית|H7225|principio] ‖ [Ἐν ἀρχῇ|G0746|principio]";

  const singleRes = await runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    dir: "ltr",
    columns: 1,
    maxPagesPerTanda: 2,
    wasmBytes,
    fontBytes: charis,
    bridgeFontBytes: cardoHb,
    bridgeFontFile: "Cardo-Hebrew-Biblical.ttf",
    tertiaryFontBytes: garaGk,
    tertiaryFontFile: "EBGaramond-Greek-Biblical.ttf",
    verses: [{ ref: "GEN 1:1", text: triText }],
  });
  assert.ok(singleRes.pdfBytes instanceof Uint8Array && singleRes.pdfBytes.byteLength > 800);
  const singleStreams = extractPdfContentStreams(singleRes.pdfBytes);
  assert.ok(
    singleStreams.includes("/F1 ") && singleStreams.includes("/F2 ") && singleStreams.includes("/F4 "),
    "Single-tanda tri-script PDF must route /F1, /F2 and /F4 in same line",
  );
  assert.equal(singleStreams.includes("<0000>"), false, "Single-tanda tri-script must emit 0 <0000> tofu");
  const singleAscii = new TextDecoder().decode(singleRes.pdfBytes);
  assert.equal((singleAscii.match(/\/FontFile2\b/g) || []).length, 3, "Must embed 3 unique /FontFile2 streams");

  const multiVerses = Array.from({ length: 55 }, (_, i) => ({
    ref: `GEN 1:${i + 1}`,
    text: triText,
  }));
  const streamedRes = await runWorkerTandaJob({
    lang: "es",
    book: "GEN",
    chapter: 1,
    dir: "ltr",
    columns: 1,
    maxPagesPerTanda: 1,
    wasmBytes,
    fontBytes: charis,
    bridgeFontBytes: cardoHb,
    bridgeFontFile: "Cardo-Hebrew-Biblical.ttf",
    tertiaryFontBytes: garaGk,
    tertiaryFontFile: "EBGaramond-Greek-Biblical.ttf",
    verses: multiVerses,
  });
  assert.equal(streamedRes.streamingSessionUsed, true);
  assert.ok(streamedRes.totalTandas >= 2);
  const streamedStreams = extractPdfContentStreams(streamedRes.pdfBytes);
  assert.ok(
    streamedStreams.includes("/F1 ") && streamedStreams.includes("/F2 ") && streamedStreams.includes("/F4 "),
    "Streamed tri-script PDF must route /F1, /F2 and /F4 via wasm_pdf_session_attach_tertiary_font",
  );
  assert.equal(streamedStreams.includes("<0000>"), false, "Streamed tri-script must emit 0 <0000> tofu");
  const streamedAscii = new TextDecoder().decode(streamedRes.pdfBytes);
  assert.equal((streamedAscii.match(/\/FontFile2\b/g) || []).length, 3);

  const listeners = new Map();
  const attrs = new Map();
  const children = [];
  const mockInput = {
    type: "",
    accept: "",
    files: null,
    setAttribute(k, v) { attrs.set(k, v); },
    addEventListener(ev, fn) { listeners.set(ev, fn); },
  };
  const mockLabel = {
    textContent: "",
    appendChild(ch) { children.push(ch); },
  };
  const noticeAttrs = new Map();
  const mockNotice = {
    hidden: true,
    textContent: "",
    setAttribute(k, v) { noticeAttrs.set(k, v); },
    querySelector() { return null; },
    appendChild(ch) { children.push(ch); },
  };
  const mockDoc = {
    createElement(tag) { return tag === "label" ? mockLabel : mockInput; },
  };
  let rehydrated = 0;
  mountOfflineFontNoticeWithLocalImporter(
    mockNotice,
    { fontFile: "EBGaramond-Greek-Biblical.ttf", fontFsmState: "OFFLINE_CSS_FALLBACK", message: "missing font" },
    { targetDoc: mockDoc, playerWasm: playerMod, onImported: () => { rehydrated += 1; } },
  );
  assert.equal(mockNotice.hidden, false);
  assert.equal(attrs.get("data-local-font-importer"), "1");
  assert.equal(attrs.get("accept"), ".ekfonts,.ttf,.ttf.zst");
  assert.equal(mockInput.multiple, true);
  const zstFontPath = path.join(WEB_DIR, "packs/fonts/EBGaramond-Regular.ttf.zst");
  const sampleFontBytes = fs.existsSync(zstFontPath)
    ? new Uint8Array(fs.readFileSync(zstFontPath))
    : garaGk;
  const onChange = listeners.get("change");
  assert.equal(typeof onChange, "function");
  await onChange({ target: { files: [{ arrayBuffer: async () => sampleFontBytes.buffer }] } });
  assert.equal(noticeAttrs.get("data-local-font-imported"), "EBGaramond-Greek-Biblical.ttf");
  assert.equal(mockNotice.hidden, true);
  assert.equal(rehydrated, 1);

  // GAP-V2LF-08: Bundle EKF1 Authenticate-then-Decompress & vaulted @font-face CSS print bridge
  const { parseAndVerifyEkfontsBundleJs, sha256HexBytes } = await import(
    "../../web/mostrador/offline_font_bundle.js"
  );
  const { buildCssPagedMediaPrintHtml } = await import(
    "../../web/mostrador/bimodal_tanda_print.js"
  );
  const fakePayload = new Uint8Array([0x28, 0xb5, 0x2f, 0xfd, 0x01, 0x02, 0x03, 0x04]);
  const zstSha = await sha256HexBytes(fakePayload);
  const headerJsonBytes = new TextEncoder().encode(
    JSON.stringify({
      schema: "ekovoz.ekfonts.bundle.v1",
      version: 1,
      fontCount: 1,
      entries: [
        {
          file: "NotoSansDevanagari-Regular.ttf",
          zstFile: "NotoSansDevanagari-Regular.ttf.zst",
          offset: 0,
          zstBytes: fakePayload.byteLength,
          rawBytes: 128,
          zstSha256: zstSha,
          rawSha256: "",
        },
      ],
    }),
  );
  const payloadShaHex = await sha256HexBytes(fakePayload);
  const ekf1 = new Uint8Array(44 + headerJsonBytes.byteLength + fakePayload.byteLength);
  ekf1.set([0x45, 0x4b, 0x46, 0x31], 0);
  new DataView(ekf1.buffer).setUint16(4, 1, true);
  new DataView(ekf1.buffer).setUint32(8, headerJsonBytes.byteLength, true);
  for (let i = 0; i < 32; i += 1) {
    ekf1[12 + i] = parseInt(payloadShaHex.slice(i * 2, i * 2 + 2), 16);
  }
  ekf1.set(headerJsonBytes, 44);
  ekf1.set(fakePayload, 44 + headerJsonBytes.byteLength);
  const parsedBundle = await parseAndVerifyEkfontsBundleJs(ekf1);
  assert.equal(parsedBundle.entries.length, 1);
  assert.equal(parsedBundle.entries[0].file, "NotoSansDevanagari-Regular.ttf");

  const tampered = ekf1.slice();
  tampered[tampered.length - 1] ^= 0xff;
  await assert.rejects(() => parseAndVerifyEkfontsBundleJs(tampered), /ERR_EKF1_PAYLOAD_SHA_MISMATCH/);

  const printHtml = buildCssPagedMediaPrintHtml({
    lang: "hi",
    book: "JHN",
    chapter: 3,
    verses: { 16: "क्योंकि परमेश्वर ने जगत से ऐसा प्रेम रखा" },
    vaultedFontBytes: new Uint8Array(96).fill(0x52),
  });
  assert.match(printHtml, /data-vaulted-font-bridge="true"/);
  assert.match(printHtml, /data:font\/ttf;base64,/);
});

test("SLICE_EKO_V3UX_14_fonts_vault_catalog_34_and_opengraph_1200x630_in_share", async () => {
  const manifest = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data/fonts_zst_manifest.json"), "utf8"),
  );
  const { summarizeOfflineFontsVaultCatalog } = await import(
    "../../web/mostrador/offline_font_bundle.js"
  );
  const {
    buildOpenGraphSocialCardSvg1200x630,
    renderEditorialGraphicsAndPrintSpecsCard,
  } = await import("../../web/mostrador/drawer_print.js");

  const summary = summarizeOfflineFontsVaultCatalog(manifest);
  assert.ok(summary.totalFonts >= 34, `Expected >= 34 .ttf.zst fonts, got ${summary.totalFonts}`);
  assert.equal(summary.bundleFile, "ekovoz_fonts_bundle_v1.ekfonts");
  assert.ok(summary.scriptCount >= 5);

  const og = buildOpenGraphSocialCardSvg1200x630({
    book: "JHN",
    chapter: 1,
    verse: 1,
    lang: "es",
    text: "En el principio era el Verbo.",
  });
  assert.equal(og.width, 1200);
  assert.equal(og.height, 630);
  assert.match(og.svgMarkup, /width="1200" height="630"/);
  assert.match(og.svgDataUrl, /^data:image\/svg\+xml;utf8,/);

  const ogJohn316 = buildOpenGraphSocialCardSvg1200x630({
    book: "JHN",
    chapter: 3,
    verse: 16,
    lang: "es",
    uiLocale: "es",
    text: "Porque de tal manera amó Dios al mundo, que ha dado a su Hijo unigénito, para que todo aquel que en él cree, no se pierda, mas tenga vida eterna.",
  });
  assert.match(ogJohn316.svgMarkup, /eterna\./);
  assert.doesNotMatch(ogJohn316.svgMarkup, /vid…/);

  const photoHtml = renderEditorialGraphicsAndPrintSpecsCard({
    book: "GEN",
    chapter: 1,
    verse: 1,
    lang: "es",
  });
  assert.doesNotMatch(
    photoHtml,
    /id="btnDownloadSocialCard1200x630"/,
    "OpenGraph social download button belongs in Share Drawer 4, not Photocopy stress card",
  );
});
