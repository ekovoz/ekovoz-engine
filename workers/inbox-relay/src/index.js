// ============================================================================
// workers/inbox-relay/src/index.js — Router del Relay Soberano Ekovoz
// Decisiones D1-INB..D12-INB · 0 deps npm · 0 PII logs · 0 credentials CORS
// ============================================================================

import {
  BATCH_VERSION,
  CONTACT_VERSION,
  MAX_BODY_BYTES,
  MAX_CONTACT_BODY_BYTES,
  MAX_ITEMS_PER_BATCH,
  formatGithubIssuePayload,
  validateIncomingBatch,
  validateIncomingContact,
} from "./payload_contract.js";
import { computePowPayloadDigest, verifyPayloadPow } from "./pow_guard.js";
import { deliverBatchToSinks, deliverContactToSinks } from "./sinks.js";

export {
  BATCH_VERSION,
  CONTACT_VERSION,
  MAX_BODY_BYTES,
  MAX_CONTACT_BODY_BYTES,
  MAX_ITEMS_PER_BATCH,
  formatGithubIssuePayload,
  validateIncomingBatch,
  validateIncomingContact,
};

const ephemeralRateBuckets = new Map();

function fnv1aHex(input) {
  let hash = 0x811c9dc5;
  for (let i = 0; i < input.length; i += 1) {
    hash ^= input.charCodeAt(i);
    hash = Math.imul(hash, 0x01000193);
  }
  return (hash >>> 0).toString(16).padStart(8, "0");
}

function parseAllowedOrigins(env) {
  const raw = String(
    env?.ALLOWED_ORIGINS || "https://ekovoz.github.io,http://localhost,http://127.0.0.1",
  );
  return raw
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);
}

export function isOriginAllowed(origin, env) {
  if (!origin) return true;
  const cleanOrigin = String(origin).trim();
  if (cleanOrigin === "null") {
    return String(env?.ALLOW_NULL_ORIGIN ?? "true").trim().toLowerCase() !== "false";
  }
  const allowlist = parseAllowedOrigins(env);
  for (const allowed of allowlist) {
    if (cleanOrigin === allowed) return true;
    if (
      (allowed === "http://localhost" || allowed === "http://127.0.0.1") &&
      (cleanOrigin.startsWith(`${allowed}:`) || cleanOrigin === allowed)
    ) {
      return true;
    }
  }
  return false;
}

function buildCorsHeaders(origin, env) {
  // Invariante Chen et al. (USENIX '18): JAMAIS emitir Access-Control-Allow-Credentials junto a Origin: null.
  const headers = {
    "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
    "Cache-Control": "no-store",
    "X-Content-Type-Options": "nosniff",
  };
  if (origin && isOriginAllowed(origin, env)) {
    headers["Access-Control-Allow-Origin"] = origin;
  } else {
    headers["Access-Control-Allow-Origin"] = "https://ekovoz.github.io";
  }
  return headers;
}

function jsonResponse(status, payload, corsHeaders) {
  return new Response(JSON.stringify(payload), {
    status,
    headers: {
      ...corsHeaders,
      "Content-Type": "application/json; charset=utf-8",
    },
  });
}

async function checkRateLimit(request, env, nowMs = Date.now()) {
  const maxReq = Math.max(1, Number(env?.MAX_REQUESTS_PER_WINDOW || 10));
  const windowMs = Math.max(1000, Number(env?.RATE_WINDOW_MS || 60000));
  const rawAddr = String(request.headers.get("CF-Connecting-IP") || "anon");
  const salt = String(env?.RATE_LIMIT_SALT || String(Math.floor(nowMs / windowMs)));
  const ephemeralKey = fnv1aHex(`${salt}:${rawAddr}`);

  if (env?.INBOX_RATE_LIMITER && typeof env.INBOX_RATE_LIMITER.limit === "function") {
    try {
      const outcome = await env.INBOX_RATE_LIMITER.limit({ key: `rl:${ephemeralKey}` });
      return Boolean(outcome?.success);
    } catch {
      // Si el binding falla temporalmente, continuar al respaldo en memoria del isolate.
    }
  }

  for (const [k, rec] of ephemeralRateBuckets.entries()) {
    if (nowMs - rec.windowStart > windowMs) ephemeralRateBuckets.delete(k);
  }
  const current = ephemeralRateBuckets.get(ephemeralKey);
  if (!current || nowMs - current.windowStart > windowMs) {
    ephemeralRateBuckets.set(ephemeralKey, { windowStart: nowMs, count: 1 });
    return true;
  }
  if (current.count >= maxReq) return false;
  current.count += 1;
  return true;
}

function buildHealthPayload(env) {
  const emailConfigured = Boolean(
    String(env?.RESEND_API_KEY || "").trim() && String(env?.OPERATOR_EMAIL || "").trim(),
  );
  const githubConfigured = Boolean(
    String(env?.GITHUB_TOKEN || "").trim() &&
      String(env?.GITHUB_OWNER || "ekovoz").trim() &&
      String(env?.GITHUB_REPO || "ekovoz-inbox").trim(),
  );
  const powBits = Math.max(0, Number(env?.POW_DIFFICULTY_BITS ?? 12));
  const ok = emailConfigured || githubConfigured;
  return {
    ok,
    version: "2.0",
    modes: [CONTACT_VERSION, BATCH_VERSION],
    email_configured: emailConfigured,
    github_configured: githubConfigured,
    pow_bits: powBits,
  };
}

export async function handleInboxRequest(request, env = {}, deps = {}) {
  const origin = request.headers.get("Origin") || "";
  const corsHeaders = buildCorsHeaders(origin, env);
  const url = new URL(request.url);

  if (!isOriginAllowed(origin, env)) {
    return jsonResponse(403, { ok: false, error: "ORIGIN_NOT_ALLOWED" }, corsHeaders);
  }
  if (request.method === "OPTIONS") {
    return new Response(null, { status: 204, headers: corsHeaders });
  }
  if (request.method === "GET" && (url.pathname === "/health" || url.pathname === "/health/")) {
    const health = buildHealthPayload(env);
    return jsonResponse(health.ok ? 200 : 503, health, corsHeaders);
  }
  if (request.method !== "POST") {
    return jsonResponse(405, { ok: false, error: "METHOD_NOT_ALLOWED" }, corsHeaders);
  }

  const nowMs = typeof deps.nowMs === "number" ? deps.nowMs : Date.now();
  if (!(await checkRateLimit(request, env, nowMs))) {
    return jsonResponse(429, { ok: false, error: "RATE_LIMIT_EXCEEDED" }, corsHeaders);
  }

  let rawText = "";
  try {
    rawText = await request.text();
  } catch {
    return jsonResponse(400, { ok: false, error: "BODY_READ_FAILED" }, corsHeaders);
  }
  const byteLen = new TextEncoder().encode(rawText).byteLength;
  if (byteLen > MAX_BODY_BYTES) {
    return jsonResponse(413, { ok: false, error: "PAYLOAD_TOO_LARGE" }, corsHeaders);
  }

  let parsed = null;
  try {
    parsed = JSON.parse(rawText);
  } catch {
    return jsonResponse(400, { ok: false, error: "INVALID_JSON" }, corsHeaders);
  }

  // Honeypot silencioso: no invoca sinks ni revela detección a bots.
  const hpVal =
    typeof parsed?.website_hp === "string" && parsed.website_hp.trim().length > 0
      ? parsed.website_hp
      : typeof parsed?.website === "string"
        ? parsed.website
        : "";
  if (hpVal.trim().length > 0) {
    return jsonResponse(202, { ok: true, accepted: true }, corsHeaders);
  }

  const isContact = parsed?.version === CONTACT_VERSION;
  if (isContact && byteLen > MAX_CONTACT_BODY_BYTES) {
    return jsonResponse(413, { ok: false, error: "CONTACT_PAYLOAD_TOO_LARGE" }, corsHeaders);
  }

  const check = isContact ? validateIncomingContact(parsed) : validateIncomingBatch(parsed);
  if (!check.ok) {
    return jsonResponse(422, { ok: false, error: check.error }, corsHeaders);
  }

  const minDwellMs = Math.max(0, Number(env?.MIN_DWELL_MS ?? 1500));
  if (isContact && minDwellMs > 0) {
    const dwell = Number(parsed?.dwell_ms);
    if (!Number.isFinite(dwell) || dwell < minDwellMs) {
      return jsonResponse(422, { ok: false, error: "TOO_FAST_SUBMISSION" }, corsHeaders);
    }
  }

  const powBits = Math.max(0, Number(env?.POW_DIFFICULTY_BITS ?? 12));
  if (powBits > 0) {
    const payloadDigest = await computePowPayloadDigest(parsed);
    const powCheck = await verifyPayloadPow({
      pow: parsed?.pow,
      payloadDigest,
      nowMs,
      difficultyBits: powBits,
    });
    if (!powCheck.ok) {
      return jsonResponse(422, { ok: false, error: powCheck.error }, corsHeaders);
    }
  }

  const fetchFn = deps.fetchImpl || fetch;
  const result = isContact
    ? await deliverContactToSinks(check.contact, env, fetchFn)
    : await deliverBatchToSinks(check.batch, env, fetchFn);

  if (!result.ok) {
    return jsonResponse(result.status || 502, { ok: false, error: result.error }, corsHeaders);
  }

  return jsonResponse(
    201,
    {
      ok: true,
      channel: result.channel,
      email_id: result.email_id ?? null,
      issue_number: result.issue_number ?? null,
    },
    corsHeaders,
  );
}

export default {
  async fetch(request, env) {
    return handleInboxRequest(request, env);
  },
};
