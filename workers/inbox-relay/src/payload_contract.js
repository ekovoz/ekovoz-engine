// ============================================================================
// workers/inbox-relay/src/payload_contract.js — Contratos Ekovoz & Higiene SMTP
// Kernel puro Zero-Network · Anti-CRLF (Composition Kills USENIX '20) · Allowlist
// ============================================================================

export const BATCH_VERSION = "ekovoz-batch-v1";
export const CONTACT_VERSION = "ekovoz-contact-v1";
export const MAX_BODY_BYTES = 32768;
export const MAX_CONTACT_BODY_BYTES = 20480; // 20 KB = 160 kbit certificado (9D)
export const MAX_ITEMS_PER_BATCH = 40;
export const MAX_URLS_PER_MESSAGE = 3;

export const ECOSYSTEM_ALLOWED_HOSTS = new Set([
  "ekovoz.github.io",
  "scriptureearth.org",
  "ebible.org",
  "archive.org",
  "door43.org",
  "unfoldingword.org",
]);

export const VALID_REASON_TAGS = new Set([
  "naturalness",
  "archaic",
  "original_meaning",
  "spelling",
  "other",
]);

export const VALID_CONTACT_TOPICS = new Set([
  "bug",
  "translation",
  "language_request",
  "offline",
  "general",
]);

const ISO_LANG_RE = /^[a-z]{2,3}(?:-[a-z0-9]+)?$/;
const OSIS_REF_RE = /^[1-3]?[A-Z]{2,3}\.\d+\.\d+$/;
const DAY_RE = /^\d{4}-\d{2}-\d{2}$/;
const URL_TOKEN_RE = /(?:https?:\/\/[^\s<>"'`]+|www\.[^\s<>"'`]+)/gi;

export function stripCrlf(value, maxLen = 2500) {
  const cleaned = String(value ?? "")
    .replace(/[\r\n\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]+/g, " ")
    .replace(/\s+/g, " ")
    .trim();
  return cleaned.slice(0, maxLen);
}

export function stripMultilineControl(value, maxLen = 2500) {
  const cleaned = String(value ?? "")
    .replace(/\r\n?/g, "\n")
    .replace(/[\u0000-\u0008\u000B\u000C\u000E-\u001F\u007F]+/g, "")
    .trim();
  return cleaned.slice(0, maxLen);
}

function isAllowedEcosystemHost(hostname) {
  const clean = String(hostname || "").trim().toLowerCase().replace(/\.$/, "");
  if (!clean) return false;
  for (const allowed of ECOSYSTEM_ALLOWED_HOSTS) {
    if (clean === allowed || clean.endsWith(`.${allowed}`)) {
      return true;
    }
  }
  return false;
}

export function validateUrlPolicy(text, maxUrls = MAX_URLS_PER_MESSAGE) {
  const matches = String(text || "").match(URL_TOKEN_RE) || [];
  if (matches.length > maxUrls) {
    return { ok: false, error: `Contains too many URLs (max ${maxUrls}).` };
  }
  for (const raw of matches) {
    const candidate = raw.toLowerCase().startsWith("www.") ? `https://${raw}` : raw;
    let parsed = null;
    try {
      parsed = new URL(candidate);
    } catch {
      return { ok: false, error: "Contains malformed URL." };
    }
    if (parsed.protocol !== "https:" && parsed.protocol !== "http:") {
      return { ok: false, error: "Contains disallowed URL protocol." };
    }
    if (!isAllowedEcosystemHost(parsed.hostname)) {
      return { ok: false, error: `Disallowed external URL host: ${parsed.hostname}` };
    }
  }
  return { ok: true, count: matches.length };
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
    const ref = stripCrlf(raw.ref, 24).toUpperCase();
    if (!OSIS_REF_RE.test(ref)) {
      return { ok: false, error: `Item ${i} has invalid OSIS ref.` };
    }
    const strongId = stripCrlf(raw.strong_id, 16).toUpperCase();
    const oldText = stripMultilineControl(raw.old_text, 1200);
    const newText = stripMultilineControl(raw.new_text, 1200);
    const note = stripMultilineControl(raw.note, 400);
    const reasonTag = VALID_REASON_TAGS.has(String(raw.reason_tag || "").trim())
      ? String(raw.reason_tag).trim()
      : "naturalness";

    if (String(raw.old_text || "").trim().length > 1200 || String(raw.new_text || "").trim().length > 1200 || String(raw.note || "").trim().length > 400) {
      return { ok: false, error: `Item ${i} exceeds length limits.` };
    }
    for (const fieldVal of [oldText, newText, note]) {
      const urlCheck = validateUrlPolicy(fieldVal);
      if (!urlCheck.ok) {
        return { ok: false, error: `Item ${i} ${urlCheck.error}` };
      }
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

export function validateIncomingContact(payload) {
  if (!payload || typeof payload !== "object" || Array.isArray(payload)) {
    return { ok: false, error: "Payload must be a JSON object." };
  }
  if (payload.version !== CONTACT_VERSION) {
    return { ok: false, error: `Unsupported version; expected ${CONTACT_VERSION}.` };
  }
  const topic = stripCrlf(payload.topic || "general", 32).toLowerCase();
  if (!VALID_CONTACT_TOPICS.has(topic)) {
    return { ok: false, error: "Invalid contact topic." };
  }
  const rawMessage = String(payload.message || "").trim();
  if (rawMessage.length < 5 || rawMessage.length > 2500) {
    return { ok: false, error: "message must be between 5 and 2500 characters." };
  }
  const message = stripMultilineControl(rawMessage, 2500);
  const urlCheck = validateUrlPolicy(message);
  if (!urlCheck.ok) {
    return { ok: false, error: urlCheck.error };
  }

  const rawReply = String(payload.reply_contact || "").trim();
  if (rawReply.length > 160) {
    return { ok: false, error: "reply_contact must not exceed 160 characters." };
  }
  const replyContact = stripCrlf(rawReply, 160);
  if (replyContact) {
    const replyUrlCheck = validateUrlPolicy(replyContact, 1);
    if (!replyUrlCheck.ok) {
      return { ok: false, error: `reply_contact: ${replyUrlCheck.error}` };
    }
  }

  const rawCtx = payload.context && typeof payload.context === "object" ? payload.context : {};
  const context = {
    work: stripCrlf(rawCtx.work || "biblia", 24).toLowerCase(),
    lang: stripCrlf(rawCtx.lang || "es", 24).toLowerCase(),
    ref: stripCrlf(rawCtx.ref || "", 24).toUpperCase(),
    ui_locale: stripCrlf(rawCtx.ui_locale || "es", 24).toLowerCase(),
    route: stripCrlf(rawCtx.route || "", 160),
    protocol: stripCrlf(rawCtx.protocol || "https:", 16).toLowerCase(),
  };

  return {
    ok: true,
    contact: {
      version: CONTACT_VERSION,
      topic,
      message,
      reply_contact: replyContact,
      context,
    },
  };
}

export function formatContactEmailText(contact, { fallbackReason = "" } = {}) {
  const prefix = fallbackReason ? `[${stripCrlf(fallbackReason, 32)}] ` : "";
  const langTag = stripCrlf(contact?.context?.lang || "es", 16) || "es";
  const topicTag = stripCrlf(contact?.topic || "general", 32) || "general";
  const subject = stripCrlf(`${prefix}[Ekovoz Contacto · ${topicTag}] [${langTag}]`, 140);

  const lines = [
    "Nuevo mensaje recibido desde Ekovoz Web (canal discreto sin rastreadores)",
    "========================================================================",
    `Categoría: ${topicTag}`,
    `Idioma / Obra: ${langTag} · ${contact?.context?.work || "biblia"} (${contact?.context?.ref || "-"})`,
    `UI Locale / Protocolo: ${contact?.context?.ui_locale || "es"} · ${contact?.context?.protocol || "https:"}`,
    `Ruta técnica: ${contact?.context?.route || "-"}`,
    `Contacto opcional para responder: ${contact?.reply_contact || "(anónimo — no dejó contacto)"}`,
    "",
    "Mensaje:",
    "--------",
    contact.message,
    "",
    "------------------------------------------------------------------------",
    "AVISO DE PRIVACIDAD (D8 / D4-INB): Este relay NO configura Reply-To directo.",
    "No respondas desde tu Gmail personal si deseas mantener tu correo oculto.",
  ];
  return { subject, text: lines.join("\n") };
}

export function formatBatchAlertEmailText(batch, { issueNumber = null, fallbackReason = "" } = {}) {
  const isFallback = Boolean(fallbackReason);
  const prefix = isFallback ? `[${stripCrlf(fallbackReason, 32)}] ` : "";
  const subject = stripCrlf(
    `${prefix}[Ekovoz Taller · ${batch.lang}] (${batch.items.length} ítems${issueNumber ? ` · Issue #${issueNumber}` : ""})`,
    140,
  );
  const lines = [
    isFallback
      ? `ALERTA DE FALLBACK: GitHub Issues falló (${fallbackReason}); se entrega el lote completo aquí para cero pérdida.`
      : `Se recibió un lote comunitario en ekovoz/ekovoz-inbox${issueNumber ? ` (Issue #${issueNumber})` : ""}.`,
    `Idioma: ${batch.lang} | UI: ${batch.ui_locale} | Día: ${batch.created_at_day} | Ítems: ${batch.items.length}`,
    "",
  ];
  if (isFallback) {
    lines.push(JSON.stringify(batch, null, 2));
  } else {
    for (const item of batch.items.slice(0, 5)) {
      lines.push(`- [${item.kind}] ${item.ref}: ${stripCrlf(item.new_text || item.old_text || "", 120)}`);
    }
  }
  return { subject, text: lines.join("\n") };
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

export function formatContactGithubIssuePayload(contact, { fallbackReason = "" } = {}) {
  const tag = fallbackReason ? `[${stripCrlf(fallbackReason, 32)}] ` : "";
  const langTag = stripCrlf(contact?.context?.lang || "es", 16) || "es";
  const title = `${tag}[EKOVOZ-CONTACT] [${contact.topic}] [${langTag}]`;
  const labels = ["contact-report", "inbox-pending", `topic:${contact.topic}`];
  if (fallbackReason) labels.push("fallback-email-quota");
  const { text } = formatContactEmailText(contact, { fallbackReason });
  const body = ["```text", text, "```"].join("\n");
  return { title, body, labels };
}
