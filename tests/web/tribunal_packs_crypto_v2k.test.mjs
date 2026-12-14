// ============================================================================
// tests/web/tribunal_packs_crypto_v2k.test.mjs — MR-Crypto Metamorphic Suite (`D13-V2K+`)
// Verifies fail-closed rejection on 1-bit tamper across book frames, Frame 67,
// sym_zstd, EM2 books directory, HTTP 206 matrix_tier0 frames, and IDB overlays.
// ============================================================================

import assert from "node:assert/strict";
import { webcrypto } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const WEB_DIR = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web");

function createMockIndexedDb(backingMap) {
  return {
    open() {
      const req = { result: null, onupgradeneeded: null, onsuccess: null, onerror: null };
      queueMicrotask(() => {
        req.result = {
          objectStoreNames: { contains: () => true },
          createObjectStore() { },
          transaction() {
            const tx = {
              oncomplete: null,
              onerror: null,
              objectStore() {
                return {
                  put(val) {
                    const key = val.overlayKey || val.lang || val.fontKey;
                    backingMap.set(key, val);
                    const pReq = { result: key, onsuccess: null, onerror: null };
                    queueMicrotask(() => pReq.onsuccess && pReq.onsuccess());
                    return pReq;
                  },
                  get(k) {
                    const gReq = { result: backingMap.get(k) || null, onsuccess: null, onerror: null };
                    queueMicrotask(() => gReq.onsuccess && gReq.onsuccess());
                    return gReq;
                  },
                  getAll() {
                    const aReq = {
                      result: Array.from(backingMap.values()),
                      onsuccess: null,
                      onerror: null,
                    };
                    queueMicrotask(() => aReq.onsuccess && aReq.onsuccess());
                    return aReq;
                  },
                };
              },
            };
            queueMicrotask(() => tx.oncomplete && tx.oncomplete());
            return tx;
          },
          close() { },
        };
        if (req.onupgradeneeded) req.onupgradeneeded();
        if (req.onsuccess) req.onsuccess();
      });
      return req;
    },
  };
}

function createDiskRangeSource(overrideMap = {}) {
  return {
    async getJson(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      const fullPath = path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return JSON.parse(fs.readFileSync(fullPath, "utf8"));
    },
    async getBytes(relUrl) {
      const clean = relUrl.replace(/^\//, "");
      if (overrideMap[clean]) return overrideMap[clean];
      const fullPath = clean.startsWith("packs/")
        ? path.resolve(WEB_DIR, "..", clean)
        : path.join(WEB_DIR, clean);
      if (!fs.existsSync(fullPath)) return null;
      return new Uint8Array(fs.readFileSync(fullPath));
    },
    async getRangeBytes(relUrl, start, end) {
      const clean = relUrl.replace(/^\//, "");
      const resolvedPath = clean.startsWith("packs/")
        ? path.resolve(WEB_DIR, "..", clean)
        : path.join(WEB_DIR, clean);
      const buf = overrideMap[clean]
        ? overrideMap[clean]
        : fs.existsSync(resolvedPath)
          ? new Uint8Array(fs.readFileSync(resolvedPath))
          : null;
      if (!buf) return null;
      return buf.subarray(start, Math.min(buf.byteLength, end + 1));
    },
  };
}

function encodeRawZstdFrame(payloadBytes) {
  const n = payloadBytes.byteLength;
  const blkHdr = (n << 3) | 1;
  const out = new Uint8Array(9 + n);
  out[0] = 0x28;
  out[1] = 0xb5;
  out[2] = 0x2f;
  out[3] = 0xfd;
  out[4] = 0x00;
  out[5] = 0x00;
  out[6] = blkHdr & 0xff;
  out[7] = (blkHdr >>> 8) & 0xff;
  out[8] = (blkHdr >>> 16) & 0xff;
  out.set(payloadBytes, 9);
  return out;
}

test("MR_Crypto_SLICE_EKO_V2K_08_bit_flips_reject_before_idb_write_across_ekpack_sym_f67_matrix_and_overlays", async () => {
  const offlineMod = await import("../../web/mostrador/offline_mesh.js");
  const { createDataLayer, STATUS } = await import("../../web/mostrador/data_layer.js");
  const { validateWorkshopProposalInput, buildCommunityReviewBatch } = await import(
    "../../web/mostrador/workshop_inbox_client.js"
  );

  const esBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const matrixBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "data", "packs", "matrix_tier0.ekpack")),
  );
  const wasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const playerExports = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {}).exports;

  const { preamble, hdr, symZstdSlice } = offlineMod.parseEkpackFrame0UnverifiedLayout(
    esBytes,
    playerExports,
  );
  const parsedEs = offlineMod.parseEkpackContainerJs(esBytes, playerExports);
  assert.ok(parsedEs.books.length >= 66);
  assert.ok(parsedEs.intralang_rlz?.frame_sha256_hex, "Frame 67 must carry EM2 SHA-256");

  // 1. MR-Crypto: Flip 1 bit in Book frame, sym_zstd, Frame 67, and Frame 0 books dir -> 0 IDB writes
  const idbMap = new Map();
  const prevIdb = globalThis.indexedDB;
  globalThis.indexedDB = createMockIndexedDb(idbMap);
  offlineMod.STORED_ECO_PACKS.clear();

  try {
    // 1a. Book frame bit-flip
    const tamperedBook = esBytes.slice();
    tamperedBook[parsedEs.books[0].frame_byte_offset + parsedEs.books[0].frame_byte_len - 1] ^= 0x01;
    await assert.rejects(
      () =>
        offlineMod.commitVerifiedPackToIndexedDb(
          {
            lang: "es",
            packBytes: tamperedBook,
            expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedBook),
          },
          undefined,
          playerExports,
        ),
      /SHA256|MERKLE/i,
    );
    assert.equal(idbMap.size, 0);

    // 1b. sym_zstd bit-flip
    if (symZstdSlice && symZstdSlice.byteLength > 0) {
      const tamperedSym = esBytes.slice();
      const symOffset = esBytes.byteOffset + symZstdSlice.byteOffset;
      tamperedSym[symOffset + symZstdSlice.byteLength - 1] ^= 0x01;
      await assert.rejects(
        () =>
          offlineMod.commitVerifiedPackToIndexedDb(
            {
              lang: "es",
              packBytes: tamperedSym,
              expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedSym),
            },
            undefined,
            playerExports,
          ),
        /ERR_SYM_ZSTD_SHA256_MISMATCH|Ed25519 RFC 8032 signature invalid/,
      );
      assert.equal(idbMap.size, 0);
    }

    // 1c. Frame 67 bit-flip (commitVerifiedPackToIndexedDb + HTTP 206 es-1909)
    const tamperedF67 = esBytes.slice();
    const f67Off = Number(parsedEs.intralang_rlz.frame_byte_offset);
    const f67Len = Number(parsedEs.intralang_rlz.frame_byte_len);
    tamperedF67[f67Off + f67Len - 1] ^= 0x01;
    await assert.rejects(
      () =>
        offlineMod.commitVerifiedPackToIndexedDb(
          {
            lang: "es",
            packBytes: tamperedF67,
            expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedF67),
          },
          undefined,
          playerExports,
        ),
      /ERR_FRAME67_SHA256_MISMATCH|Ed25519 RFC 8032 signature invalid/,
    );
    assert.equal(idbMap.size, 0);

    const f67Layer = createDataLayer({
      source: createDiskRangeSource({ "packs/es.ekpack": tamperedF67 }),
    });
    const rlzRes = await f67Layer.loadChapter({ lang: "es-1909", book: "GEN", chapter: 1 });
    assert.equal(rlzRes.status, STATUS.UNAVAILABLE);

    // 1d. Mutate `EXO` -> `LEV` inside Frame 0 Raw_Block keeping EV3 header + signature (rejected pre-Zstd!)
    const f0Off = preamble.frame0Offset;
    const f0Cap = preamble.frame0ByteLen;
    const hasEv3 =
      esBytes[f0Off] === 0x45 &&
      esBytes[f0Off + 1] === 0x56 &&
      esBytes[f0Off + 2] === 0x33 &&
      esBytes[f0Off + 3] === 0x01;
    const f0Base = f0Off + (hasEv3 ? 171 : 0);
    const actualF0Len = new DataView(esBytes.buffer, esBytes.byteOffset + f0Base, 4).getUint32(0, true);
    const hdrJsonRaw = new TextDecoder().decode(
      offlineMod.decodeRfc8878RawZstdFrameJs(
        esBytes.subarray(f0Base + 4, f0Base + 4 + actualF0Len),
        playerExports,
      ),
    );
    const forgedHdrRaw = encodeRawZstdFrame(
      new TextEncoder().encode(hdrJsonRaw.replace('"EXO"', '"LEV"')),
    );
    const tailLen = f0Off + f0Cap - (f0Base + 4 + actualF0Len);
    if (4 + forgedHdrRaw.byteLength + tailLen <= f0Off + f0Cap - f0Base) {
      const tamperedDir = esBytes.slice();
      const tailSlice = esBytes.slice(f0Base + 4 + actualF0Len, f0Off + f0Cap);
      new DataView(tamperedDir.buffer, tamperedDir.byteOffset + f0Base, 4).setUint32(
        0,
        forgedHdrRaw.byteLength,
        true,
      );
      tamperedDir.set(forgedHdrRaw, f0Base + 4);
      const tailLimit = f0Off + f0Cap - (f0Base + 4 + forgedHdrRaw.byteLength);
      tamperedDir.set(tailSlice.subarray(0, tailLimit), f0Base + 4 + forgedHdrRaw.byteLength);
      await assert.rejects(
        () =>
          offlineMod.commitVerifiedPackToIndexedDb(
            {
              lang: "es",
              packBytes: tamperedDir,
              expectedCrc32: offlineMod.computeEcoPackCrc32Hex(tamperedDir),
            },
            undefined,
            playerExports,
          ),
        /ERR_BOOKS_DIR_SHA256_MISMATCH|Ed25519/,
      );
      assert.equal(idbMap.size, 0);
    }

    // 2. MR-Crypto on HTTP 206 matrix_tier0.ekpack (MAT chapter frame & dict_frame bit-flip)
    const mPre = offlineMod.parseEkpackPreamble32Js(matrixBytes);
    const mActualF0 = new DataView(
      matrixBytes.buffer,
      matrixBytes.byteOffset + mPre.frame0Offset,
      4,
    ).getUint32(0, true);
    const mHdr = JSON.parse(
      new TextDecoder().decode(
        offlineMod.decodeRfc8878RawZstdFrameJs(
          matrixBytes.subarray(mPre.frame0Offset + 4, mPre.frame0Offset + 4 + mActualF0),
          playerExports,
        ),
      ),
    );
    const matWin = mHdr.win_ranges.MAT[0];
    const tamperedMatrixChap = matrixBytes.slice();
    tamperedMatrixChap[Number(matWin[3]) + Number(matWin[2]) - 1] ^= 0x01;
    const matLayer = createDataLayer({
      source: createDiskRangeSource({ "data/packs/matrix_tier0.ekpack": tamperedMatrixChap }),
    });
    const matChapRes = await matLayer.loadChapterMatrix("MAT", 1);
    assert.equal(matChapRes.status, STATUS.UNAVAILABLE);

    const tamperedMatrixDict = matrixBytes.slice();
    tamperedMatrixDict[Number(mHdr.dict_frame[0]) + Number(mHdr.dict_frame[1]) - 1] ^= 0x01;
    const dictLayer = createDataLayer({
      source: createDiskRangeSource({ "data/packs/matrix_tier0.ekpack": tamperedMatrixDict }),
    });
    const dictRes = await dictLayer.loadChapterMatrix("MAT", 1);
    assert.equal(dictRes.status, STATUS.UNAVAILABLE);

    // 3. WSH1 privacy & intake validation (zero IndexedDB/localStorage private overlay mutation)
    const inboxClientSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "workshop_inbox_client.js"), "utf8");
    assert.equal(/\b(indexedDB|localStorage)\b/.test(inboxClientSrc), false);
    const badLink = validateWorkshopProposalInput({ oldText: "En el principio", newText: "Ver https://spam.invalid", uiLocale: "es" });
    assert.equal(badLink.ok, false);
    const badDelim = validateWorkshopProposalInput({ oldText: "En el principio", newText: "En (el principio", uiLocale: "es" });
    assert.equal(badDelim.ok, false);
    const cleanBatch = buildCommunityReviewBatch({
      lang: "es",
      uiLocale: "es",
      items: [{ kind: "approved", lang: "es", ref: "GEN.1.1", old_text: "En el principio" }],
    });
    assert.equal(cleanBatch.version, "ekovoz-batch-v1");
    assert.equal(cleanBatch.items.length, 1);

    // 4. T-OBS-V2LB-02 (1): mutación 1 byte en symZstdSlice rechazada por em2.symSha256Hex pre-WASM en probeEcoPackRandomAccessBounds
    if (symZstdSlice && symZstdSlice.byteLength > 0) {
      let wasmCalls = 0;
      const spyPlayer = {
        exports: {
          ...playerExports,
          decode_ekpack_verse_in_place(...args) {
            wasmCalls += 1;
            return playerExports.decode_ekpack_verse_in_place(...args);
          },
        },
      };
      const tamperedSymForProbe = esBytes.slice();
      const symPos = (esBytes.byteOffset + symZstdSlice.byteOffset) - esBytes.byteOffset + 1;
      tamperedSymForProbe[symPos] ^= 0x42;
      const probeBadSym = offlineMod.probeEcoPackRandomAccessBounds(
        tamperedSymForProbe,
        0,
        "es",
        "",
        spyPlayer,
      );
      assert.equal(probeBadSym.verified, false);
      assert.equal(probeBadSym.symSha256Verified, false);
      assert.equal(wasmCalls, 0, "T-OBS-V2LB-02: altered sym_zstd must fail synchronously before WASM");
    }

    // 4b. T-OBS-V2LB-02 (2): commitVerifiedPackToIndexedDb sin expectedCrc32 rechaza fail-closed
    await assert.rejects(
      () => offlineMod.commitVerifiedPackToIndexedDb({ lang: "es", packBytes: esBytes }),
      /ERR_MISSING_EXPECTED_CRC32/,
    );

    // 4c. T-OBS-V2LB-02 (3): importSneakernetBundleJson con payloadHex sustituido bajo firma ajena válida debe rechazar
    const validSn = offlineMod.exportSneakernetBundleJson({ lang: "es", packBytes: esBytes });
    const spoofedSn = JSON.parse(validSn);
    const otherBytes = new TextEncoder().encode("SPOOFED_PAYLOAD_NOT_SIGNED_BY_MANIFEST");
    spoofedSn.payloadHex = Array.from(otherBytes, (b) => b.toString(16).padStart(2, "0")).join("");
    spoofedSn.crc32Hex = offlineMod.computeEcoPackCrc32Hex(otherBytes);
    const spoofedRes = offlineMod.importSneakernetBundleJson(JSON.stringify(spoofedSn));
    assert.equal(spoofedRes.valid, false);
    assert.equal(spoofedRes.verified, false);

    // 4d. T-OBS-V2LB-02 (4): drawer_share.js con manifiesto hidratado sin firma muestra REJECTED, nunca "pending"
    const { hydrateShareAndAuditDrawerPanel } = await import("../../web/mostrador/drawer_share.js");
    const panelAttrs = {};
    const auditPanelEl = {
      innerHTML: "",
      setAttribute(k, v) { panelAttrs[k] = String(v); },
      getAttribute(k) { return panelAttrs[k] ?? null; },
    };
    hydrateShareAndAuditDrawerPanel({
      state: {
        lang: "es",
        uiLocale: "es",
        book: "GEN",
        chapter: 1,
        verse: 1,
        packManifestLoaded: true,
        packManifest: [{ lang: "es", file: "es.ekpack", signingMessage: "msg", ed25519SignatureHex: "" }],
      },
      dataLayer: {},
      targetDoc: { getElementById: (id) => (id === "editorialAuditStatusPanel" ? auditPanelEl : null) },
      getEl: (id, d) => d.getElementById(id),
      hydrateShareAndAuditDrawer: () => { },
    });
    assert.equal(auditPanelEl.getAttribute("data-ed25519-verified"), "false");
    assert.match(auditPanelEl.innerHTML, /(?:⛔ Ed25519 REJECTED|⛔ Verificación local fallida|⛔ Local verification failed)/);
    assert.doesNotMatch(auditPanelEl.innerHTML, /⏳ Ed25519 PENDING/);
  } finally {
    offlineMod.STORED_ECO_PACKS.clear();
    globalThis.indexedDB = prevIdb;
  }
});

test("SLICE_EKO_V2LEA_08_ev3_pre_zstd_rle_bomb_sym0_and_dev_rejection_tests", async () => {
  const codec = await import("../../web/mostrador/ekpack_binary_codec.js");
  const wasmBytes = new Uint8Array(
    fs.readFileSync(path.join(WEB_DIR, "wasm", "ekovoz_player_wasm.wasm")),
  );
  const rawExports = new WebAssembly.Instance(new WebAssembly.Module(wasmBytes), {}).exports;
  let zstdWasmCalls = 0;
  const spyWasm = {
    exports: {
      ...rawExports,
      decode_ekpack_zstd_frame_in_place(...args) {
        zstdWasmCalls += 1;
        return rawExports.decode_ekpack_zstd_frame_in_place(...args);
      },
    },
  };

  // 1. Zstd Window_Descriptor > 8 MiB (0x88 = 128 MiB) + RLE bomb (> maxOutBytes) rechazados ANTES de asignar
  const window128MibBomb = new Uint8Array([0x28, 0xb5, 0x2f, 0xfd, 0x00, 0x88, 0x01, 0x00, 0x00]);
  assert.throws(
    () => codec.decodeRfc8878RawZstdFrameJs(window128MibBomb, spyWasm, 64 * 1024),
    /ERR_ZSTD_WINDOW_EXCEEDS_8MIB/,
  );
  assert.equal(zstdWasmCalls, 0);

  const rleFcsBomb = new Uint8Array([0x28, 0xb5, 0x2f, 0xfd, 0xa0, 0x00, 0x00, 0x10, 0x00, 0x0b, 0x80, 0x00, 0x41]);
  assert.throws(
    () => codec.decodeRfc8878RawZstdFrameJs(rleFcsBomb, spyWasm, 1024),
    /ERR_ZSTD_OUTPUT_EXCEEDS_CAP/,
  );
  assert.equal(zstdWasmCalls, 0);

  // RLE block sin FCS explícito excediendo hardCap (16 KB RLE block vs cap 4096)
  const blkHdr16kRle = ((16384 << 3) | (1 << 1) | 1) >>> 0;
  const rleNoFcsBomb = new Uint8Array([
    0x28, 0xb5, 0x2f, 0xfd, 0x20, 0x00,
    blkHdr16kRle & 0xff, (blkHdr16kRle >>> 8) & 0xff, (blkHdr16kRle >>> 16) & 0xff, 0x41,
  ]);
  assert.throws(
    () => codec.decodeRfc8878RawZstdFrameJs(rleNoFcsBomb, null, 4096),
    /ERR_ZSTD_OUTPUT_EXCEEDS_CAP/,
  );

  // 2. Corrupción EV3 pre-Zstd (unicode_block_base, book_epistemic_tiers, DEV_TEST flag, sym_zstd_len=0, RLE payload)
  const esBytes = new Uint8Array(fs.readFileSync(path.resolve(WEB_DIR, "..", "packs", "es.ekpack")));
  const dv = new DataView(esBytes.buffer, esBytes.byteOffset, esBytes.byteLength);
  const f0Off = dv.getUint32(12, true);
  assert.equal(new TextDecoder().decode(esBytes.subarray(f0Off, f0Off + 4)), "EV3\x01");

  const valid = codec.parseAndVerifyEkpackV3PreDecompressSync(esBytes, {
    expectedLang: "es",
    wasmPlayerMod: rawExports,
  });
  assert.equal(valid.hdr.books.length, 66);

  // 2a. Mutar unicode_block_base (EV3[22]) o book_epistemic_tiers (EV3[26]) bloquea ANTES de Zstd
  for (const fieldOff of [f0Off + 22, f0Off + 26, f0Off + 107]) {
    zstdWasmCalls = 0;
    const tampered = esBytes.slice();
    tampered[fieldOff] ^= 0x01;
    assert.throws(
      () =>
        codec.parseAndVerifyEkpackV3PreDecompressSync(tampered, {
          expectedLang: "es",
          wasmPlayerMod: spyWasm,
        }),
      /Ed25519 RFC 8032 signature invalid/,
    );
    await assert.rejects(
      () =>
        codec.parseAndVerifyEkpackV3PreDecompressAsync(tampered, {
          expectedLang: "es",
          wasmPlayerMod: spyWasm,
        }),
      /Ed25519 RFC 8032 signature invalid/,
    );
    assert.equal(zstdWasmCalls, 0, "Tampered EV3 field must never invoke Zstd WASM");
  }

  // 2b. Bandera EV3_FLAG_DEV_TEST (0x02) rechazada en ruta de producción
  const devFlagged = esBytes.slice();
  devFlagged[f0Off + 4] |= 0x02;
  assert.throws(
    () =>
      codec.parseAndVerifyEkpackV3PreDecompressSync(devFlagged, {
        expectedLang: "es",
        wasmPlayerMod: spyWasm,
      }),
    /ERR_DEV_TEST_SIGNATURE_FORBIDDEN/,
  );

  // 2c. Abuso sym_zstd_len == 0 conservando firma de producción rechazado antes de Zstd
  const symZeroForged = esBytes.slice();
  const f0Zlen = dv.getUint32(f0Off + 171, true);
  new DataView(symZeroForged.buffer, symZeroForged.byteOffset + f0Off + 171 + 4 + f0Zlen, 4).setUint32(
    0,
    0,
    true,
  );
  zstdWasmCalls = 0;
  assert.throws(
    () =>
      codec.parseAndVerifyEkpackV3PreDecompressSync(symZeroForged, {
        expectedLang: "es",
        wasmPlayerMod: spyWasm,
      }),
    /ERR_EV3_TRUNCATED|Ed25519 RFC 8032 signature invalid/,
  );
  assert.equal(zstdWasmCalls, 0);
});
