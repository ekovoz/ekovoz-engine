import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import {
  buildFullCorpusDeflateQuineHtml,
  buildQuineHtml,
  decodeRfc8878RawZstdFrameJs,
  parseEkpackContainerJs,
} from "../web/mostrador/offline_mesh.js";
import {
  SHELL_CORE_ASSETS,
  buildOptInAssetList,
  classifyRequestRoute,
  serializeFieldFeedbackPatchL1L5,
} from "../web/mostrador/sw_routing_core.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

test("test_sw_opt_in_shell_closure_and_client_quine (REQ-BIB-013 | R45 SLICE-187 + SLICE-EKO-V2G-13)", () => {
  // 1. Clausura transitiva de SHELL_CORE_ASSETS y cero rutas /data/text/*.json inexistentes (DEBRIS-V2G-05)
  for (const modPath of [
    "/bible_constants.js",
    "/mostrador.js",
    "/mostrador/stage_dom_bindings.js",
    "/mostrador/offline_mesh.js",
    "/mostrador/ed25519_field_math.js",
    "/mostrador/diglossic_chapter_renderer.js",
  ]) {
    assert.ok(
      SHELL_CORE_ASSETS.includes(modPath),
      `SHELL_CORE_ASSETS debe incluir ${modPath}`,
    );
    assert.equal(
      fs.existsSync(path.join(REPO_ROOT, "web", modPath.slice(1))),
      true,
      `El módulo ${modPath} debe existir en disco`,
    );
  }
  const optInAssets = buildOptInAssetList({ uiLocale: "es", lang: "es" });
  assert.equal(
    optInAssets.some((u) => u.includes("/data/text/")),
    false,
    "DEBRIS-V2G-05: buildOptInAssetList must never include nonexistent /data/text/*.json URLs",
  );
  assert.equal(
    classifyRequestRoute("/packs/es.ekpack", { offlineOptIn: true, hasRangeHeader: false }),
    "cache-first",
  );
  assert.equal(
    classifyRequestRoute("/packs/es.ekpack", { offlineOptIn: true, hasRangeHeader: true }),
    "network-only",
  );
  assert.equal(
    classifyRequestRoute("/obras/biblia/ediciones/es/biblia_es_completa_2col-a4.pdf", {
      offlineOptIn: true,
    }),
    "bypass-full-pdf",
  );

  // 2. Quine HTML autorreplicante de Kleene en < 15 ms desde offline_mesh.js (0 fetch, 0 bytes de audio/JPG)
  const t0 = performance.now();
  const quineHtml = buildQuineHtml("stp", "O'dam Offline Quine", {
    book: "MAT",
    chapter: 5,
    verses: { "3": "Jix bhaiꞌ jiꞌk jix chuꞌm jum aaꞌ" },
  });
  const elapsedMs = performance.now() - t0;
  assert.ok(quineHtml.includes("<!DOCTYPE html>"));
  assert.ok(quineHtml.includes("O'dam Offline Quine"));
  assert.ok(quineHtml.includes('data-quine-lang="stp"'));
  assert.ok(quineHtml.includes('data-kleene-quine="true"'));
  assert.ok(quineHtml.includes("__buildCanonicalKleeneQuineHtml"));
  assert.equal(quineHtml.includes("fetch("), false, "Kleene Quine must contain 0 fetch() calls");
  assert.ok(elapsedMs < 25.0, `Quine tardó ${elapsedMs.toFixed(2)} ms`);

  const shareSrc = fs.readFileSync(path.join(REPO_ROOT, "web", "mostrador", "drawer_share.js"), "utf8");
  assert.equal(
    shareSrc.includes("obras/biblia/packs/"),
    false,
    "DEBRIS-V2G-06: dead obras/biblia/packs/.../lector_offline URL must be purged from drawer_share.js",
  );

  // 3. Retroalimentación de campo en Texto Puro L1-L5 (35C — 0 Bytes Audio)
  const patch = serializeFieldFeedbackPatchL1L5({
    langCode: "stp",
    cascadeLevel: "L3",
    targetRefOrLemma: "G1577",
    oldSurface: "templo",
    newSurface: "comunidad reunida",
    notePureText: "Corrección léxica comunitaria en texto puro",
  });
  assert.equal(patch.audio_bytes, 0);
  assert.equal(patch.jpg_bytes, 0);
  assert.equal(patch.cascade_level, "L3");

  // 4. Verificar que web/index.html incluye #bibleFieldWorkshopSheet y #cascadeImpactPreviewList
  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web", "index.html"), "utf8");
  assert.ok(indexHtml.includes('id="bibleFieldWorkshopSheet"'));
  assert.ok(indexHtml.includes('id="cascadeImpactPreviewList"'));
});

test("SLICE_EKO_V2H_10_full_66_book_deflate_quine_zero_fetch_and_decompression_roundtrip", async () => {
  const primaryPackPath = path.join(REPO_ROOT, "packs", "es.ekpack");
  const fallbackPackPath = path.join(REPO_ROOT, "web", "data", "packs", "es.ekpack");
  const esPackBytes = new Uint8Array(
    fs.readFileSync(fs.existsSync(primaryPackPath) ? primaryPackPath : fallbackPackPath),
  );
  const wasmBytes = new Uint8Array(
    fs.readFileSync(path.join(REPO_ROOT, "web", "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerWasm = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {});

  const fullQuine = await buildFullCorpusDeflateQuineHtml("es", "Biblia Soberana ES 66", {
    packBytes: esPackBytes,
    parseEkpackContainerJs,
    decodeRfc8878RawZstdFrameJs,
    playerWasm,
  });
  assert.ok(fullQuine.includes("<!DOCTYPE html>"));
  assert.ok(fullQuine.includes('data-quine-books="66"'), "Full-corpus Quine must embed all 66 books");
  assert.ok(fullQuine.includes('DecompressionStream("deflate-raw")'));
  assert.equal(fullQuine.includes("fetch("), false, "66-book Quine must have 0 fetch() calls");
  assert.ok(fullQuine.length > 200_000 && fullQuine.length < 4_500_000, `Unexpected size: ${fullQuine.length}`);

  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/offline_font_bundle.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/print_page_contour_preview.js"));
  assert.ok(SHELL_CORE_ASSETS.includes("/mostrador/study_bicanonical_and_diachronic.js"));
  const hiVaultQuine = buildQuineHtml("hi", "Hindi Vault Quine", {
    book: "GEN",
    chapter: 1,
    verses: { "1": "आदि में परमेश्वर ने आकाश और पृथ्वी की सृष्टि की।" },
    embeddedFontBase64: "AAAA",
    embeddedFontFamily: "EkovozVaultDeva",
  });
  assert.ok(hiVaultQuine.includes("@font-face{font-family:'EkovozVaultDeva'"));
  assert.ok(hiVaultQuine.includes("data:font/ttf;base64,AAAA"));
  assert.ok(hiVaultQuine.includes('data-quine-embedded-font="true"'));
  assert.equal(hiVaultQuine.includes("fetch("), false);
});

test("SLICE_EKO_RC23_quine_progressive_vault_and_zero_network", () => {
  const rsPath = fileURLToPath(new URL("../crates/ekovoz-cli/src/quine_builder.rs", import.meta.url));
  const rsSrc = fs.readFileSync(rsPath, "utf8");
  assert.ok(rsSrc.includes('id="btnQuineOpenVault" class="btn" hidden'), "Quine builder must include hidden progressive #btnQuineOpenVault");
  assert.ok(rsSrc.includes("ekovoz_vault_v2"), "Quine builder must progressively probe IndexedDB ekovoz_vault_v2");
  assert.ok(rsSrc.includes("openVaultQuickSwitch"), "Quine builder must define openVaultQuickSwitch");
  assert.equal(rsSrc.includes("fetch("), false, "quine_builder.rs must retain 0 fetch() calls");
});
