// ============================================================================
// web/mostrador/inbox_relay_transport.js — Transporte SSOT para Inbox Relay
// Decisiones D6-INB..D11-INB · 0 deps · Micro-PoW FIPS 180-4 · Timeout 10 s
// ============================================================================

const EKOVOZ_INBOX_DEFAULT_ENDPOINT = "https://ekovoz-inbox-relay.ekovoz-relay.workers.dev";
const DEFAULT_POW_DIFFICULTY_BITS = 12;
const DEFAULT_RELAY_TIMEOUT_MS = 10000;
const MAX_URLS_PER_SUBMISSION = 3;

const ECOSYSTEM_ALLOWED_HOSTS = Object.freeze([
  "ekovoz.github.io",
  "scriptureearth.org",
  "ebible.org",
  "archive.org",
  "door43.org",
  "unfoldingword.org",
]);

const URL_TOKEN_REGEX = /(?:https?:\/\/[^\s<>"'`]+|www\.[^\s<>"'`]+)/gi;
const POW_PREFIX = "ekovoz-pow-v1";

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

export function sha256SyncHex(str) {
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

export async function sha256HexClient(input) {
  const str = String(input ?? "");
  // En Quine file:/// o WebViews legacy crypto.subtle puede no existir; usar fallback FIPS 180-4.
  if (typeof globalThis?.crypto?.subtle?.digest === "function") {
    try {
      const bytes = new TextEncoder().encode(str);
      const digestBuf = await globalThis.crypto.subtle.digest("SHA-256", bytes);
      const out = new Uint8Array(digestBuf);
      let hex = "";
      for (let i = 0; i < out.length; i += 1) hex += out[i].toString(16).padStart(2, "0");
      return hex;
    } catch {
      return sha256SyncHex(str);
    }
  }
  return sha256SyncHex(str);
}

export function resolveInboxEndpoint(explicit = "") {
  const cleanExplicit = String(explicit || "").trim();
  if (cleanExplicit) return cleanExplicit;
  if (
    typeof globalThis !== "undefined" &&
    typeof globalThis.__EKOVOZ_INBOX_ENDPOINT__ === "string" &&
    globalThis.__EKOVOZ_INBOX_ENDPOINT__.trim()
  ) {
    return globalThis.__EKOVOZ_INBOX_ENDPOINT__.trim();
  }
  return EKOVOZ_INBOX_DEFAULT_ENDPOINT;
}

function isAllowedEcosystemHost(hostname) {
  const clean = String(hostname || "").trim().toLowerCase().replace(/\.$/, "");
  if (!clean) return false;
  return ECOSYSTEM_ALLOWED_HOSTS.some((allowed) => clean === allowed || clean.endsWith(`.${allowed}`));
}

export function validateClientUrlPolicy(text, maxUrls = MAX_URLS_PER_SUBMISSION) {
  const matches = String(text || "").match(URL_TOKEN_REGEX) || [];
  if (matches.length > maxUrls) {
    return { ok: false, code: "TOO_MANY_URLS", count: matches.length };
  }
  for (const raw of matches) {
    const candidate = raw.toLowerCase().startsWith("www.") ? `https://${raw}` : raw;
    let parsed = null;
    try {
      parsed = new URL(candidate);
    } catch {
      return { ok: false, code: "MALFORMED_URL" };
    }
    if ((parsed.protocol !== "https:" && parsed.protocol !== "http:") || !isAllowedEcosystemHost(parsed.hostname)) {
      return { ok: false, code: "LINKS_NOT_ALLOWED", host: parsed.hostname };
    }
  }
  return { ok: true, code: "OK", count: matches.length };
}

function countLeadingZeroBits(hex) {
  let zeros = 0;
  for (let i = 0; i < hex.length; i += 1) {
    const nib = parseInt(hex[i], 16);
    if (nib === 0) {
      zeros += 4;
    } else {
      zeros += Math.clz32(nib) - 28;
      break;
    }
  }
  return zeros;
}

async function computeClientPowDigest(payload) {
  const ver = String(payload?.version || "").trim();
  if (ver === "ekovoz-contact-v1") {
    const topic = String(payload?.topic || "").trim().toLowerCase();
    const msg = String(payload?.message || "").trim();
    return sha256HexClient(`${ver}:${topic}:${msg}`);
  }
  const lang = String(payload?.lang || "").trim().toLowerCase();
  const count = Array.isArray(payload?.items) ? payload.items.length : 0;
  const firstRef = String(payload?.items?.[0]?.ref || "").trim().toUpperCase();
  return sha256HexClient(`${ver}:${lang}:${count}:${firstRef}`);
}

async function solveClientMicroPow(
  payload,
  { nowMs = Date.now(), difficultyBits = DEFAULT_POW_DIFFICULTY_BITS, maxIterations = 250000 } = {},
) {
  const ts = Math.trunc(Number(nowMs) || Date.now());
  const bits = Math.max(0, Math.min(20, Math.trunc(Number(difficultyBits) || DEFAULT_POW_DIFFICULTY_BITS)));
  const payloadDigest = await computeClientPowDigest(payload);
  for (let nonce = 0; nonce < maxIterations; nonce += 1) {
    const hex = await sha256HexClient(`${POW_PREFIX}:${ts}:${payloadDigest}:${nonce}`);
    if (countLeadingZeroBits(hex) >= bits) {
      return { ts, nonce, payload_digest: payloadDigest, difficulty: bits };
    }
  }
  throw new Error("POW_SOLVE_TIMEOUT");
}

export async function postToInboxRelay({
  endpoint = "",
  payload = null,
  fetchImpl = typeof fetch === "function" ? fetch : null,
  timeoutMs = DEFAULT_RELAY_TIMEOUT_MS,
  nowMs = Date.now(),
  difficultyBits = DEFAULT_POW_DIFFICULTY_BITS,
} = {}) {
  const targetEndpoint = resolveInboxEndpoint(endpoint);
  if (!targetEndpoint || typeof fetchImpl !== "function") {
    return { ok: false, mode: "offline_backup_required", error: "INBOX_ENDPOINT_UNCONFIGURED" };
  }

  let bodyWithPow = payload;
  try {
    const pow = await solveClientMicroPow(payload, { nowMs, difficultyBits });
    bodyWithPow = { ...payload, pow };
  } catch (err) {
    return { ok: false, mode: "pow_error", error: String(err?.message || "POW_FAILED") };
  }

  const controller = typeof AbortController === "function" ? new AbortController() : null;
  const timer = controller && timeoutMs > 0
    ? setTimeout(() => controller.abort(), timeoutMs)
    : null;

  try {
    const fetchOpts = {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(bodyWithPow),
    };
    if (controller) fetchOpts.signal = controller.signal;
    const resp = await fetchImpl(targetEndpoint, fetchOpts);
    if (!resp || (resp.status !== 200 && resp.status !== 201 && resp.status !== 202)) {
      return {
        ok: false,
        mode: "http_error",
        status: Number(resp?.status || 0),
        error: `HTTP_${Number(resp?.status || 0)}`,
      };
    }
    let data = null;
    try {
      data = typeof resp.json === "function" ? await resp.json() : null;
    } catch {
      data = null;
    }
    return {
      ok: true,
      mode: "relay_submitted",
      status: resp.status,
      channel: data?.channel ?? null,
      issueNumber: data?.issue_number ?? null,
      emailId: data?.email_id ?? null,
    };
  } catch (err) {
    const isAbort = err?.name === "AbortError";
    return {
      ok: false,
      mode: isAbort ? "timeout" : "network_error",
      error: isAbort ? "REQUEST_TIMEOUT" : String(err?.message || "NETWORK_UNREACHABLE"),
    };
  } finally {
    if (timer) clearTimeout(timer);
  }
}
