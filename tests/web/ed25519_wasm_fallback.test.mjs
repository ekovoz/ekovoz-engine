import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { verifyEd25519ManifestSignatureWebCrypto } from "../../web/mostrador/data_layer_wasm_codecs.js";
import { verifyLocalEkpackFileBuffer } from "../../web/datos/authenticity_lab.js";
import { parseEkpackPreamble32Js } from "../../web/shared/ekpack_codec.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE-EKO-B05: verifyEd25519ManifestSignatureWebCrypto falls back to WASM when crypto.subtle is undefined", async () => {
  const origCryptoDesc = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  Object.defineProperty(globalThis, "crypto", {
    value: {},
    configurable: true,
    writable: true,
  });

  let wasmCalls = 0;
  const fakeMemory = new WebAssembly.Memory({ initial: 1 });
  const mockWasm = {
    exports: {
      memory: fakeMemory,
      wasm_alloc: () => 16,
      wasm_free: () => {},
      verify_ed25519_compact_in_place: () => {
        wasmCalls += 1;
        return 1;
      },
    },
  };

  try {
    const ok = await verifyEd25519ManifestSignatureWebCrypto(
      "EKOVOZ_TEST_PAYLOAD",
      "aa".repeat(64),
      "bb".repeat(32),
      mockWasm,
    );
    assert.equal(ok, true);
    assert.equal(wasmCalls, 1, "Must invoke verify_ed25519_compact_in_place in 2-hop fallback");
  } finally {
    if (origCryptoDesc) {
      Object.defineProperty(globalThis, "crypto", origCryptoDesc);
    }
  }
});

test("SLICE-EKO-MA-A09: real WASM verify_ed25519_compact_in_place accepts intact es.ekpack and rejects 1-byte flip without crypto.subtle", async () => {
  const wasmBytes = fs.readFileSync(path.join(REPO_ROOT, "web", "wasm", "ekovoz_player_wasm.wasm"));
  const { instance } = await WebAssembly.instantiate(wasmBytes, {});
  const wasmMod = { exports: instance.exports };
  const esPack = new Uint8Array(fs.readFileSync(path.join(REPO_ROOT, "packs", "es.ekpack")));
  const pre = parseEkpackPreamble32Js(esPack);
  assert.ok(pre, "packs/es.ekpack must have a valid 32-byte preamble");

  const origCryptoDesc = Object.getOwnPropertyDescriptor(globalThis, "crypto");
  Object.defineProperty(globalThis, "crypto", { value: {}, configurable: true, writable: true });
  try {
    const okRes = verifyLocalEkpackFileBuffer(esPack, { wasmMod, uiLocale: "es" });
    assert.equal(okRes.valid, true, `Expected intact es.ekpack to verify: ${okRes.summary}`);
    assert.equal(okRes.ed25519Verified, true);

    // 1-byte flip inside signed EV3 Frame 0 payload
    const flippedPayload = new Uint8Array(esPack);
    flippedPayload[pre.frame0Offset + 180] ^= 0x01;
    const badPayload = verifyLocalEkpackFileBuffer(flippedPayload, { wasmMod, uiLocale: "es" });
    assert.equal(badPayload.valid, false, "1-byte flipped payload must be rejected fail-closed");
    assert.equal(badPayload.ed25519Verified, false);

    // 1-byte flip inside Ed25519 signature (EV3 offset 107..171)
    const flippedSig = new Uint8Array(esPack);
    flippedSig[pre.frame0Offset + 120] ^= 0x01;
    const badSig = verifyLocalEkpackFileBuffer(flippedSig, { wasmMod, uiLocale: "es" });
    assert.equal(badSig.valid, false, "1-byte flipped signature must be rejected fail-closed");
    assert.equal(badSig.ed25519Verified, false);

    // Missing WASM must fail closed (never rubber-stamp)
    const noWasm = verifyLocalEkpackFileBuffer(esPack, { wasmMod: null, uiLocale: "es" });
    assert.equal(noWasm.valid, false);
  } finally {
    if (origCryptoDesc) Object.defineProperty(globalThis, "crypto", origCryptoDesc);
  }
});
