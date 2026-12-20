import test from "node:test";
import assert from "node:assert/strict";
import { verifyEd25519ManifestSignatureWebCrypto } from "../../web/mostrador/data_layer_wasm_codecs.js";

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
