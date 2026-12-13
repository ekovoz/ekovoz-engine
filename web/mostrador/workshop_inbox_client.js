// ============================================================================
// web/mostrador/workshop_inbox_client.js — Cliente Efímero y Anónimo del Taller Comunitario
// Decisiones D1-WSH1, D2-WSH1, D3-WSH1, D8-WSH1 · SLICE-EKO-WSH1-01
// ============================================================================

import {
  postToInboxRelay,
  resolveInboxEndpoint,
  validateClientUrlPolicy,
} from "./inbox_relay_transport.js";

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

/**
 * Envía el lote al Relay anónimo de Cloudflare hacia `ekovoz/ekovoz-inbox`.
 * Limpia `sessionStorage` al recibir 200/201; preserva la bandeja intacta ante fallo/offline.
 */
/**
 * Sondea `/health` del relay comunitario de manera perezosa (solo bajo demanda, 0 B en boot).
 */
export async function probeInboxRelayHealthLazy({
  endpoint = "",
  fetchImpl = typeof fetch === "function" ? fetch : null,
  timeoutMs = 4000,
  regime = "R1",
} = {}) {
  const normRegime = String(regime || "R1").trim().toUpperCase();
  if (/^R[345]$/.test(normRegime)) {
    return { ok: false, reachable: false, skippedByRegime: true, regime: normRegime, status: 0 };
  }
  const cleanEndpoint = resolveInboxEndpoint(endpoint).replace(/\/+$/, "");
  if (typeof fetchImpl !== "function") {
    return { ok: false, reachable: false, status: 0, error: "FETCH_UNAVAILABLE" };
  }
  const ac = typeof AbortController === "function" ? new AbortController() : null;
  const timer = ac ? setTimeout(() => ac.abort(), timeoutMs) : null;
  try {
    const res = await fetchImpl(`${cleanEndpoint}/health`, {
      method: "GET",
      signal: ac?.signal,
    });
    const ok = Boolean(res?.ok || (res?.status >= 200 && res?.status < 300));
    let data = null;
    try {
      data = typeof res?.json === "function" ? await res.json() : null;
    } catch {
      data = null;
    }
    return { ok, reachable: ok, status: Number(res?.status || 0), data };
  } catch (err) {
    return { ok: false, reachable: false, status: 0, error: String(err?.message || err || "NETWORK_ERROR") };
  } finally {
    if (timer !== null) clearTimeout(timer);
  }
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
