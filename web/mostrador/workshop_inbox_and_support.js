import { escapeHtml } from "./bridge_and_chapter.js";

// --- [inbox_relay_transport.js] ---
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

function resolveInboxEndpoint(explicit = "") {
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

function validateClientUrlPolicy(text, maxUrls = MAX_URLS_PER_SUBMISSION) {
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

async function postToInboxRelay({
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

// --- [workshop_inbox_client.js] ---
// ============================================================================
// web/mostrador/workshop_inbox_client.js — Cliente Efímero y Anónimo del Taller Comunitario
// Decisiones D1-WSH1, D2-WSH1, D3-WSH1, D8-WSH1 · SLICE-EKO-WSH1-01
// ============================================================================

export const COMMUNITY_REVIEW_BATCH_VERSION = "ekovoz-batch-v1";
const WORKSHOP_TRAY_STORAGE_KEY = "ekovoz_workshop_tray_v1";
export const WORKSHOP_INBOX_DEFAULT_ENDPOINT = resolveInboxEndpoint();

export const WORKSHOP_REASON_TAGS = [
  { id: "naturalness", es: "Suena más natural", en: "Sounds more natural" },
  { id: "archaic", es: "Palabra anticuada", en: "Outdated wording" },
  { id: "original_meaning", es: "Fidelidad al sentido original", en: "Closer to original meaning" },
  { id: "spelling", es: "Ortografía o puntuación", en: "Spelling or punctuation" },
  { id: "other", es: "Otro motivo", en: "Other reason" },
];

const memoryTrayFallback = new Map();
const OSIS_REF_REGEX = /^[1-3]?[A-Z]{2,3}\.\d+\.\d+$/;
const ISO_LANG_REGEX = /^[a-z]{2,3}(?:-[a-z0-9]+)?$/;

function getEphemeralSessionStorage(explicitStorage = null) {
  if (explicitStorage && typeof explicitStorage.getItem === "function") {
    return explicitStorage;
  }
  try {
    if (
      typeof globalThis !== "undefined" &&
      globalThis.sessionStorage &&
      typeof globalThis.sessionStorage.getItem === "function"
    ) {
      return globalThis.sessionStorage;
    }
  } catch {
    // Entornos sin sessionStorage disponible usan respaldo volátil en RAM.
  }
  return {
    getItem(k) {
      return memoryTrayFallback.has(k) ? memoryTrayFallback.get(k) : null;
    },
    setItem(k, v) {
      memoryTrayFallback.set(k, String(v));
    },
    removeItem(k) {
      memoryTrayFallback.delete(k);
    },
  };
}

function hasBalancedDelimiters(text) {
  let roundOpen = 0;
  let guillemetOpen = 0;
  let straightDoubleCount = 0;
  for (const ch of String(text || "")) {
    if (ch === "(") roundOpen += 1;
    else if (ch === ")") {
      roundOpen -= 1;
      if (roundOpen < 0) return false;
    } else if (ch === "«") {
      guillemetOpen += 1;
    } else if (ch === "»") {
      guillemetOpen -= 1;
      if (guillemetOpen < 0) return false;
    } else if (ch === '"') {
      straightDoubleCount += 1;
    }
  }
  return roundOpen === 0 && guillemetOpen === 0 && straightDoubleCount % 2 === 0;
}

/**
 * Valida en lenguaje humano una propuesta antes de agregarla a la bandeja de envío.
 */
export function validateWorkshopProposalInput({
  oldText = "",
  newText = "",
  note = "",
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanOld = String(oldText || "").trim();
  const cleanNew = String(newText || "").trim();
  const cleanNote = String(note || "").trim();

  if (!cleanNew) {
    return {
      ok: false,
      code: "EMPTY_PROPOSAL",
      message: isEn
        ? "Write your suggested wording before adding it."
        : "Escribe tu propuesta de mejora antes de agregarla.",
    };
  }
  if (cleanOld && cleanNew === cleanOld) {
    return {
      ok: false,
      code: "UNCHANGED_TEXT",
      message: isEn
        ? "Your proposal is identical to the current verse. Edit it or tap 'Sounds clear' instead."
        : "Tu propuesta es igual al texto actual. Modifícala o pulsa «Se entiende claro».",
    };
  }
  if (cleanNew.length > 1200) {
    return {
      ok: false,
      code: "PROPOSAL_TOO_LONG",
      message: isEn
        ? "Keep the verse suggestion under 1,200 characters."
        : "Reduce la propuesta a menos de 1,200 caracteres.",
    };
  }
  if (cleanNote.length > 400) {
    return {
      ok: false,
      code: "NOTE_TOO_LONG",
      message: isEn
        ? "Keep the optional note under 400 characters."
        : "Reduce el comentario opcional a menos de 400 caracteres.",
    };
  }
  const urlCheckNew = validateClientUrlPolicy(cleanNew);
  const urlCheckNote = validateClientUrlPolicy(cleanNote);
  if (!urlCheckNew.ok || !urlCheckNote.ok) {
    return {
      ok: false,
      code: "LINKS_NOT_ALLOWED",
      message: isEn
        ? "External links are not allowed (only ekovoz.github.io, scriptureearth.org, ebible.org, archive.org, door43.org)."
        : "Solo se permiten enlaces de Ekovoz, ScriptureEarth, eBible, Archive o Door43.",
    };
  }
  if (!hasBalancedDelimiters(cleanNew)) {
    return {
      ok: false,
      code: "UNBALANCED_DELIMITERS",
      message: isEn
        ? "Check quotes or parentheses so none remain open."
        : "Revisa las comillas o paréntesis para que queden cerrados.",
    };
  }
  return { ok: true, code: "OK", message: "" };
}

function normalizeTrayEntry(raw) {
  if (!raw || typeof raw !== "object") return null;
  const kind = raw.kind === "approved" ? "approved" : "suggestion";
  const lang = String(raw.lang || "es").trim().toLowerCase();
  const ref = String(raw.ref || "").trim().toUpperCase();
  if (!ISO_LANG_REGEX.test(lang) || !OSIS_REF_REGEX.test(ref)) return null;
  const validTags = new Set(WORKSHOP_REASON_TAGS.map((t) => t.id));
  const rawTag = String(raw.reason_tag || raw.reasonTag || "naturalness").trim().toLowerCase();
  return {
    id: String(raw.id || `${kind}:${lang}:${ref}`),
    kind,
    lang,
    ref,
    strong_id: String(raw.strong_id || raw.strongId || "").trim().toUpperCase(),
    old_text: String(raw.old_text ?? raw.oldText ?? "").trim().slice(0, 1200),
    new_text: String(raw.new_text ?? raw.newText ?? "").trim().slice(0, 1200),
    reason_tag: validTags.has(rawTag) ? rawTag : "naturalness",
    note: String(raw.note || "").trim().slice(0, 400),
  };
}

export function loadWorkshopTray(storage = null) {
  const store = getEphemeralSessionStorage(storage);
  try {
    const raw = store.getItem(WORKSHOP_TRAY_STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    if (!Array.isArray(parsed)) return [];
    return parsed.map(normalizeTrayEntry).filter(Boolean).slice(0, 40);
  } catch {
    return [];
  }
}

function saveWorkshopTray(items = [], storage = null) {
  const store = getEphemeralSessionStorage(storage);
  const clean = (Array.isArray(items) ? items : [])
    .map(normalizeTrayEntry)
    .filter(Boolean)
    .slice(0, 40);
  store.setItem(WORKSHOP_TRAY_STORAGE_KEY, JSON.stringify(clean));
  return clean;
}

export function clearWorkshopTray(storage = null) {
  const store = getEphemeralSessionStorage(storage);
  store.removeItem(WORKSHOP_TRAY_STORAGE_KEY);
  return [];
}

export function removeWorkshopTrayItem(itemId, storage = null) {
  const target = String(itemId || "").trim();
  const next = loadWorkshopTray(storage).filter((entry) => entry.id !== target);
  return saveWorkshopTray(next, storage);
}

export function enqueueWorkshopApproval(
  { lang = "es", ref = "", strongId = "", oldText = "" } = {},
  storage = null,
) {
  const cleanLang = String(lang || "es").trim().toLowerCase();
  const cleanRef = String(ref || "").trim().toUpperCase();
  if (!OSIS_REF_REGEX.test(cleanRef) || !ISO_LANG_REGEX.test(cleanLang)) {
    return loadWorkshopTray(storage);
  }
  const existing = loadWorkshopTray(storage).filter(
    (it) => !(it.lang === cleanLang && it.ref === cleanRef),
  );
  existing.push(
    normalizeTrayEntry({
      id: `approved:${cleanLang}:${cleanRef}`,
      kind: "approved",
      lang: cleanLang,
      ref: cleanRef,
      strong_id: strongId,
      old_text: oldText,
      new_text: "",
      reason_tag: "naturalness",
      note: "",
    }),
  );
  return saveWorkshopTray(existing, storage);
}

export function enqueueWorkshopSuggestion(
  {
    lang = "es",
    ref = "",
    strongId = "",
    oldText = "",
    newText = "",
    reasonTag = "naturalness",
    note = "",
    uiLocale = "es",
  } = {},
  storage = null,
) {
  const validation = validateWorkshopProposalInput({ oldText, newText, note, uiLocale });
  if (!validation.ok) {
    return { ok: false, error: validation, items: loadWorkshopTray(storage) };
  }
  const cleanLang = String(lang || "es").trim().toLowerCase();
  const cleanRef = String(ref || "").trim().toUpperCase();
  if (!OSIS_REF_REGEX.test(cleanRef) || !ISO_LANG_REGEX.test(cleanLang)) {
    return {
      ok: false,
      error: {
        ok: false,
        code: "INVALID_REF_OR_LANG",
        message: String(uiLocale || "es").startsWith("en")
          ? "Invalid passage reference or language code."
          : "Referencia de pasaje o código de idioma inválido.",
      },
      items: loadWorkshopTray(storage),
    };
  }
  const existing = loadWorkshopTray(storage).filter(
    (it) => !(it.lang === cleanLang && it.ref === cleanRef),
  );
  existing.push(
    normalizeTrayEntry({
      id: `suggestion:${cleanLang}:${cleanRef}`,
      kind: "suggestion",
      lang: cleanLang,
      ref: cleanRef,
      strong_id: strongId,
      old_text: oldText,
      new_text: newText,
      reason_tag: reasonTag,
      note,
    }),
  );
  const saved = saveWorkshopTray(existing, storage);
  return { ok: true, error: null, items: saved };
}

/**
 * Construye el payload canónico `ekovoz-batch-v1` sin PII (solo fecha calendario YYYY-MM-DD).
 */
export function buildCommunityReviewBatch({
  lang = "es",
  uiLocale = "es",
  items = [],
  now = new Date(),
} = {}) {
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  const cleanUi = String(uiLocale || "es").trim().toLowerCase() || "es";
  const cleanItems = (Array.isArray(items) ? items : [])
    .map(normalizeTrayEntry)
    .filter(Boolean)
    .filter((it) => it.lang === cleanLang)
    .slice(0, 40)
    .map(({ kind, ref, strong_id, old_text, new_text, reason_tag, note }) => ({
      kind,
      ref,
      strong_id,
      old_text,
      new_text,
      reason_tag,
      note,
    }));
  const dateObj = now instanceof Date && !Number.isNaN(now.getTime()) ? now : new Date();
  return {
    version: COMMUNITY_REVIEW_BATCH_VERSION,
    lang: cleanLang,
    ui_locale: cleanUi,
    created_at_day: dateObj.toISOString().slice(0, 10),
    items: cleanItems,
  };
}

export function formatWorkshopBatchHumanText(batch, uiLocale = "es") {
  const isEn = String(uiLocale || batch?.ui_locale || "es").trim().toLowerCase().startsWith("en");
  const langLabel = String(batch?.lang || "es").toUpperCase();
  const items = Array.isArray(batch?.items) ? batch.items : [];
  const header = isEn
    ? `Ekovoz Community Review (${langLabel} · ${items.length} verse(s))`
    : `Revisión Comunitaria Ekovoz (${langLabel} · ${items.length} versículo(s))`;
  if (items.length === 0) {
    return `${header}\n${isEn ? "No items in tray yet." : "Aún no hay aportes en tu envío."}`;
  }
  const lines = items.map((it) => {
    if (it.kind === "approved") {
      return `${it.ref}: ${isEn ? "Sounds natural / verified" : "Se entiende claro"}`;
    }
    const reasonObj = WORKSHOP_REASON_TAGS.find((r) => r.id === it.reason_tag);
    const reasonText = reasonObj ? (isEn ? reasonObj.en : reasonObj.es) : "";
    const notePart = it.note ? ` — ${it.note}` : "";
    return (
      `${it.ref}${reasonText ? ` [${reasonText}]` : ""}:\n` +
      `  ${isEn ? "Current" : "Actual"}: ${it.old_text}\n` +
      `  ${isEn ? "Suggested" : "Sugerido"}: ${it.new_text}${notePart}`
    );
  });
  return `${header}\n\n${lines.join("\n\n")}`;
}

export function serializeWorkshopBatchJson(batch) {
  return JSON.stringify(batch || { version: COMMUNITY_REVIEW_BATCH_VERSION, items: [] }, null, 2);
}

export function buildDirectGithubBatchIssueUrl(batch, repo = "ekovoz/ekovoz") {
  const cleanRepo = String(repo || "ekovoz/ekovoz").trim().replace(/^\/+|\/+$/g, "") || "ekovoz/ekovoz";
  const cleanLang = String(batch?.lang || "es").trim().toLowerCase() || "es";
  const count = Array.isArray(batch?.items) ? batch.items.length : 0;
  const title = `[EKOVOZ-BATCH] [${cleanLang}] (${count} items)`;
  const body = [
    "Community review batch exported from Ekovoz Web:",
    "",
    "```json",
    serializeWorkshopBatchJson(batch),
    "```",
  ].join("\n");
  return `https://github.com/${cleanRepo}/issues/new?labels=community-batch&title=${encodeURIComponent(title)}&body=${encodeURIComponent(body)}`;
}

export function renderStorageAndRelayBoundaryHtml({ uiLocale = "es", empiricalRegime = "R1" } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const isRestricted = /^R[345]$/i.test(String(empiricalRegime || "R1").trim());
  const copy = isEn
    ? isRestricted
      ? "R3–R5 offline privacy active: your review drafts stay locally in this device until you copy or save them manually."
      : "Your drafts stay saved in this device; direct submission happens only when you click Send."
    : isRestricted
      ? "Modo seguro R3–R5: tus borradores permanecen en tu dispositivo hasta que copies o guardes el archivo."
      : "Tus borradores se guardan en tu dispositivo; solo se envían cuando pulsas Enviar.";
  return `<div class="ek-card-muted ek-meta" data-storage-mode="idb-local-vs-pow-relay" data-empirical-regime="${String(empiricalRegime || "R1").trim().toUpperCase()}">${copy}</div>`;
}

export async function submitWorkshopBatch({
  endpoint = "",
  batch = null,
  fetchImpl = typeof fetch === "function" ? fetch : null,
  storage = null,
  website = "",
  nowMs = Date.now(),
  timeoutMs = 10000,
} = {}) {
  const items = Array.isArray(batch?.items) ? batch.items : [];
  if (items.length === 0) {
    return { ok: false, mode: "empty", error: "EMPTY_BATCH" };
  }
  const cleanEndpoint = resolveInboxEndpoint(endpoint);
  const res = await postToInboxRelay({
    endpoint: cleanEndpoint,
    payload: { ...batch, website: String(website || "") },
    fetchImpl,
    timeoutMs,
    nowMs,
  });
  if (res.ok) {
    clearWorkshopTray(storage);
  }
  return res;
}

// --- [support_contact_modal.js] ---
// ============================================================================
// web/mostrador/support_contact_modal.js — Modal Discreto de Contacto E2E
// Decisiones D5-INB..D14-INB · 0 proton.me · 0 PII por defecto · 0 trackers
// ============================================================================

const CONTACT_VERSION = "ekovoz-contact-v1";
const SUPPORT_TOPICS = Object.freeze(["bug", "translation", "language_request", "offline", "general"]);

function normalizeContactLocale(rawLocale) {
  return String(rawLocale || "en").trim().toLowerCase();
}

function resolveSupportCopy(uiLocale = "en", i18nDict = null) {
  const isEs = normalizeContactLocale(uiLocale).startsWith("es");
  const defaults = isEs
    ? {
        intro: "Canal discreto de soporte y contacto. Anónimo por defecto, sin rastreadores ni cookies.",
        topicLabel: "Categoría",
        topicBug: "Fallo visual o técnico",
        topicTranslation: "Corrección de traducción",
        topicLanguage: "Solicitar idioma o alianza",
        topicOffline: "Paquetes offline o impresión",
        topicGeneral: "Mensaje general",
        messageLabel: "Mensaje",
        messagePlaceholder: "Describe el pasaje, idioma, dispositivo o incidencia...",
        replyLabel: "Contacto para responderte (opcional — déjalo vacío si prefieres anonimato)",
        replyPlaceholder: "Correo, WhatsApp o usuario opcional...",
        submitBtn: "Enviar mensaje",
        sendingBtn: "Enviando...",
        copyBtn: "Copiar reporte estructurado",
        copiedOk: "Reporte estructurado copiado al portapapeles.",
        copyFallbackFailed: "No se pudo copiar automático; selecciona y copia el mensaje.",
        sentOk: "Mensaje enviado con éxito al equipo editorial de Ekovoz.",
        emptyMsg: "Escribe al menos 5 caracteres antes de enviar.",
        spamUrlError: "Solo se permiten enlaces de Ekovoz, ScriptureEarth, eBible, Archive o Door43 (máx. 3).",
        honeypotBlocked: "Bloqueado por filtro antispam.",
        offlineBackup: "No hubo conexión directa (o el relay no está disponible). Tu texto sigue intacto: pulsa «Copiar reporte estructurado».",
      }
    : {
        intro: "Discreet support & contact channel. Anonymous by default, zero trackers or cookies.",
        topicLabel: "Category",
        topicBug: "Bug / Visual issue",
        topicTranslation: "Translation fix",
        topicLanguage: "Request language / partnership",
        topicOffline: "Offline packs / Printing",
        topicGeneral: "General message",
        messageLabel: "Message",
        messagePlaceholder: "Describe passage, language, device, or issue...",
        replyLabel: "Contact for reply (optional — leave blank for full anonymity)",
        replyPlaceholder: "Optional email, WhatsApp, or handle...",
        submitBtn: "Send message",
        sendingBtn: "Sending...",
        copyBtn: "Copy structured report",
        copiedOk: "Structured report copied to clipboard.",
        copyFallbackFailed: "Could not copy automatically; please select and copy your message.",
        sentOk: "Message delivered privately to Ekovoz maintainers.",
        emptyMsg: "Please write at least 5 characters before sending.",
        spamUrlError: "Only links to ekovoz.github.io, scriptureearth.org, ebible.org, archive.org, or door43.org are allowed (max 3).",
        honeypotBlocked: "Blocked by anti-bot honeypot.",
        offlineBackup: "Could not reach relay directly (offline or blocked network). Your message is preserved below: tap 'Copy structured report'.",
      };

  const dict = i18nDict && typeof i18nDict === "object" ? i18nDict : {};
  const pick = (key, fallback) => {
    const val = dict[key];
    return typeof val === "string" && val.trim() ? val.trim() : fallback;
  };
  return {
    intro: pick("support.intro", defaults.intro),
    topicLabel: pick("support.topic_label", defaults.topicLabel),
    topicBug: pick("support.topic_bug", defaults.topicBug),
    topicTranslation: pick("support.topic_translation", defaults.topicTranslation),
    topicLanguage: pick("support.topic_language", defaults.topicLanguage),
    topicOffline: pick("support.topic_offline", defaults.topicOffline),
    topicGeneral: pick("support.topic_general", defaults.topicGeneral),
    messageLabel: pick("support.message_label", defaults.messageLabel),
    messagePlaceholder: pick("support.message_placeholder", defaults.messagePlaceholder),
    replyLabel: pick("support.reply_label", defaults.replyLabel),
    replyPlaceholder: pick("support.reply_placeholder", defaults.replyPlaceholder),
    submitBtn: pick("support.submit_btn", defaults.submitBtn),
    sendingBtn: pick("support.sending_btn", defaults.sendingBtn),
    copyBtn: pick("support.copy_btn", defaults.copyBtn),
    copiedOk: pick("support.copied_ok", defaults.copiedOk),
    copyFallbackFailed: defaults.copyFallbackFailed,
    sentOk: pick("support.sent_ok", defaults.sentOk),
    emptyMsg: defaults.emptyMsg,
    spamUrlError: defaults.spamUrlError,
    honeypotBlocked: defaults.honeypotBlocked,
    offlineBackup: pick("support.fallback_notice", defaults.offlineBackup),
  };
}

function buildNonPiiSupportContext(state = {}) {
  const work = String(state?.activeWork || state?.work || "biblia").trim().toLowerCase() || "biblia";
  const lang = String(state?.lang || "es").trim().toLowerCase() || "es";
  const uiLocale = String(state?.uiLocale || "en").trim().toLowerCase() || "en";
  const book = String(state?.book || "JHN").trim().toUpperCase();
  const chapter = Number(state?.chapter || 1);
  const verse = Number(state?.verse || 1);
  const ref = String(state?.ref || `${book}.${chapter}.${verse}`).trim().toUpperCase();
  let route = "";
  let protocol = "https:";
  try {
    if (typeof globalThis?.location === "object" && globalThis.location) {
      route = String(globalThis.location.search || "").slice(0, 160);
      protocol = String(globalThis.location.protocol || "https:").slice(0, 16);
    }
  } catch {
    route = "";
  }
  return { work, lang, ref, ui_locale: uiLocale, route, protocol };
}

function buildStructuredSupportReport({
  topic = "general",
  message = "",
  replyContact = "",
  context = {},
} = {}) {
  return JSON.stringify(
    {
      version: CONTACT_VERSION,
      topic: SUPPORT_TOPICS.includes(topic) ? topic : "general",
      message: String(message || "").trim(),
      reply_contact: String(replyContact || "").trim(),
      context: {
        work: String(context?.work || "biblia"),
        lang: String(context?.lang || "es"),
        ref: String(context?.ref || ""),
        ui_locale: String(context?.ui_locale || "en"),
        route: String(context?.route || ""),
        protocol: String(context?.protocol || "https:"),
      },
    },
    null,
    2,
  );
}

async function submitSupportContact({
  endpoint = "",
  topic = "general",
  message = "",
  replyContact = "",
  context = {},
  websiteHp = "",
  dwellMs = 2000,
  fetchImpl = typeof fetch === "function" ? fetch : null,
  timeoutMs = 10000,
  nowMs = Date.now(),
} = {}) {
  if (String(websiteHp || "").trim().length > 0) {
    return { ok: false, mode: "honeypot", error: "HONEYPOT_BLOCKED" };
  }
  const cleanMsg = String(message || "").trim();
  if (cleanMsg.length < 5 || cleanMsg.length > 2500) {
    return { ok: false, mode: "validation", error: "INVALID_MESSAGE_LENGTH" };
  }
  const urlCheck = validateClientUrlPolicy(cleanMsg);
  if (!urlCheck.ok) {
    return { ok: false, mode: "validation", error: urlCheck.code };
  }
  const cleanReply = String(replyContact || "").trim().slice(0, 160);
  if (cleanReply) {
    const replyUrlCheck = validateClientUrlPolicy(cleanReply, 1);
    if (!replyUrlCheck.ok) {
      return { ok: false, mode: "validation", error: replyUrlCheck.code };
    }
  }
  const cleanTopic = SUPPORT_TOPICS.includes(String(topic || "").trim())
    ? String(topic).trim()
    : "general";

  const payload = {
    version: CONTACT_VERSION,
    topic: cleanTopic,
    message: cleanMsg,
    reply_contact: cleanReply,
    context: {
      work: String(context?.work || "biblia"),
      lang: String(context?.lang || "es"),
      ref: String(context?.ref || ""),
      ui_locale: String(context?.ui_locale || "en"),
      route: String(context?.route || ""),
      protocol: String(context?.protocol || "https:"),
    },
    dwell_ms: Math.max(0, Math.trunc(Number(dwellMs) || 0)),
    website_hp: "",
  };

  return postToInboxRelay({
    endpoint: resolveInboxEndpoint(endpoint),
    payload,
    fetchImpl,
    timeoutMs,
    nowMs,
  });
}

export function bindSupportContactDialog({
  state = {},
  store = null,
  doc = null,
  getEl,
  fetchImpl = typeof fetch === "function" ? fetch : null,
  endpoint = "",
  search = "",
  nowMs = () => Date.now(),
  clipboardImpl = null,
} = {}) {
  const resolve = typeof getEl === "function" ? (id) => getEl(id, doc) : (id) => doc?.getElementById?.(id) || null;
  const activeCopy = () => resolveSupportCopy(state.uiLocale, state.i18nDict);

  const btn = resolve("footerContactBtn");
  const dialog = resolve("supportContactDialog");
  const body = resolve("supportContactDialogBody");
  const closeBtn = resolve("btnCloseSupportDialog");
  if (!btn || !dialog || !body) return false;

  const getNow = typeof nowMs === "function" ? nowMs : () => Number(nowMs) || Date.now();
  let openedAtMs = getNow();
  let lastFocusedEl = null;
  state.supportDraft = state.supportDraft || { topic: "bug", message: "", replyContact: "" };

  const renderForm = () => {
    const copy = activeCopy();
    const draft = state.supportDraft || {};
    openedAtMs = getNow();
    const regime = String(state.empiricalRegime || "R1").toUpperCase();
    const isOfflinePrimary =
      regime === "R3" ||
      regime === "R4" ||
      regime === "R5" ||
      Boolean(state.preferLocalMirror) ||
      (typeof globalThis?.navigator?.onLine === "boolean" && globalThis.navigator.onLine === false);
    const submitCls = isOfflinePrimary ? "uls-chip" : "btn-modal-action";
    const copyCls = isOfflinePrimary ? "btn-modal-action" : "uls-chip";
    const copyBtnHtml = `<button type="button" id="supportCopyReportBtn" class="${copyCls}"${isOfflinePrimary ? ' data-primary-offline="true"' : ""}>${escapeHtml(copy.copyBtn)}</button>`;
    const submitBtnHtml = `<button type="submit" id="btnSubmitSupportReport" class="${submitCls}">${escapeHtml(copy.submitBtn)}</button>`;
    body.innerHTML =
      `<form id="supportContactForm" class="support-contact-form">` +
      `<p class="support-intro">${escapeHtml(copy.intro)}</p>` +
      `<label class="support-field-label">${escapeHtml(copy.topicLabel)}` +
      `<select id="supportTopicSelect" name="topic">` +
      `<option value="bug">${escapeHtml(copy.topicBug)}</option>` +
      `<option value="translation">${escapeHtml(copy.topicTranslation)}</option>` +
      `<option value="language_request">${escapeHtml(copy.topicLanguage)}</option>` +
      `<option value="offline">${escapeHtml(copy.topicOffline)}</option>` +
      `<option value="general">${escapeHtml(copy.topicGeneral)}</option>` +
      `</select></label>` +
      `<label class="support-field-label">${escapeHtml(copy.messageLabel)}` +
      `<textarea id="supportMessageInput" name="message" rows="3" maxlength="2500" placeholder="${escapeHtml(copy.messagePlaceholder)}">${escapeHtml(draft.message || "")}</textarea></label>` +
      `<label class="support-field-label">${escapeHtml(copy.replyLabel)}` +
      `<input type="text" id="supportReplyContactInput" name="reply_contact" maxlength="160" autocomplete="off" value="${escapeHtml(draft.replyContact || "")}" placeholder="${escapeHtml(copy.replyPlaceholder)}" /></label>` +
      `<label class="support-honeypot-field" hidden aria-hidden="true">Website<input type="text" id="supportHoneypotInput" name="website_hp" tabindex="-1" autocomplete="off" /></label>` +
      `<div class="support-form-actions ek-row-wrap">` +
      `${isOfflinePrimary ? copyBtnHtml + submitBtnHtml : submitBtnHtml + copyBtnHtml}` +
      `</div>` +
      `<div id="supportRelayHealthStatus" class="ek-meta" role="status" aria-live="polite"></div>` +
      `<div id="supportReportStatus" role="status" aria-live="polite"></div>` +
      `</form>`;
    const topicEl = resolve("supportTopicSelect");
    const msgInput = resolve("supportMessageInput");
    const replyInput = resolve("supportReplyContactInput");
    if (topicEl && draft.topic) topicEl.value = draft.topic;
    const syncDraft = () => {
      state.supportDraft = {
        topic: String(topicEl?.value || "bug"),
        message: String(msgInput?.value || ""),
        replyContact: String(replyInput?.value || ""),
      };
    };
    topicEl?.addEventListener?.("change", syncDraft);
    msgInput?.addEventListener?.("input", syncDraft);
    replyInput?.addEventListener?.("input", syncDraft);
  };

  const closeSupportModal = () => {
    if (typeof dialog.close === "function") {
      try { if (dialog.open) dialog.close(); } catch { dialog.open = false; }
    } else {
      dialog.open = false;
    }
    dialog.setAttribute?.("hidden", "");
    state.activeModal = null;
    store?.setState?.({ activeModal: null }, "modal");
    lastFocusedEl?.focus?.();
  };

  const openModal = () => {
    lastFocusedEl = doc?.activeElement || btn;
    renderForm();
    const healthEl = resolve("supportRelayHealthStatus");
    if (healthEl) {
      healthEl.setAttribute?.("data-relay-reachable", "idle");
      healthEl.textContent = "";
    }
    state.activeModal = "support";
    store?.setState?.({ activeModal: "support" }, "modal");
    if (typeof dialog.showModal === "function") {
      try {
        if (!dialog.open) dialog.showModal();
      } catch {
        dialog.open = true;
      }
    } else {
      dialog.open = true;
      dialog.removeAttribute?.("hidden");
    }
  };

  renderForm();

  if (!btn._supportOpenBound && typeof btn.addEventListener === "function") {
    btn._supportOpenBound = true;
    btn.addEventListener("click", openModal);
  }

  if (!body._supportClickBound && typeof body.addEventListener === "function") {
    body._supportClickBound = true;
    body.addEventListener("click", async (e) => {
      const targetId = e?.target?.id;
      if (targetId !== "supportCopyReportBtn") return;
      const copy = activeCopy();
      const status = resolve("supportReportStatus");
      const msg = String(resolve("supportMessageInput")?.value || "").trim();
      const topic = String(resolve("supportTopicSelect")?.value || "general");
      const replyContact = String(resolve("supportReplyContactInput")?.value || "").trim();
      const report = buildStructuredSupportReport({
        topic,
        message: msg,
        replyContact,
        context: buildNonPiiSupportContext(state),
      });
      const clip = clipboardImpl || globalThis?.navigator?.clipboard || null;
      if (clip && typeof clip.writeText === "function") {
        try {
          await clip.writeText(report);
          if (status) status.textContent = copy.copiedOk;
          return;
        } catch {
          // continúa al respaldo de mensaje amigable
        }
      }
      if (status) status.textContent = copy.copyFallbackFailed;
    });
  }

  if (!body._supportSubmitBound && typeof body.addEventListener === "function") {
    body._supportSubmitBound = true;
    body.addEventListener("submit", async (e) => {
      e?.preventDefault?.();
      const copy = activeCopy();
      const hp = resolve("supportHoneypotInput");
      const status = resolve("supportReportStatus");
      const submitBtn = resolve("btnSubmitSupportReport");

      if (hp && String(hp.value || "").trim().length > 0) {
        if (status) {
          status.textContent = copy.honeypotBlocked;
          status.setAttribute?.("data-honeypot-blocked", "true");
        }
        return;
      }

      const msgEl = resolve("supportMessageInput");
      const msg = String(msgEl?.value || "").trim();
      const topic = String(resolve("supportTopicSelect")?.value || "bug");
      const replyEl = resolve("supportReplyContactInput");
      const replyContact = String(replyEl?.value || "").trim();

      if (msg.length < 5) {
        if (status) {
          status.textContent = copy.emptyMsg;
          status.setAttribute?.("data-honeypot-blocked", "false");
        }
        return;
      }

      if (submitBtn) {
        submitBtn.disabled = true;
        submitBtn.textContent = copy.sendingBtn;
      }
      if (status) {
        const isEn = !normalizeContactLocale(state.uiLocale).startsWith("es");
        status.textContent = isEn
          ? "Running anti-spam verification..."
          : "Preparando verificación anti-spam...";
      }

      const dwellMs = Math.max(0, getNow() - openedAtMs);
      const res = await submitSupportContact({
        endpoint,
        topic,
        message: msg,
        replyContact,
        context: buildNonPiiSupportContext(state),
        websiteHp: "",
        dwellMs,
        fetchImpl,
        nowMs: getNow(),
      });

      if (submitBtn) {
        submitBtn.disabled = false;
        submitBtn.textContent = copy.submitBtn;
      }

      if (!status) return;
      status.setAttribute?.("data-honeypot-blocked", "false");
      if (res.ok) {
        status.textContent = copy.sentOk;
        status.setAttribute?.("data-delivery-mode", res.channel || "relay_submitted");
        if (msgEl) msgEl.value = "";
        if (replyEl) replyEl.value = "";
        state.supportDraft = { topic: "bug", message: "", replyContact: "" };
        return;
      }

      if (res.error === "LINKS_NOT_ALLOWED" || res.error === "TOO_MANY_URLS" || res.error === "MALFORMED_URL") {
        status.textContent = copy.spamUrlError;
        status.setAttribute?.("data-delivery-mode", "validation_error");
        return;
      }

      // Nunca borrar msgEl ante fallo o bloqueo en R3-R5; ofrecer copia 1-toque.
      status.textContent = copy.offlineBackup;
      status.setAttribute?.("data-delivery-mode", res.mode || "offline_backup_required");
    });
  }

  if (closeBtn && !closeBtn._supportCloseBound && typeof closeBtn.addEventListener === "function") {
    closeBtn._supportCloseBound = true;
    closeBtn.addEventListener("click", closeSupportModal);
  }
  if (!dialog._supportEscTrapBound) {
    dialog._supportEscTrapBound = true;
    dialog.addEventListener?.("cancel", (ev) => {
      ev?.preventDefault?.();
      closeSupportModal();
    });
    const onKeyDown = (ev) => {
      if (!dialog.open) return;
      if (ev?.key === "Escape") {
        ev.preventDefault?.();
        ev.stopPropagation?.();
        closeSupportModal();
        return;
      }
      if (ev?.key === "Tab" && typeof dialog.querySelectorAll === "function") {
        const focusables = Array.from(dialog.querySelectorAll('a[href],button:not([disabled]),input:not([disabled]):not([type="hidden"]),select:not([disabled]),textarea:not([disabled])')).filter((el) => !el.hidden);
        if (!focusables.length) return;
        const first = focusables[0], last = focusables[focusables.length - 1];
        if (ev.shiftKey && doc?.activeElement === first) { ev.preventDefault?.(); last.focus?.(); }
        else if (!ev.shiftKey && doc?.activeElement === last) { ev.preventDefault?.(); first.focus?.(); }
      }
    };
    doc?.addEventListener?.("keydown", onKeyDown, true);
    doc?.defaultView?.addEventListener?.("keydown", onKeyDown, true);
  }

  const rawSearch = String(search || (typeof globalThis?.location?.search === "string" ? globalThis.location.search : "")).trim();
  if (rawSearch) {
    try {
      const q = new URLSearchParams(rawSearch.replace(/^\?/, ""));
      if (String(q.get("modal") || "").trim().toLowerCase() === "support") {
        openModal();
      }
    } catch {
      // ignora querystring malformado
    }
  }
  return true;
}
