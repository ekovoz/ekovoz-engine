// ============================================================================
// workers/inbox-relay/src/index.js — Relay Anónimo Cloudflare Worker -> GitHub Inbox Privado
// Decisión D2-WSH1 · SLICE-EKO-WSH1-02 · 0 dependencias npm, 0 logs PII
// ============================================================================

export const BATCH_VERSION = "ekovoz-batch-v1";
export const MAX_BODY_BYTES = 32768;
export const MAX_ITEMS_PER_BATCH = 40;

const ISO_LANG_RE = /^[a-z]{2,3}(?:-[a-z0-9]+)?$/;
const OSIS_REF_RE = /^[1-3]?[A-Z]{2,3}\.\d+\.\d+$/;
const DAY_RE = /^\d{4}-\d{2}-\d{2}$/;
const URL_SPAM_RE = /(?:https?:\/\/|www\.)\S+/i;
const VALID_REASON_TAGS = new Set(["naturalness", "archaic", "original_meaning", "spelling", "other"]);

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
  const headers = {
    "Access-Control-Allow-Methods": "POST, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
    "Cache-Control": "no-store",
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

function checkEphemeralRateLimit(request, env, nowMs = Date.now()) {
  const maxReq = Math.max(1, Number(env?.MAX_REQUESTS_PER_WINDOW || 10));
  const windowMs = Math.max(1000, Number(env?.RATE_WINDOW_MS || 60000));
  const rawAddr = String(request.headers.get("CF-Connecting-IP") || "anon");
  const salt = String(env?.RATE_LIMIT_SALT || String(Math.floor(nowMs / windowMs)));
  const ephemeralKey = fnv1aHex(`${salt}:${rawAddr}`);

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

export function validateIncomingBatch(payload) {
  if (!payload || typeof payload !== "object" || Array.isArray(payload)) {
    return { ok: false, error: "Payload must be a JSON object." };
  }
  if (payload.version !== BATCH_VERSION) {
    return { ok: false, error: `Unsupported version; expected ${BATCH_VERSION}.` };
  }
  const lang = String(payload.lang || "").trim().toLowerCase();
  if (!ISO_LANG_RE.test(lang)) {
    return { ok: false, error: "Invalid ISO language code." };
  }
  const uiLocale = String(payload.ui_locale || lang).trim().toLowerCase();
  if (!ISO_LANG_RE.test(uiLocale)) {
    return { ok: false, error: "Invalid ui_locale." };
  }
  const createdAtDay = String(payload.created_at_day || "").trim();
  if (!DAY_RE.test(createdAtDay)) {
    return { ok: false, error: "created_at_day must be YYYY-MM-DD." };
  }
  if (!Array.isArray(payload.items) || payload.items.length === 0 || payload.items.length > MAX_ITEMS_PER_BATCH) {
    return { ok: false, error: `items must contain 1..${MAX_ITEMS_PER_BATCH} entries.` };
  }

  const sanitizedItems = [];
  for (let i = 0; i < payload.items.length; i += 1) {
    const raw = payload.items[i];
    if (!raw || typeof raw !== "object") {
      return { ok: false, error: `Item ${i} must be an object.` };
    }
    const kind = raw.kind === "approved" || raw.kind === "suggestion" ? raw.kind : "";
    if (!kind) {
      return { ok: false, error: `Item ${i} has invalid kind.` };
    }
    const ref = String(raw.ref || "").trim().toUpperCase();
    if (!OSIS_REF_RE.test(ref)) {
      return { ok: false, error: `Item ${i} has invalid OSIS ref.` };
    }
    const strongId = String(raw.strong_id || "").trim().toUpperCase().slice(0, 16);
    const oldText = String(raw.old_text || "").trim();
    const newText = String(raw.new_text || "").trim();
    const note = String(raw.note || "").trim();
    const reasonTag = VALID_REASON_TAGS.has(String(raw.reason_tag || "").trim())
      ? String(raw.reason_tag).trim()
      : "naturalness";

    if (oldText.length > 1200 || newText.length > 1200 || note.length > 400) {
      return { ok: false, error: `Item ${i} exceeds length limits.` };
    }
    if (URL_SPAM_RE.test(oldText) || URL_SPAM_RE.test(newText) || URL_SPAM_RE.test(note)) {
      return { ok: false, error: `Item ${i} contains disallowed URLs.` };
    }
    if (kind === "suggestion" && (!newText || (oldText && newText === oldText))) {
      return { ok: false, error: `Item ${i} suggestion must differ from old_text and be non-empty.` };
    }
    sanitizedItems.push({
      kind,
      ref,
      strong_id: strongId,
      old_text: oldText,
      new_text: newText,
      reason_tag: reasonTag,
      note,
    });
  }

  return {
    ok: true,
    batch: {
      version: BATCH_VERSION,
      lang,
      ui_locale: uiLocale,
      created_at_day: createdAtDay,
      items: sanitizedItems,
    },
  };
}

export function formatGithubIssuePayload(batch) {
  const title = `[EKOVOZ-BATCH] [${batch.lang}] (${batch.items.length} items)`;
  const labels = ["community-batch", "inbox-pending", `lang:${batch.lang}`];
  const body = [
    "Anonymous Ekovoz community review batch forwarded by inbox-relay:",
    "",
    "```json",
    JSON.stringify(batch, null, 2),
    "```",
  ].join("\n");
  return { title, body, labels };
}

export async function handleInboxRequest(request, env = {}, deps = {}) {
  const origin = request.headers.get("Origin") || "";
  const corsHeaders = buildCorsHeaders(origin, env);

  if (!isOriginAllowed(origin, env)) {
    return jsonResponse(403, { ok: false, error: "ORIGIN_NOT_ALLOWED" }, corsHeaders);
  }
  if (request.method === "OPTIONS") {
    return new Response(null, { status: 204, headers: corsHeaders });
  }
  if (request.method !== "POST") {
    return jsonResponse(405, { ok: false, error: "METHOD_NOT_ALLOWED" }, corsHeaders);
  }
  if (!checkEphemeralRateLimit(request, env, deps.nowMs)) {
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

  // Honeypot silencioso: no invoca GitHub ni revela detección a bots.
  if (typeof parsed?.website === "string" && parsed.website.trim().length > 0) {
    return jsonResponse(202, { ok: true, accepted: true }, corsHeaders);
  }

  const check = validateIncomingBatch(parsed);
  if (!check.ok) {
    return jsonResponse(422, { ok: false, error: check.error }, corsHeaders);
  }

  const token = String(env?.GITHUB_TOKEN || "").trim();
  const owner = String(env?.GITHUB_OWNER || "ekovoz").trim();
  const repo = String(env?.GITHUB_REPO || "ekovoz-inbox").trim();
  if (!token || !owner || !repo) {
    return jsonResponse(503, { ok: false, error: "RELAY_NOT_CONFIGURED" }, corsHeaders);
  }

  const issuePayload = formatGithubIssuePayload(check.batch);
  const fetchFn = deps.fetchImpl || fetch;
  const ghResp = await fetchFn(
    `https://api.github.com/repos/${encodeURIComponent(owner)}/${encodeURIComponent(repo)}/issues`,
    {
      method: "POST",
      headers: {
        Authorization: `Bearer ${token}`,
        Accept: "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28",
        "User-Agent": "ekovoz-inbox-relay/1.0",
        "Content-Type": "application/json",
      },
      body: JSON.stringify(issuePayload),
    },
  );

  if (!ghResp || !ghResp.ok) {
    return jsonResponse(502, { ok: false, error: "UPSTREAM_INBOX_FAILED" }, corsHeaders);
  }
  let created = null;
  try {
    created = await ghResp.json();
  } catch {
    created = null;
  }

  return jsonResponse(
    201,
    {
      ok: true,
      issue_number: created?.number ?? null,
    },
    corsHeaders,
  );
}

export default {
  async fetch(request, env) {
    return handleInboxRequest(request, env);
  },
};
