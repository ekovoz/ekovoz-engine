// ============================================================================
// tests/web/tribunal_packs_crypto_v2j.test.mjs — Split suite keeping tribunal_packs_crypto.test.mjs < 950 LOC
// ============================================================================

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

test("SLICE_EKO_V2J_15_16_sneakernet_pinning_mandatory_sig_and_probe_bounds", async () => {
  const {
    SOVEREIGN_ED25519_PUBLIC_KEY_HEX,
    buildEkpackSigningMessageV2,
    exportSneakernetBundleJson,
    hydrateEcoPacksManifest,
    importSneakernetBundleJson,
    parseEkpackContainerJs,
    probeEcoPackRandomAccessBounds,
  } = await import("../../web/mostrador/offline_mesh.js");

  assert.throws(
    () => exportSneakernetBundleJson({ lang: "es" }),
    /ERR_SNEAKERNET_MISSING_PACK_BYTES/,
    "Receipt-only Sneakernet export without packBytes must fail closed",
  );

  const webPack = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPack) ? webPack : path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const esHdr = parseEkpackContainerJs(esBytes, playerExports);
  hydrateEcoPacksManifest([
    {
      lang: "es",
      file: "es.ekpack",
      bytes: esBytes.byteLength,
      signingMessage: esHdr.ev3_signing_message || buildEkpackSigningMessageV2(esHdr),
      ed25519SignatureHex: esHdr.ed25519_signature_hex,
    },
  ]);

  const validBundleStr = exportSneakernetBundleJson({ lang: "es", packBytes: esBytes });
  const validImported = importSneakernetBundleJson(validBundleStr);
  assert.equal(validImported.valid, true);
  assert.equal(validImported.ed25519Verified, true);

  const unsignedBundle = JSON.parse(validBundleStr);
  delete unsignedBundle.ed25519SignatureHex;
  const unsignedRes = importSneakernetBundleJson(JSON.stringify(unsignedBundle));
  assert.equal(unsignedRes.valid, false);
  assert.equal(unsignedRes.ed25519Verified, false);

  const foreignKeyBundle = JSON.parse(validBundleStr);
  foreignKeyBundle.ed25519PublicKeyHex = "bb".repeat(32);
  const foreignRes = importSneakernetBundleJson(JSON.stringify(foreignKeyBundle));
  assert.equal(foreignRes.valid, false);
  assert.equal(foreignRes.ed25519Verified, false);

  const okProbe = probeEcoPackRandomAccessBounds(esBytes, 0, "es", "", playerExports);
  assert.equal(okProbe.ed25519Verified, true);
  assert.equal(okProbe.crcVerified, true);

  const hdrJson = new TextEncoder().encode(
    JSON.stringify({
      lang_code: "es",
      codec_id: 2,
      content_digest_sha256_hex: "00".repeat(32),
      merkle_root_sha256_hex: "11".repeat(32),
      ed25519_public_key_hex: "cc".repeat(32),
      ed25519_signature_hex: "dd".repeat(64),
      books: [],
    }),
  );
  const n = hdrJson.byteLength;
  const blkHdr = (n << 3) | 1;
  const zstdF0 = new Uint8Array(9 + n);
  zstdF0.set([0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x00, blkHdr & 0xff, (blkHdr >>> 8) & 0xff, (blkHdr >>> 16) & 0xff], 0);
  zstdF0.set(hdrJson, 9);
  const forgedPack = new Uint8Array(32 + 4 + zstdF0.byteLength);
  const dv = new DataView(forgedPack.buffer);
  dv.setUint32(0, 0x8f92eab1, true);
  dv.setUint16(4, 1, true);
  forgedPack[6] = 2;
  dv.setUint32(12, 32, true);
  dv.setUint32(16, 4 + zstdF0.byteLength, true);
  dv.setBigUint64(24, BigInt(forgedPack.byteLength), true);
  dv.setUint32(32, zstdF0.byteLength, true);
  forgedPack.set(zstdF0, 36);
  assert.notEqual(SOVEREIGN_ED25519_PUBLIC_KEY_HEX, "cc".repeat(32));
  const forgedProbe = probeEcoPackRandomAccessBounds(forgedPack, 0, "es", "", playerExports);
  assert.equal(forgedProbe.ed25519Verified, false);
  assert.equal(forgedProbe.crcVerified, false);
});

test("SLICE_EKO_V2F_16_two_tier_matrix_tier0_cold_http206_under_95kb_and_catss_stp_parity", async () => {
  const { decodeRfc8878RawZstdFrameJs, parseEkpackPreamble32Js } = await import(
    "../../web/mostrador/offline_mesh.js"
  );
  const matrixPath = path.join(WEB_DIR, "data", "packs", "matrix_tier0.ekpack");
  assert.equal(fs.existsSync(matrixPath), true, "matrix_tier0.ekpack must exist");
  const raw = new Uint8Array(fs.readFileSync(matrixPath));
  const pre = parseEkpackPreamble32Js(raw);
  const f0Off = pre.frame0Offset;
  const f0TotalLen = pre.frame0ByteLen;
  const f0Env = raw.subarray(f0Off, f0Off + f0TotalLen);
  const f0PayloadLen = new DataView(f0Env.buffer, f0Env.byteOffset, 4).getUint32(0, true);
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const hdrRawBytes = decodeRfc8878RawZstdFrameJs(
    f0Env.subarray(4, 4 + f0PayloadLen),
    playerExports,
  );
  const hdrJson = JSON.parse(new TextDecoder("utf-8").decode(hdrRawBytes));
  assert.equal(hdrJson.schema, "ekovoz.matrix_tier0.ekpack.v4");
  assert.equal(Array.isArray(hdrJson.col_descriptors) && hdrJson.col_descriptors.length, 15);
  const dictLen = hdrJson.dict_frame[1];
  assert.ok(dictLen <= 28_000, `Tier-1 dict_frame must be <= 28 KB, got ${dictLen}`);
  const matBook = hdrJson.books.find((b) => b[0] === "MAT");
  assert.ok(matBook, "MAT book entry must exist in Frame 0");
  const coldHttp206 = 32 + f0TotalLen + dictLen + matBook[2];
  assert.ok(coldHttp206 < 95 * 1024, `Cold HTTP 206 for MAT must be < 95 KB, got ${coldHttp206}`);

  const repoRoot = path.resolve(WEB_DIR, "..");
  const jerGrc = fs.readFileSync(path.join(repoRoot, "obras/biblia/corpus/grc/24_JER.usfm"), "utf8");
  assert.ok(jerGrc.includes("διαθήκην καινήν"), "CATSS JER 31:31 must contain διαθήκην καινήν");
  const matStp = fs.readFileSync(path.join(repoRoot, "obras/biblia/corpus/stp/40_MAT.usfm"), "utf8");
  assert.ok(matStp.includes("batoop"), "NT SIL 2016 40_MAT.usfm must preserve native 'batoop'");
  assert.equal(matStp.includes("[G") || matStp.includes("[H"), false, "NT SIL 2016 must have 0 [H/[G brackets");
});

test("SLICE_EKO_V2LAP_10_T_OBS_04_pre_wasm_sync_sha256_zsc_and_pending_badge", async () => {
  const {
    parseEkpackContainerJs,
    parseEkpackFrame0UnverifiedLayout,
    probeEcoPackRandomAccessBounds,
  } = await import("../../web/mostrador/offline_mesh.js");
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");

  const webPack = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPack) ? webPack : path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const rawExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;

  let wasmDecodeCalls = 0;
  const spyExports = {};
  for (const k of Object.keys(rawExports)) {
    spyExports[k] = rawExports[k];
  }
  spyExports.decode_ekpack_verse_in_place = (...args) => {
    wasmDecodeCalls += 1;
    return rawExports.decode_ekpack_verse_in_place(...args);
  };
  const spyPlayerMod = { exports: spyExports };

  const parsedEs = parseEkpackContainerJs(esBytes, rawExports);
  const layoutEs = parseEkpackFrame0UnverifiedLayout(esBytes, rawExports);

  // Baseline válido: GEN (ord 0) y REV (bookIdx 65) autentican e invocan WASM
  const revBook = parsedEs.books[parsedEs.books.length - 1];
  const okGen = probeEcoPackRandomAccessBounds(esBytes, 0, "es", "", spyPlayerMod);
  const okRev = probeEcoPackRandomAccessBounds(esBytes, revBook.first_verse_ord, "es", "", spyPlayerMod);
  assert.equal(okGen.verified, true);
  assert.equal(okGen.payloadSha256Verified, true);
  assert.equal(okGen.metaSha256Verified, true);
  assert.equal(okRev.verified, true);
  assert.equal(okRev.payloadSha256Verified, true);
  assert.equal(wasmDecodeCalls, 2);

  // 1. T-OBS-04 Caso Adversario A: alteración de cabecera/meta_zstd (SHA-256 rechazo antes de WASM decode)
  wasmDecodeCalls = 0;
  const tamperedMeta = esBytes.slice();
  const metaPosInBuf =
    (layoutEs.metaZstdSlice.byteOffset - esBytes.byteOffset) +
    Math.floor(layoutEs.metaZstdSlice.byteLength / 2);
  assert.ok(metaPosInBuf > layoutEs.preamble.frame0Offset && metaPosInBuf < esBytes.byteLength);
  tamperedMeta[metaPosInBuf] ^= 0x3c;
  const resBadMeta = probeEcoPackRandomAccessBounds(tamperedMeta, 0, "es", "", spyPlayerMod);
  assert.equal(resBadMeta.verified, false);
  assert.equal(resBadMeta.metaSha256Verified, false);
  assert.equal(wasmDecodeCalls, 0, "T-OBS-04: tampered meta_zstd must fail before WASM");

  // 2. T-OBS-04 Caso Adversario B: frame de GEN alterado 1 byte (SHA-256 síncrono bloquea ANTES de decode_ekpack_verse_in_place)
  wasmDecodeCalls = 0;
  const tamperedGenFrame = esBytes.slice();
  const genFrame = parsedEs.books[0];
  tamperedGenFrame[genFrame.frame_byte_offset + Math.floor(genFrame.frame_byte_len / 2)] ^= 0xa5;
  const resBadGen = probeEcoPackRandomAccessBounds(tamperedGenFrame, 0, "es", "", spyPlayerMod);
  assert.equal(resBadGen.verified, false);
  assert.equal(resBadGen.payloadSha256Verified, false);
  assert.equal(resBadGen.crcVerified, false);
  assert.equal(wasmDecodeCalls, 0, "T-OBS-04: tampered frame must NEVER invoke decode_ekpack_verse_in_place");

  // 3. T-OBS-04 Caso Adversario C: permutación/corrupción ligada a bookIdx específico (REV ord) rechazada pre-WASM
  wasmDecodeCalls = 0;
  const tamperedRevFrame = esBytes.slice();
  tamperedRevFrame[revBook.frame_byte_offset + Math.floor(revBook.frame_byte_len / 2)] ^= 0x55;
  const resBadRev = probeEcoPackRandomAccessBounds(
    tamperedRevFrame,
    revBook.first_verse_ord,
    "es",
    "",
    spyPlayerMod,
  );
  assert.equal(resBadRev.verified, false);
  assert.equal(resBadRev.payloadSha256Verified, false);
  assert.equal(wasmDecodeCalls, 0, "T-OBS-04: altered bookIdx frame must NEVER reach WASM decoder");

  // 4. V2L-C1 (A10): firma ausente o no hidratada DEBE fallar cerrado ("false" / REJECTED, nunca "pending")
  const offlineMesh = await import("../../web/mostrador/offline_mesh.js");
  const savedManifest = offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.map((p) => ({ ...p }));
  try {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.forEach((p) => {
      p.ed25519SignatureHex = "";
      p.signingMessage = "";
      p.signatureStatus = "unverified_manifest";
    });
    const statusEl = {
      innerHTML: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    const pendingDoc = {
      getElementById: (id) => (id === "editorialAuditStatusPanel" ? statusEl : null),
    };
    hydrateShareAndAuditDrawerPanel({
      state: { lang: "es", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
      dataLayer: {},
      targetDoc: pendingDoc,
      getEl: (id, d = pendingDoc) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    assert.equal(statusEl.getAttribute("data-ed25519-verified"), "false");
    assert.match(statusEl.innerHTML, /(?:⛔ Ed25519 REJECTED|⛔ Verificación local fallida|⛔ Local verification failed)/);
    assert.doesNotMatch(statusEl.innerHTML, /⏳ Ed25519 PENDING/);
  } finally {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.length = 0;
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.push(...savedManifest);
  }
});

test("SLICE_EKO_V2LC_A09_A10_wasm_authenticate_then_decompress_rejects_1bit_tamper", async () => {
  const { parseEkpackContainerJs } = await import("../../web/mostrador/offline_mesh.js");
  const webPack = path.join(WEB_DIR, "data", "packs", "es.ekpack");
  const esBytes = new Uint8Array(fs.readFileSync(fs.existsSync(webPack) ? webPack : path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const playerWasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(playerWasmBytes), {}).exports;
  const parsedEs = parseEkpackContainerJs(esBytes, playerExports);
  assert.equal(parsedEs.books.length, 66);

  const dv = new DataView(esBytes.buffer, esBytes.byteOffset, esBytes.byteLength);
  const f0Off = dv.getUint32(12, true);
  const hasEv3 =
    esBytes[f0Off] === 0x45 &&
    esBytes[f0Off + 1] === 0x56 &&
    esBytes[f0Off + 2] === 0x33 &&
    esBytes[f0Off + 3] === 0x01;
  const f0Base = f0Off + (hasEv3 ? 171 : 0);
  const actualF0Len = dv.getUint32(f0Base, true);
  const symOff = f0Base + 4 + actualF0Len;
  const symZstdLen = dv.getUint32(symOff, true);
  const metaOff = symOff + 4 + symZstdLen;
  const metaZstdLen = dv.getUint32(metaOff, true);
  assert.ok(symZstdLen > 8 && metaZstdLen > 8);

  const callDecodeOrd0 = (packSlice) => {
    const outCap = 16 * 1024;
    const pPtr = playerExports.wasm_alloc(packSlice.byteLength);
    const oPtr = playerExports.wasm_alloc(outCap);
    try {
      new Uint8Array(playerExports.memory.buffer, pPtr, packSlice.byteLength).set(packSlice);
      const rc = playerExports.decode_ekpack_verse_in_place(pPtr, packSlice.byteLength, 0, oPtr, outCap);
      const text = rc > 0
        ? new TextDecoder().decode(new Uint8Array(playerExports.memory.buffer, oPtr, rc))
        : "";
      return { rc, text };
    } finally {
      playerExports.wasm_free(oPtr, outCap);
      playerExports.wasm_free(pPtr, packSlice.byteLength);
    }
  };

  const valid = callDecodeOrd0(esBytes);
  assert.ok(valid.rc > 0, `Expected valid WASM decode rc > 0, got ${valid.rc}`);
  assert.match(valid.text, /^GEN\.1\.1\t/);

  const flipCases = [
    ["meta_zstd", metaOff + 4 + Math.floor(metaZstdLen / 2)],
    ["sym_zstd", symOff + 4 + Math.floor(symZstdLen / 2)],
    ["b_slice", parsedEs.books[0].frame_byte_offset + Math.floor(parsedEs.books[0].frame_byte_len / 2)],
  ];
  for (const [label, offset] of flipCases) {
    const mutated = esBytes.slice();
    mutated[offset] ^= 0x01;
    const res = callDecodeOrd0(mutated);
    assert.ok(res.rc < 0, `WASM Authenticate-then-Decompress must reject 1-bit flip in ${label}, got rc=${res.rc}`);
  }
});

test("S_HIG17_A01_drawer_share_accepts_verified_frame0_header_without_manifest_sig_and_fails_closed_on_tamper", async () => {
  const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
  const offlineMesh = await import("../../web/mostrador/offline_mesh.js");
  const savedManifest = offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.map((p) => ({ ...p }));
  try {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.forEach((p) => {
      p.ed25519SignatureHex = "";
      p.signingMessage = "";
      p.signatureStatus = "unverified_manifest";
    });
    const statusEl = {
      innerHTML: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    const fakeDoc = {
      getElementById: (id) => (id === "editorialAuditStatusPanel" ? statusEl : null),
    };
    hydrateShareAndAuditDrawerPanel({
      state: { lang: "pol", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
      dataLayer: {
        resolvePackHeaderInfo: async (langCode) => ({
          relPack: `packs/${langCode}.ekpack`,
          hdr: { lang: langCode, books: [] },
          ev3: { signatureHex: "ab".repeat(64) },
        }),
      },
      targetDoc: fakeDoc,
      getEl: (id, d = fakeDoc) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    await new Promise((r) => setTimeout(r, 20));
    assert.equal(statusEl.getAttribute("data-ed25519-verified"), "true");
    assert.doesNotMatch(statusEl.innerHTML, /(?:⛔ Ed25519 REJECTED|⛔ Verificación local fallida|⛔ Local verification failed)/);

    // Fail-closed si Frame 0 reporta manipulacion
    const badStatusEl = {
      innerHTML: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    const badDoc = {
      getElementById: (id) => (id === "editorialAuditStatusPanel" ? badStatusEl : null),
    };
    hydrateShareAndAuditDrawerPanel({
      state: { lang: "pol", uiLocale: "es", book: "GEN", chapter: 1, verse: 1 },
      dataLayer: {
        resolvePackHeaderInfo: async () => ({ ed25519Invalid: true, reason: "EKPACK_ED25519_PRE_ZSTD_REJECTED" }),
      },
      targetDoc: badDoc,
      getEl: (id, d = badDoc) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    await new Promise((r) => setTimeout(r, 20));
    assert.equal(badStatusEl.getAttribute("data-ed25519-verified"), "false");
    assert.match(badStatusEl.innerHTML, /(?:⛔ Ed25519 REJECTED|⛔ Verificación local fallida|⛔ Local verification failed)/);
  } finally {
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.length = 0;
    offlineMesh.CANONICAL_ECO_PACKS_MANIFEST.push(...savedManifest);
  }
});
