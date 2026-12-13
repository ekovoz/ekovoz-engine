// ============================================================================
// web/mostrador/support_contact_modal.js — Modal Discreto de Contacto E2E
// Decisiones D5-INB..D14-INB · 0 proton.me · 0 PII por defecto · 0 trackers
// ============================================================================

import { postToInboxRelay, resolveInboxEndpoint, validateClientUrlPolicy } from "./inbox_relay_transport.js";
import { probeInboxRelayHealthLazy } from "./workshop_inbox_client.js";

const CONTACT_VERSION = "ekovoz-contact-v1";
const SUPPORT_TOPICS = Object.freeze(["bug", "translation", "language_request", "offline", "general"]);

function escapeHtml(raw) {
  return String(raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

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

function isEndpointPermittedByDocumentCsp(endpoint = "", doc = null) {
  const targetDoc = doc || globalThis.document || null;
  if (!targetDoc || typeof targetDoc.querySelector !== "function") return true;
  const metaContent = String(
    targetDoc.querySelector('meta[http-equiv="Content-Security-Policy"]')?.getAttribute?.("content") || "",
  ).trim();
  if (!metaContent) return true;
  const connectDirective = metaContent
    .split(";")
    .map((part) => part.trim())
    .find((part) => /^connect-src(?:\s|$)/i.test(part));
  if (!connectDirective) return true;
  const tokens = connectDirective.split(/\s+/).slice(1).filter(Boolean);
  if (tokens.includes("*")) return true;
  let targetOrigin = "";
  try {
    targetOrigin = new URL(resolveInboxEndpoint(endpoint)).origin;
  } catch {
    targetOrigin = "";
  }
  if (!targetOrigin) return false;
  if (tokens.includes(targetOrigin)) return true;
  if (tokens.includes("'self'") && String(targetDoc.location?.origin || "") === targetOrigin) return true;
  return false;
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

  const aboutHost = resolve("aboutGuidesVerifyDynamicHost");
  if (aboutHost) {
    const isEs = normalizeContactLocale(state.uiLocale).startsWith("es");
    aboutHost.innerHTML =
      `<div class="ek-stack-xs">` +
      `<p class="ek-meta ek-m-0">${isEs ? "Verificación abierta: firma local Ed25519 + recibo Merkle SHA-256 + aviso Convenio de Berna 15.3 y las 34 guías llms/*.md." : "Open verification: local Ed25519 signature + Merkle SHA-256 receipt + Berne 15.3 open-authorship metadata and 34 llms/*.md technical guides."}</p>` +
      `<a class="uls-chip" href="packs/packs_manifest.json" target="_blank" rel="noopener">${isEs ? "Manifiesto Ed25519 + Merkle de .ekpack" : "Ed25519 + Merkle packs manifest"}</a>` +
      `</div>`;
  }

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
      `<button type="submit" id="btnSubmitSupportReport" class="btn-modal-action">${escapeHtml(copy.submitBtn)}</button>` +
      `<button type="button" id="supportCopyReportBtn" class="uls-chip">${escapeHtml(copy.copyBtn)}</button>` +
      `<button type="button" id="btnCheckRelayHealth" class="uls-chip">${escapeHtml(normalizeContactLocale(state.uiLocale).startsWith("es") ? "Verificar buzón" : "Check relay")}</button>` +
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
      const isEn = !normalizeContactLocale(state.uiLocale).startsWith("es");
      healthEl.setAttribute?.("data-relay-reachable", "idle");
      healthEl.textContent = !isEndpointPermittedByDocumentCsp(endpoint, doc)
        ? (isEn
          ? "Strict offline mode — use “Copy report” (1 tap) without losing your message."
          : "Modo sin conexión estricto — usa «Copiar reporte» (1 toque) sin perder tu mensaje.")
        : (isEn
          ? "No automatic probe sent. Click “Check relay” or submit directly."
          : "Sin sondas automáticas al abrir. Pulsa «Verificar buzón» o envía directo.");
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
      if (targetId === "btnCheckRelayHealth") {
        const healthEl = resolve("supportRelayHealthStatus");
        const isEn = !normalizeContactLocale(state.uiLocale).startsWith("es");
        if (!healthEl || typeof fetchImpl !== "function" || !isEndpointPermittedByDocumentCsp(endpoint, doc)) {
          if (healthEl) {
            healthEl.setAttribute?.("data-relay-reachable", "false");
            healthEl.textContent = isEn ? "Direct check unavailable offline." : "Verificación directa no disponible sin conexión.";
          }
          return;
        }
        healthEl.textContent = isEn ? "Checking community inbox..." : "Verificando buzón comunitario...";
        const h = await probeInboxRelayHealthLazy({
          endpoint,
          fetchImpl,
          regime: state?.empiricalRegime || (state?.stealthMode ? "R4" : "R1"),
        }).catch(() => ({ reachable: false }));
        healthEl.setAttribute?.("data-relay-reachable", h.reachable ? "true" : "false");
        healthEl.textContent = h.reachable
          ? (isEn ? "Direct submission channel online." : "Canal directo de envío disponible.")
          : (isEn ? "Relay offline — use “Copy report” (1 tap) for offline sharing." : "Relay sin conexión — usa «Copiar reporte» (1 toque) sin perder tu mensaje.");
        return;
      }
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
