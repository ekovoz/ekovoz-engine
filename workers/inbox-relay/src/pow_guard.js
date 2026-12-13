// ============================================================================
// workers/inbox-relay/src/pow_guard.js — Micro-PoW SHA-256 Ligado al Payload
// Kernel puro Zero-Network · Sin cookies · Inmune a CGNAT (mCaptcha ACM 2024)
// ============================================================================

export const POW_PREFIX = "ekovoz-pow-v1";
export const DEFAULT_POW_BITS = 12;
export const DEFAULT_POW_SKEW_MS = 300000;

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

function sha256FallbackHex(str) {
  const bytes = new TextEncoder().encode(String(str ?? ""));
  const bitLen = bytes.length * 8;
  const padLen = ((bytes.length + 9 + 63) >> 6) << 6;
  const buf = new Uint8Array(padLen);
  buf.set(bytes);
  buf[bytes.length] = 0x80;
  const dv = new DataView(buf.buffer);
  dv.setUint32(padLen - 8, Math.floor(bitLen / 0x100000000), false);
  dv.setUint32(padLen - 4, bitLen >>> 0, false);

  let h0 = 0x6a09e667, h1 = 0xbb67ae85, h2 = 0x3c6ef372, h3 = 0xa54ff53a;
  let h4 = 0x510e527f, h5 = 0x9b05688c, h6 = 0x1f83d9ab, h7 = 0x5be0cd19;
  const w = new Uint32Array(64);
  const rotr = (v, n) => (v >>> n) | (v << (32 - n));

  for (let off = 0; off < padLen; off += 64) {
    for (let i = 0; i < 16; i += 1) w[i] = dv.getUint32(off + i * 4, false);
    for (let i = 16; i < 64; i += 1) {
      const s0 = rotr(w[i - 15], 7) ^ rotr(w[i - 15], 18) ^ (w[i - 15] >>> 3);
      const s1 = rotr(w[i - 2], 17) ^ rotr(w[i - 2], 19) ^ (w[i - 2] >>> 10);
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) >>> 0;
    }
    let a = h0, b = h1, c = h2, d = h3, e = h4, f = h5, g = h6, h = h7;
    for (let i = 0; i < 64; i += 1) {
      const S1 = rotr(e, 6) ^ rotr(e, 11) ^ rotr(e, 25);
      const ch = (e & f) ^ (~e & g);
      const t1 = (h + S1 + ch + SHA256_K[i] + w[i]) >>> 0;
      const S0 = rotr(a, 2) ^ rotr(a, 13) ^ rotr(a, 22);
      const maj = (a & b) ^ (a & c) ^ (b & c);
      const t2 = (S0 + maj) >>> 0;
      h = g; g = f; f = e; e = (d + t1) >>> 0;
      d = c; c = b; b = a; a = (t1 + t2) >>> 0;
    }
    h0 = (h0 + a) >>> 0; h1 = (h1 + b) >>> 0; h2 = (h2 + c) >>> 0; h3 = (h3 + d) >>> 0;
    h4 = (h4 + e) >>> 0; h5 = (h5 + f) >>> 0; h6 = (h6 + g) >>> 0; h7 = (h7 + h) >>> 0;
  }
  return [h0, h1, h2, h3, h4, h5, h6, h7]
    .map((x) => x.toString(16).padStart(8, "0"))
    .join("");
}

export async function sha256Hex(input) {
  const str = String(input ?? "");
  if (typeof globalThis?.crypto?.subtle?.digest === "function") {
    const bytes = new TextEncoder().encode(str);
    const digestBuf = await globalThis.crypto.subtle.digest("SHA-256", bytes);
    const out = new Uint8Array(digestBuf);
    let hex = "";
    for (let i = 0; i < out.length; i += 1) {
      hex += out[i].toString(16).padStart(2, "0");
    }
    return hex;
  }
  return sha256FallbackHex(str);
}

export function countLeadingZeroBits(hex) {
  const clean = String(hex || "").trim().toLowerCase();
  if (!/^[0-9a-f]{64}$/.test(clean)) return 0;
  let zeros = 0;
  for (let i = 0; i < clean.length; i += 1) {
    const nib = parseInt(clean[i], 16);
    if (nib === 0) {
      zeros += 4;
    } else {
      zeros += Math.clz32(nib) - 28;
      break;
    }
  }
  return zeros;
}

export async function computePowPayloadDigest(parsed) {
  const ver = String(parsed?.version || "").trim();
  if (ver === "ekovoz-contact-v1") {
    const topic = String(parsed?.topic || "").trim().toLowerCase();
    const msg = String(parsed?.message || "").trim();
    return sha256Hex(`${ver}:${topic}:${msg}`);
  }
  const lang = String(parsed?.lang || "").trim().toLowerCase();
  const count = Array.isArray(parsed?.items) ? parsed.items.length : 0;
  const firstRef = String(parsed?.items?.[0]?.ref || "").trim().toUpperCase();
  return sha256Hex(`${ver}:${lang}:${count}:${firstRef}`);
}

export async function solvePayloadPow({
  payloadDigest,
  tsMs = Date.now(),
  difficultyBits = DEFAULT_POW_BITS,
  maxIterations = 250000,
} = {}) {
  const ts = Math.trunc(Number(tsMs) || Date.now());
  const bits = Math.max(0, Math.min(24, Math.trunc(Number(difficultyBits) || DEFAULT_POW_BITS)));
  for (let nonce = 0; nonce < maxIterations; nonce += 1) {
    const hex = await sha256Hex(`${POW_PREFIX}:${ts}:${payloadDigest}:${nonce}`);
    if (countLeadingZeroBits(hex) >= bits) {
      return {
        ts,
        nonce,
        payload_digest: payloadDigest,
        difficulty: bits,
      };
    }
  }
  throw new Error("POW_SOLVE_LIMIT_EXCEEDED");
}

export async function verifyPayloadPow({
  pow,
  payloadDigest,
  nowMs = Date.now(),
  difficultyBits = DEFAULT_POW_BITS,
  maxSkewMs = DEFAULT_POW_SKEW_MS,
} = {}) {
  const bits = Math.max(0, Math.min(24, Math.trunc(Number(difficultyBits) || 0)));
  if (bits === 0) return { ok: true };
  if (!pow || typeof pow !== "object") {
    return { ok: false, error: "POW_REQUIRED" };
  }
  const ts = Number(pow.ts);
  const nonce = Number(pow.nonce);
  if (!Number.isFinite(ts) || !Number.isInteger(nonce) || nonce < 0 || nonce > 1000000) {
    return { ok: false, error: "POW_MALFORMED" };
  }
  if (Math.abs(nowMs - ts) > maxSkewMs) {
    return { ok: false, error: "POW_EXPIRED" };
  }
  if (pow.payload_digest && String(pow.payload_digest) !== String(payloadDigest)) {
    return { ok: false, error: "POW_DIGEST_MISMATCH" };
  }
  const hex = await sha256Hex(`${POW_PREFIX}:${Math.trunc(ts)}:${payloadDigest}:${nonce}`);
  if (countLeadingZeroBits(hex) < bits) {
    return { ok: false, error: "POW_INSUFFICIENT_WORK" };
  }
  return { ok: true, hex };
}

