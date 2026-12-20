// ============================================================================
// web/shared/ekpack_codec.js — Primitivas Binarias Compartidas L1 ∩ L2 (0 deps DOM/L1)
// Extracción D14 (`SLICE-AHIG26A-07`): SHA-256 FIPS 180-4, hex y parser 32B `.ekpack`.
// ============================================================================

export const EKPACK_SEEKABLE_MAGIC = 0x8f92eab1;
export const EKPACK_CODEC_FSST_ZSTD = 2;
export const SOVEREIGN_ED25519_PUBLIC_KEY_HEX =
  "732d4addac0c02806e2ef0812aec10099d336277fe974af788b07dd5f0e9c195";
const EKPACK_EV3_HEADER_LEN = 171;
const EKPACK_EV3_FLAG_HAS_FRAME67 = 0x01;
const EKPACK_EV3_FLAG_DEV_TEST = 0x02;

const SHA256_K = new Uint32Array([
  0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
  0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
  0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
  0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
  0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
  0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
  0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
  0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]);

export function sha256BytesSyncPureJs(inputBytes) {
  const data = inputBytes instanceof Uint8Array ? inputBytes : new Uint8Array(inputBytes || []);
  const bitLenHi = Math.floor((data.byteLength * 8) / 0x100000000);
  const bitLenLo = (data.byteLength * 8) >>> 0;
  const padLen = (data.byteLength + 9 + 63) & ~63;
  const padded = new Uint8Array(padLen);
  padded.set(data);
  padded[data.byteLength] = 0x80;
  const dv = new DataView(padded.buffer);
  dv.setUint32(padLen - 8, bitLenHi >>> 0, false);
  dv.setUint32(padLen - 4, bitLenLo >>> 0, false);

  let h0 = 0x6a09e667;
  let h1 = 0xbb67ae85;
  let h2 = 0x3c6ef372;
  let h3 = 0xa54ff53a;
  let h4 = 0x510e527f;
  let h5 = 0x9b05688c;
  let h6 = 0x1f83d9ab;
  let h7 = 0x5be0cd19;
  const w = new Uint32Array(64);
  const rotr = (x, n) => (x >>> n) | (x << (32 - n));

  for (let off = 0; off < padLen; off += 64) {
    for (let i = 0; i < 16; i += 1) w[i] = dv.getUint32(off + i * 4, false);
    for (let i = 16; i < 64; i += 1) {
      const s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >>> 3);
      const s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >>> 10);
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) >>> 0;
    }
    let a = h0;
    let b = h1;
    let c = h2;
    let d = h3;
    let e = h4;
    let f = h5;
    let g = h6;
    let h = h7;
    for (let i = 0; i < 64; i += 1) {
      const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
      const ch = (e & f) ^ (~e & g);
      const temp1 = (h + S1 + ch + SHA256_K[i] + w[i]) >>> 0;
      const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
      const maj = (a & b) ^ (a & c) ^ (b & c);
      const temp2 = (S0 + maj) >>> 0;
      h = g;
      g = f;
      f = e;
      e = (d + temp1) >>> 0;
      d = c;
      c = b;
      b = a;
      a = (temp1 + temp2) >>> 0;
    }
    h0 = (h0 + a) >>> 0;
    h1 = (h1 + b) >>> 0;
    h2 = (h2 + c) >>> 0;
    h3 = (h3 + d) >>> 0;
    h4 = (h4 + e) >>> 0;
    h5 = (h5 + f) >>> 0;
    h6 = (h6 + g) >>> 0;
    h7 = (h7 + h) >>> 0;
  }
  const out = new Uint8Array(32);
  const odv = new DataView(out.buffer);
  odv.setUint32(0, h0, false);
  odv.setUint32(4, h1, false);
  odv.setUint32(8, h2, false);
  odv.setUint32(12, h3, false);
  odv.setUint32(16, h4, false);
  odv.setUint32(20, h5, false);
  odv.setUint32(24, h6, false);
  odv.setUint32(28, h7, false);
  return out;
}

export function bytesToHexLower(bytes) {
  let s = "";
  for (let i = 0; i < bytes.byteLength; i += 1) {
    s += bytes[i].toString(16).padStart(2, "0");
  }
  return s;
}

export async function computeSha256HexWebCrypto(inputBytes) {
  const src = inputBytes instanceof Uint8Array ? inputBytes : new Uint8Array(inputBytes || []);
  if (typeof globalThis.crypto !== "undefined" && globalThis.crypto?.subtle?.digest) {
    try {
      const ab = await globalThis.crypto.subtle.digest("SHA-256", src);
      return bytesToHexLower(new Uint8Array(ab));
    } catch {
      // Fallback determinista RFC 6234
    }
  }
  return bytesToHexLower(sha256BytesSyncPureJs(src));
}

export function parseEkpackPreamble32Js(bytes) {
  if (!(bytes instanceof Uint8Array) || bytes.byteLength < 32) return null;
  const view = new DataView(bytes.buffer, bytes.byteOffset, 32);
  const magic = view.getUint32(0, true);
  if (magic !== EKPACK_SEEKABLE_MAGIC) return null;
  const version = view.getUint16(4, true);
  if (version !== 1) return null;
  const codecId = bytes[6];
  if (codecId !== EKPACK_CODEC_FSST_ZSTD) return null;
  return {
    magic,
    version,
    codecId,
    flags: view.getUint16(8, true),
    bookCount: view.getUint16(10, true),
    frame0Offset: view.getUint32(12, true),
    frame0ByteLen: view.getUint32(16, true),
    totalVerses: view.getUint32(20, true),
    totalFileBytes: Number(view.getBigUint64(24, true)),
  };
}

let cachedWorkerWasmExports = null;
const CONTOUR_PENDING_BY_WORKER = new WeakMap();
const CONTOUR_HOOKED_WORKERS = new WeakSet();
let nextContourRpcSeq = 0;

function makeContourAbortError(message = "Glyph contour RPC aborted") {
  const err = new Error(message);
  err.name = "AbortError";
  return err;
}

function getPendingSetForWorker(worker) {
  let set = CONTOUR_PENDING_BY_WORKER.get(worker);
  if (!set) {
    set = new Set();
    CONTOUR_PENDING_BY_WORKER.set(worker, set);
  }
  if (!CONTOUR_HOOKED_WORKERS.has(worker) && typeof worker.terminate === "function") {
    CONTOUR_HOOKED_WORKERS.add(worker);
    const origTerminate = worker.terminate.bind(worker);
    worker.terminate = function wrappedTerminate(...args) {
      for (const rejectPending of [...set]) {
        rejectPending(makeContourAbortError("Worker terminated during glyph contour RPC"));
      }
      set.clear();
      return origTerminate(...args);
    };
  }
  return set;
}

export function getOrInitWorkerWasmExportsSync(wasmBytes = null) {
  if (!cachedWorkerWasmExports && wasmBytes instanceof Uint8Array && wasmBytes.byteLength > 8) {
    const mod = new WebAssembly.Module(wasmBytes);
    cachedWorkerWasmExports = new WebAssembly.Instance(mod, {}).exports;
  }
  return cachedWorkerWasmExports;
}

export function extractGlyphContoursWithWorkerWasm(
  fontBytes,
  codepoint,
  wasmBytesOverride = null,
) {
  if (!(fontBytes instanceof Uint8Array) || fontBytes.byteLength < 64) return null;
  if (!cachedWorkerWasmExports && wasmBytesOverride instanceof Uint8Array && wasmBytesOverride.byteLength > 8) {
    const mod = new WebAssembly.Module(wasmBytesOverride);
    cachedWorkerWasmExports = new WebAssembly.Instance(mod, {}).exports;
  }
  const wasmExports = cachedWorkerWasmExports;
  if (
    !wasmExports ||
    !wasmExports.memory ||
    typeof wasmExports.wasm_alloc !== "function" ||
    typeof wasmExports.wasm_free !== "function" ||
    typeof wasmExports.wasm_extract_glyph_contours_f32 !== "function"
  ) {
    return null;
  }
  const fLen = fontBytes.byteLength;
  const outCap = 32768;
  const fPtr = wasmExports.wasm_alloc(fLen) >>> 0;
  const outPtr = wasmExports.wasm_alloc(outCap) >>> 0;
  if (!fPtr || !outPtr || outPtr < 4096) {
    if (fPtr) wasmExports.wasm_free(fPtr, fLen);
    if (outPtr) wasmExports.wasm_free(outPtr, outCap);
    return null;
  }
  try {
    new Uint8Array(wasmExports.memory.buffer, fPtr, fLen).set(fontBytes);
    const written = wasmExports.wasm_extract_glyph_contours_f32(
      fPtr,
      fLen,
      Number(codepoint) >>> 0,
      outPtr,
      outCap,
    );
    if (written < 32) return null;
    const raw = new Uint8Array(written);
    raw.set(new Uint8Array(wasmExports.memory.buffer, outPtr, written));
    return raw;
  } finally {
    wasmExports.wasm_free(fPtr, fLen);
    wasmExports.wasm_free(outPtr, outCap);
  }
}

export function dispatchGlyphContoursWorkerRpc(
  worker,
  {
    fontBytes = null,
    codepoint = 65,
    wasmBytes = null,
    reqId = "",
    timeoutMs = 6000,
    signal = null,
  } = {},
) {
  if (signal?.aborted) {
    return Promise.reject(makeContourAbortError("Signal already aborted"));
  }
  if (!worker || typeof worker.postMessage !== "function" || typeof worker.addEventListener !== "function") {
    return Promise.reject(new Error("WASM_CONTOUR_WORKER_UNAVAILABLE"));
  }
  const rpcId = String(reqId || `contour-${++nextContourRpcSeq}-${Date.now()}`);
  const pendingSet = getPendingSetForWorker(worker);

  return new Promise((resolve, reject) => {
    let settled = false;
    let timer = null;

    const cleanup = () => {
      if (timer !== null) {
        clearTimeout(timer);
        timer = null;
      }
      pendingSet.delete(failWithError);
      worker.removeEventListener?.("message", onMessage);
      worker.removeEventListener?.("error", onError);
      signal?.removeEventListener?.("abort", onAbort);
    };

    const failWithError = (err) => {
      if (settled) return;
      settled = true;
      cleanup();
      reject(err instanceof Error ? err : new Error(String(err || "Worker RPC failed")));
    };

    const onAbort = () => failWithError(makeContourAbortError("Aborted by caller"));
    const onError = (ev) => failWithError(new Error(ev?.message || "Worker error during glyph contour extraction"));
    const onMessage = (ev) => {
      const msg = ev?.data || {};
      if (String(msg.reqId || "") !== rpcId) return;
      if (msg.type === "glyph-contours-ready" && msg.f32Buffer instanceof ArrayBuffer) {
        if (settled) return;
        settled = true;
        cleanup();
        resolve({
          mode: "wasm-contours",
          reqId: rpcId,
          f32Buffer: msg.f32Buffer,
          contourBytes: new Uint8Array(msg.f32Buffer),
          byteLength: Number(msg.byteLength) || msg.f32Buffer.byteLength,
        });
      } else if (msg.type === "tanda-error" || msg.type === "glyph-contours-error") {
        failWithError(new Error(msg.error || "Worker contour extraction failed"));
      }
    };

    pendingSet.add(failWithError);
    worker.addEventListener("message", onMessage);
    worker.addEventListener("error", onError);
    signal?.addEventListener?.("abort", onAbort, { once: true });
    if (Number.isFinite(timeoutMs) && timeoutMs > 0) {
      timer = setTimeout(() => failWithError(new Error(`WASM_CONTOUR_RPC_TIMEOUT (${timeoutMs}ms)`)), timeoutMs);
    }

    const cleanFont = fontBytes instanceof Uint8Array ? new Uint8Array(fontBytes) : null;
    const cleanWasm = wasmBytes instanceof Uint8Array ? new Uint8Array(wasmBytes) : null;
    const transfer = [];
    if (cleanFont?.buffer) transfer.push(cleanFont.buffer);
    if (cleanWasm?.buffer) transfer.push(cleanWasm.buffer);
    worker.postMessage(
      {
        type: "EXTRACT_GLYPH_CONTOURS",
        reqId: rpcId,
        codepoint: Number(codepoint) >>> 0 || 65,
        fontBytes: cleanFont,
        wasmBytes: cleanWasm,
      },
      transfer,
    );
  });
}

function hexToFixedBytesShared(hexOrBytes, expectedBytes) {
  if (hexOrBytes instanceof Uint8Array) {
    return hexOrBytes.byteLength === expectedBytes ? hexOrBytes : null;
  }
  const clean = String(hexOrBytes ?? "").trim();
  if (clean.length !== expectedBytes * 2) return null;
  const out = new Uint8Array(expectedBytes);
  for (let i = 0; i < expectedBytes; i += 1) {
    const hi = clean.charCodeAt(i * 2);
    const lo = clean.charCodeAt(i * 2 + 1);
    const hn = hi >= 48 && hi <= 57 ? hi - 48 : hi >= 97 && hi <= 102 ? hi - 87 : hi >= 65 && hi <= 70 ? hi - 55 : -1;
    const ln = lo >= 48 && lo <= 57 ? lo - 48 : lo >= 97 && lo <= 102 ? lo - 87 : lo >= 65 && lo <= 70 ? lo - 55 : -1;
    if (hn < 0 || ln < 0) return null;
    out[i] = (hn << 4) | ln;
  }
  return out;
}

/**
 * Parses EV3 signed envelope at Frame 0 and returns the canonical 219-byte signing message
 * plus raw 64-byte signature, without trusting any key embedded in the payload (swarrm-verify pattern).
 */
export function parseEv3HeaderAndSigningPayload219(bytes, preamble = null) {
  const u8 = bytes instanceof Uint8Array ? bytes : new Uint8Array(bytes || []);
  const pre = preamble || parseEkpackPreamble32Js(u8);
  if (!pre) return { ok: false, reason: "invalid-preamble" };
  const f0End = pre.frame0Offset + pre.frame0ByteLen;
  if (pre.frame0Offset < 32 || f0End > u8.byteLength || pre.frame0ByteLen < EKPACK_EV3_HEADER_LEN + 12) {
    return { ok: false, reason: "truncated-frame0" };
  }
  const env = u8.subarray(pre.frame0Offset, f0End);
  if (env[0] !== 0x45 || env[1] !== 0x56 || env[2] !== 0x33 || env[3] !== 0x01) {
    return { ok: false, reason: "missing-ev3-envelope" };
  }
  const flagsV3 = env[4];
  if ((flagsV3 & ~(EKPACK_EV3_FLAG_HAS_FRAME67 | EKPACK_EV3_FLAG_DEV_TEST)) !== 0) {
    return { ok: false, reason: "invalid-ev3-flags" };
  }
  const isDevTest = (flagsV3 & EKPACK_EV3_FLAG_DEV_TEST) !== 0;
  const langLen = env[5];
  if (langLen === 0 || langLen > 16) return { ok: false, reason: "invalid-lang-len" };
  const langPadded16 = env.subarray(6, 22);
  for (let i = langLen; i < 16; i += 1) {
    if (langPadded16[i] !== 0) return { ok: false, reason: "invalid-lang-padding" };
  }
  const dv = new DataView(env.buffer, env.byteOffset, env.byteLength);
  const unicodeBlockBase = dv.getUint32(22, true);
  const bookEpistemicTiers17 = env.subarray(26, 43);
  const merkleRoot32 = env.subarray(43, 75);
  const frame67Sha32 = env.subarray(75, 107);
  const signature64 = env.subarray(107, 171);

  let pos = EKPACK_EV3_HEADER_LEN;
  if (pos + 4 > env.byteLength) return { ok: false, reason: "truncated-f0-len" };
  const f0ZstdLen = dv.getUint32(pos, true);
  pos += 4;
  if (f0ZstdLen === 0 || pos + f0ZstdLen > env.byteLength) return { ok: false, reason: "truncated-f0-slice" };
  const f0ZstdSlice = env.subarray(pos, pos + f0ZstdLen);
  pos += f0ZstdLen;

  if (pos + 4 > env.byteLength) return { ok: false, reason: "truncated-sym-len" };
  const symZstdLen = dv.getUint32(pos, true);
  pos += 4;
  if (pos + symZstdLen > env.byteLength) return { ok: false, reason: "truncated-sym-slice" };
  const symZstdSlice = env.subarray(pos, pos + symZstdLen);
  pos += symZstdLen;

  if (pos + 4 > env.byteLength) return { ok: false, reason: "truncated-meta-len" };
  const metaZstdLen = dv.getUint32(pos, true);
  pos += 4;
  if (metaZstdLen === 0 || pos + metaZstdLen > env.byteLength) return { ok: false, reason: "truncated-meta-slice" };
  const metaZstdSlice = env.subarray(pos, pos + metaZstdLen);

  const f0Sha = sha256BytesSyncPureJs(f0ZstdSlice);
  const symSha = sha256BytesSyncPureJs(symZstdSlice);
  const metaSha = sha256BytesSyncPureJs(metaZstdSlice);
  const domain = isDevTest ? "EKPACK-V3-DEV-TEST:" : "EKPACK-V3-MANIFEST:";
  const signingPayload219 = new Uint8Array(219);
  signingPayload219.set(new TextEncoder().encode(domain), 0);
  signingPayload219[19] = pre.codecId & 0xff;
  signingPayload219[20] = flagsV3 & 0xff;
  signingPayload219[21] = langLen & 0xff;
  signingPayload219.set(langPadded16, 22);
  new DataView(signingPayload219.buffer).setUint32(38, unicodeBlockBase >>> 0, true);
  signingPayload219.set(bookEpistemicTiers17, 42);
  signingPayload219.set(f0Sha, 59);
  signingPayload219.set(symSha, 91);
  signingPayload219.set(metaSha, 123);
  signingPayload219.set(merkleRoot32, 155);
  signingPayload219.set(frame67Sha32, 187);

  return {
    ok: true,
    isDevTest,
    langCode: new TextDecoder("utf-8", { fatal: false }).decode(langPadded16.subarray(0, langLen)),
    signature64,
    signingPayload219,
  };
}

/**
 * Total, fail-closed Ed25519 verification via `verify_ed25519_compact_in_place` WASM export.
 * Works offline / LAN / HTTP (R3-R5) where `crypto.subtle` is undefined.
 */
export function verifyEd25519ViaWasmCompact(pkHexOrBytes, msgBytes, sigHexOrBytes, wasmMod) {
  const exports = wasmMod?.exports || wasmMod || null;
  if (!exports || !exports.memory || typeof exports.verify_ed25519_compact_in_place !== "function") {
    return null;
  }
  const pkBytes = hexToFixedBytesShared(pkHexOrBytes, 32);
  const sigBytes = hexToFixedBytesShared(sigHexOrBytes, 64);
  if (!pkBytes || !sigBytes || !(msgBytes instanceof Uint8Array)) return false;
  const allocFn = typeof exports.wasm_alloc === "function" ? exports.wasm_alloc : null;
  const freeFn = typeof exports.wasm_free === "function" ? exports.wasm_free : null;
  if (!allocFn) return null;
  const total = 32 + 64 + msgBytes.byteLength;
  let basePtr = 0;
  try {
    basePtr = allocFn(total) >>> 0;
    const mem = new Uint8Array(exports.memory.buffer);
    if (!basePtr || basePtr + total > mem.byteLength) return false;
    mem.set(pkBytes, basePtr);
    mem.set(sigBytes, basePtr + 32);
    if (msgBytes.byteLength > 0) mem.set(msgBytes, basePtr + 96);
    const rc = exports.verify_ed25519_compact_in_place(basePtr, basePtr + 96, msgBytes.byteLength, basePtr + 32);
    return rc === 1;
  } catch {
    return false;
  } finally {
    if (freeFn && basePtr) {
      try { freeFn(basePtr, total); } catch { /* ignore */ }
    }
  }
}
