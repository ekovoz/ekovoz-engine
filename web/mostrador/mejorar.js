import {
  svgIcon,
  escapeHtml,
  canonicalOrdinalOf,
  canonicalRefOfOrdinal,
} from "./bridge_and_chapter.js";
import { resolvePrimaryStrongForVerse } from "./drawer_study.js";
import { isClosedClassFunctionTag, extractVerseKeyWords, resolveDefaultStrongForPassage } from "./estudio.js";
import {
  sanitizePipeField,
  computeSisterWorksCascade,
  hydrateFieldWorkshopStpLexicon,
  UNCERTAINTY_QUEUE_60,
} from "./mejorar_locks_pda.js";
import { resolveActiveWorkDrawerContext } from "./state_store.js";
import { projectSurfaceLayoutFromState } from "./surface_compositor.js";
import { createLatestSlotRunner } from "./surface_contracts.js";
import {
  renderStorageAndRelayBoundaryHtml,
  WORKSHOP_INBOX_DEFAULT_ENDPOINT,
  WORKSHOP_REASON_TAGS,
  validateWorkshopProposalInput,
  loadWorkshopTray,
  clearWorkshopTray,
  removeWorkshopTrayItem,
  enqueueWorkshopApproval,
  enqueueWorkshopSuggestion,
  buildCommunityReviewBatch,
  formatWorkshopBatchHumanText,
  serializeWorkshopBatchJson,
  buildDirectGithubBatchIssueUrl,
  submitWorkshopBatch,
} from "./workshop_inbox_and_support.js";

// --- [mejorar_renderers.js] ---
// ============================================================================
// web/mostrador/mejorar_renderers.js — Renderizadores Humanos de 3 Pestañas (Taller WSH1)
// 1. Sugerir · 2. Por revisar (idioma activo) · 3. Enviar (bandeja efímera anónima)
// Decisiones D1-WSH1, D3-WSH1, D5-WSH1, D6-WSH1, D8-WSH1 · SLICE-EKO-WSH1-08
// ============================================================================

function esc(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export const IMPROVE_I18N_FALLBACKS = {
  "workshop.subtab.patch": "1. Suggest",
  "workshop.subtab.ladder": "To review",
  "workshop.subtab.audit": "2. Send",
  "improve.title": "Suggest a translation improvement",
  "improve.subtitle": "Anonymous community contribution · No account required",
  "improve.current": "Current verse text:",
  "improve.proposed": "Your suggested wording:",
  "improve.reason_label": "Reason (optional):",
  "improve.note": "Brief note (optional, no personal info):",
  "improve.add_to_tray": "+ Add to my submission",
};

export const IMPROVE_I18N_FALLBACKS_ES = {
  "workshop.subtab.patch": "1. Sugerir",
  "workshop.subtab.ladder": "Por revisar",
  "workshop.subtab.audit": "2. Enviar",
  "improve.title": "Sugerir una mejora de traducción",
  "improve.subtitle": "Aporte comunitario anónimo · Sin cuenta ni correo",
  "improve.current": "Texto actual del versículo:",
  "improve.proposed": "Tu propuesta de mejora:",
  "improve.reason_label": "Motivo (opcional):",
  "improve.note": "Comentario breve (opcional, sin datos personales):",
  "improve.add_to_tray": "+ Agregar a mi envío",
};

const MATURE_LANG_PRIORITY_VERSES = [
  { rank: 1, verse_id: "JHN.1.1", note_es: "Inicio del Evangelio de Juan", note_en: "Opening of John's Gospel" },
  { rank: 2, verse_id: "GEN.1.1", note_es: "Apertura de Génesis", note_en: "Opening of Genesis" },
  { rank: 3, verse_id: "PSA.23.1", note_es: "Salmo 23 · Lenguaje pastoral", note_en: "Psalm 23 · Pastoral wording" },
  { rank: 4, verse_id: "MAT.5.3", note_es: "Bienaventuranzas", note_en: "Beatitudes" },
  { rank: 5, verse_id: "ROM.8.1", note_es: "Carta a los Romanos · Claridad", note_en: "Romans · Clarity" },
  { rank: 6, verse_id: "ACT.5.8", note_es: "Diálogo narrativo en Hechos", note_en: "Dialogue in Acts" },
];

export function formatHumanReviewSummaryText({ lang = "es", items = [], reviews = [], uiLocale = "es" } = {}) {
  const normalized = Array.isArray(items) && items.length > 0
    ? items
    : (Array.isArray(reviews) ? reviews : []).map((r) => ({
      kind: r?.status === "approved" ? "approved" : "suggestion",
      lang,
      ref: String(r?.ref || "GEN.1.1").toUpperCase(),
      old_text: r?.oldText || "",
      new_text: r?.newText || "",
      reason_tag: "naturalness",
      note: r?.note || "",
    }));
  const batch = buildCommunityReviewBatch({ lang, uiLocale, items: normalized });
  return formatWorkshopBatchHumanText(batch, uiLocale);
}

export function buildGithubPatchIssueUrl({
  repo = "ekovoz/ekovoz",
  lang = "es",
  ref = "GEN.1.1",
  strongId = "",
  oldSurface = "",
  newSurface = "",
  note = "",
  uiLocale = "es",
} = {}) {
  const batch = buildCommunityReviewBatch({
    lang,
    uiLocale,
    items: [
      {
        kind: newSurface ? "suggestion" : "approved",
        lang,
        ref,
        strong_id: strongId,
        old_text: oldSurface,
        new_text: newSurface,
        reason_tag: "naturalness",
        note,
      },
    ],
  });
  return buildDirectGithubBatchIssueUrl(batch, repo);
}

export function renderBeforeAfterDiffHtml(oldText = "", newText = "", uiLocale = "es") {
  const cleanOld = String(oldText || "").trim();
  const cleanNew = String(newText || "").trim();
  if (!cleanNew || cleanNew === cleanOld) return "";
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  return (
    `<div class="workshop-diff-box ek-stack-xs">` +
    `<strong class="ek-title-sm">${isEn ? "Before / After comparison" : "Comparación Antes / Después"}</strong>` +
    `<div><span class="ek-meta">${isEn ? "Current:" : "Actual:"}</span> <del>${esc(cleanOld)}</del></div>` +
    `<div><span class="ek-meta">${isEn ? "Suggested:" : "Propuesta:"}</span> <ins><strong>${esc(cleanNew)}</strong></ins></div>` +
    `</div>`
  );
}

export function renderWorkshopReviewContextCardHtml({
  refLabel = "",
  activeLang = "es",
  bridgeLang = "",
  bridgeVerseText = "",
  keyWords = [],
  activeStrongId = "",
  isApproved = false,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanBridge = String(bridgeVerseText || "").trim();
  const showBridge = Boolean(
    cleanBridge && String(bridgeLang || "").toLowerCase() !== String(activeLang || "").toLowerCase(),
  );
  const bridgeHtml = showBridge
    ? `<div class="ek-stack-xs"><span class="ek-meta"><strong>${isEn ? `Reference (${String(bridgeLang).toUpperCase()})` : `Referencia (${String(bridgeLang).toUpperCase()})`}:</strong> ${esc(cleanBridge)}</span></div>`
    : "";
  const activeUpper = String(activeStrongId || "").trim().toUpperCase();
  const chipsHtml = (Array.isArray(keyWords) ? keyWords : [])
    .slice(0, 2)
    .map((kw) => {
      const sId = String(kw?.strongId || "").trim().toUpperCase();
      const selected = Boolean(sId && sId === activeUpper);
      const label = String(kw?.gloss || kw?.orig || "").trim();
      const titleHint = kw?.orig && kw?.gloss ? ` title="${esc(`${kw.orig}${kw.translit && kw.translit !== "∅" ? ` (${kw.translit})` : ""}`)}"` : "";
      return `<button type="button" class="uls-chip workshop-chip-btn" data-review-keyword-strong="${esc(sId)}" aria-pressed="${selected ? "true" : "false"}"${titleHint}>${esc(label)}</button>`;
    })
    .join(" ");
  const keywordsSection = chipsHtml
    ? `<div class="ek-stack-xs"><span class="ek-meta">${isEn ? "Key words in this passage:" : "Palabras clave del pasaje:"}</span><span class="ek-meta">${isEn ? "Tap a word to focus your review on it." : "Toca una palabra para enfocar tu revisión en ella."}</span><div class="ek-row-wrap">${chipsHtml}</div></div>`
    : "";
  const approveLabel = isApproved
    ? isEn ? `${svgIcon("check", { size: 14 })} Added: Sounds clear` : `${svgIcon("check", { size: 14 })} Agregado: Se entiende claro`
    : isEn ? `${svgIcon("check", { size: 14 })} Sounds clear` : `${svgIcon("check", { size: 14 })} Se entiende claro`;
  return (
    `<section id="workshopReviewContextCard" class="ek-card-muted ek-stack-xs ek-mb-sm" data-review-ref="${esc(refLabel)}">` +
    `${bridgeHtml}` +
    `${keywordsSection}` +
    `<div class="ek-row-wrap">` +
    `<button type="button" id="btnApproveVerseReview" class="uls-chip workshop-chip-btn" aria-pressed="${isApproved ? "true" : "false"}">${approveLabel}</button>` +
    `</div>` +
    `</section>`
  );
}

function buildWorkshopReviewContextCardForState({
  state = {},
  osis = "",
  targetVerseNum = 1,
  keyWords = [],
  activeStrongId = "",
  trayItems = [],
} = {}) {
  const activeLang = String(state.lang || "es").trim().toLowerCase();
  const bridgeLang = String(state.bridgeLang || state.lastBridgeChapter?.lang || "es").trim();
  const rawBridge = state.lastBridgeChapter?.verses || state.lastNavResult?.bridgeChapter?.verses || null;
  const bridgeVerseText = String(
    (Array.isArray(rawBridge)
      ? rawBridge.find((v) => Number(v?.start ?? v?.verse) === targetVerseNum)?.text
      : rawBridge?.[String(targetVerseNum)]) || "",
  ).trim();
  const inTrayApproved = (Array.isArray(trayItems) ? trayItems : []).some(
    (it) => it?.kind === "approved" && it?.lang === activeLang && it?.ref === osis,
  );
  const approvedList = Array.isArray(state.sessionApprovedVerses) ? state.sessionApprovedVerses : [];
  return renderWorkshopReviewContextCardHtml({
    refLabel: osis,
    activeLang: state.lang || "es",
    bridgeLang,
    bridgeVerseText,
    keyWords,
    activeStrongId,
    isApproved: inTrayApproved || approvedList.includes(osis),
    uiLocale: state.uiLocale || "es",
  });
}

function syncWorkshopBeforeAfterPreview(targetDoc, getEl, oldSurface, newSurface, uiLocale = "es") {
  const el = typeof getEl === "function" ? getEl("workshopBeforeAfterPreview", targetDoc) : null;
  if (!el) return "";
  const html = renderBeforeAfterDiffHtml(oldSurface, newSurface, uiLocale);
  el.innerHTML = html;
  if (html) el.removeAttribute?.("hidden");
  else el.setAttribute?.("hidden", "");
  return html;
}

export function renderImproveDrawerHtml({
  i18n = null,
  t: customT = null,
  lang = "es",
  locale = "es",
  ref = "",
  osis = "",
  strongId = "",
  currentVerseText = "",
  currentSurface = "",
  proposedSurface = "",
  newSurface = "",
  reasonTag = "naturalness",
  note = "",
} = {}) {
  const resolvedRef = sanitizePipeField(ref || osis || "JHN.1.1").toUpperCase();
  const cleanLang = sanitizePipeField(lang || "es").toLowerCase() || "es";
  const resolvedVerseText = String(currentVerseText || currentSurface || "");
  const resolvedProposedSurface = String(proposedSurface || newSurface || "");
  const isEn = String(locale || "es").trim().toLowerCase().startsWith("en");
  const fallbackDict = isEn ? IMPROVE_I18N_FALLBACKS : IMPROVE_I18N_FALLBACKS_ES;
  const t = (k, vars) => {
    const raw =
      i18n && typeof i18n.t === "function"
        ? i18n.t(k, vars)
        : typeof customT === "function"
          ? customT(k, vars)
          : k;
    if (!raw || raw === k || String(raw).startsWith("improve.")) {
      return fallbackDict[k] || IMPROVE_I18N_FALLBACKS[k] || String(raw || k);
    }
    return raw;
  };
  const reasonOptions = WORKSHOP_REASON_TAGS.map(
    (r) =>
      `<option value="${esc(r.id)}"${r.id === reasonTag ? " selected" : ""}>${esc(isEn ? r.en : r.es)}</option>`,
  ).join("");

  return (
    `<section class="improve-drawer ek-stack" data-workshop-task="1" data-lang="${esc(cleanLang)}" data-ref="${esc(resolvedRef)}" data-strong-id="${esc(strongId)}">` +
    `<header class="ek-stack-xs">` +
    `<h4 class="ek-m-0" data-i18n="improve.title">${esc(t("improve.title"))}</h4>` +
    `<p class="ek-subtitle" data-i18n="improve.subtitle">${esc(t("improve.subtitle"))}</p>` +
    `</header>` +
    `<div class="ek-label">` +
    `<span data-i18n="improve.current">${esc(t("improve.current"))}</span>` +
    `<input type="hidden" id="improveOldSurfaceInput" value="${esc(resolvedVerseText)}">` +
    `<blockquote class="ek-card-muted ek-m-0">${esc(resolvedVerseText)}</blockquote>` +
    `</div>` +
    `<label class="ek-label">` +
    `<span data-i18n="improve.proposed">${esc(t("improve.proposed"))}</span>` +
    `<textarea id="improveNewSurfaceInput" class="ek-input workshop-verse-textarea" rows="3" placeholder="${isEn ? "Type how it sounds clearest in everyday speech..." : "Escribe cómo suena más claro y natural..."}">${esc(resolvedProposedSurface)}</textarea>` +
    `</label>` +
    `<label class="ek-label">` +
    `<span data-i18n="improve.reason_label">${esc(t("improve.reason_label"))}</span>` +
    `<select id="improveReasonSelect" class="ek-input">${reasonOptions}</select>` +
    `</label>` +
    `<label class="ek-label">` +
    `<span data-i18n="improve.note">${esc(t("improve.note"))}</span>` +
    `<input id="improveNoteInput" class="ek-input" type="text" maxlength="400" value="${esc(note)}" placeholder="${isEn ? "Optional note (anonymous)" : "Nota opcional (anónima)"}">` +
    `</label>` +
    `<div id="workshopBeforeAfterPreview" class="ek-card-muted ek-stack-xs" hidden></div>` +
    `<div id="workshopValidationNotice" class="workshop-validation-notice" role="status" hidden></div>` +
    `<div class="ek-row-wrap">` +
    `<button type="button" id="btnAddSuggestionToTray" class="btn-modal-action" data-i18n="improve.add_to_tray">${esc(t("improve.add_to_tray"))}</button>` +
    `</div>` +
    `</section>`
  );
}

const CELF_RUNG_HUMAN_LABELS = {
  ALL: { es: "Todos (250)", en: "All (250)" },
  Rung1SwadeshAndNsm65: { es: "Vocabulario básico", en: "Core words" },
  Rung2MorphosyntaxAndTamValence: { es: "Gramática y verbos", en: "Grammar & verbs" },
  Rung3TheologicalKinshipAndNarratives: { es: "Parentesco y relato", en: "Stories & terms" },
  Rung4AutomatedPropagationAnd8Locks: { es: "Revisión final", en: "Final review" },
};

export function renderWorkshopSubmitTrayHtml({
  lang = "es",
  uiLocale = "es",
  trayItems = [],
  endpointConfigured = false,
  submitStatusMessage = "",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanLang = sanitizePipeField(lang || "es").toLowerCase() || "es";
  const allItems = Array.isArray(trayItems) ? trayItems : [];
  const langItems = allItems.filter((it) => String(it?.lang || "").toLowerCase() === cleanLang);
  const batch = buildCommunityReviewBatch({ lang: cleanLang, uiLocale, items: langItems });
  const directGithubUrl = buildDirectGithubBatchIssueUrl(batch);

  const itemsListHtml = langItems.length > 0
    ? `<ul class="workshop-tray-list">` +
    langItems
      .map((it) => {
        const isApp = it.kind === "approved";
        const badge = isApp
          ? `<span class="workshop-info-badge">${svgIcon("check", { size: 13 })} ${isEn ? "Clear" : "Claro"}</span>`
          : `<span class="workshop-info-badge">${svgIcon("workshop", { size: 13 })} ${isEn ? "Suggestion" : "Mejora"}</span>`;
        const preview = isApp
          ? esc((it.old_text || "").slice(0, 90))
          : `${esc((it.new_text || "").slice(0, 90))}${it.note ? ` · ${esc(it.note)}` : ""}`;
        return (
          `<li class="workshop-tray-item">` +
          `<div class="workshop-tray-item-meta">${badge} <strong>${esc(it.ref)}</strong><span class="ek-meta">${preview}</span></div>` +
          `<button type="button" class="uls-chip workshop-chip-btn" data-remove-tray-id="${esc(it.id)}" aria-label="${isEn ? "Remove item" : "Quitar aporte"}">✕</button>` +
          `</li>`
        );
      })
      .join("") +
    `</ul>`
    : `<p class="ek-meta ek-m-0">${isEn
      ? `No items in your ${cleanLang.toUpperCase()} queue yet. Review a verse in «1. Suggest» and add it here.`
      : `Aún no agregas aportes en ${cleanLang.toUpperCase()}. Revisa un versículo en «1. Sugerir» y pulsa «Se entiende claro» o «Agregar a mi envío».`}</p>`;

  const privacyNote = isEn
    ? `${svgIcon("shield", { size: 14 })} Anonymous submission: we never ask for your name, email, or IP. Please do not include your name or location inside notes.`
    : `${svgIcon("shield", { size: 14 })} Envío anónimo: nunca pedimos tu nombre, correo ni ubicación. Por tu seguridad, no incluyas datos personales en las notas.`;

  const offlineHint = !endpointConfigured
    ? `<p class="ek-meta ek-m-0">${isEn
      ? "Anonymous local-first mode: copy your summary or save the .json review file to share via any trusted channel."
      : "Envío anónimo sin cuenta: copia el resumen o guarda el archivo .json para compartirlo por tu canal de confianza."}</p>`
    : "";

  const submitBtnCls = endpointConfigured ? "btn-modal-action" : "uls-chip workshop-chip-btn";
  const downloadBtnCls = endpointConfigured ? "uls-chip workshop-chip-btn" : "btn-modal-action";
  const submitBtnHtml = `<button type="button" id="btnSubmitWorkshopBatch" class="${submitBtnCls}"${!endpointConfigured || langItems.length === 0 ? " disabled" : ""}>${svgIcon("share", { size: 14 })} ${isEn ? "Send for community review" : "Enviar a revisión comunitaria"}</button>`;
  const downloadBtnHtml = `<button type="button" id="btnDownloadWorkshopBatch" class="${downloadBtnCls}"${langItems.length === 0 ? " disabled" : ""}>${svgIcon("download", { size: 14 })} ${isEn ? "Save file (.json)" : "Guardar archivo (.json)"}</button>`;

  return (
    `<section id="workshopSubmitPanel" class="ek-stack" data-batch-version="ekovoz-batch-v1" data-tray-count="${langItems.length}" data-lang="${esc(cleanLang)}">` +
    `<header class="ek-stack-xs">` +
    `<strong class="ek-title-sm">${isEn
      ? `Your community submission (${cleanLang.toUpperCase()} · ${langItems.length})`
      : `Tu envío comunitario (${cleanLang.toUpperCase()} · ${langItems.length})`}</strong>` +
    `<p class="workshop-privacy-note ek-m-0">${privacyNote}</p>` +
    `</header>` +
    itemsListHtml +
    offlineHint +
    `<div id="workshopSubmitStatus" class="ek-meta" role="status"${submitStatusMessage ? "" : " hidden"}>${esc(submitStatusMessage)}</div>` +
    `<div class="ek-row-wrap">` +
    `${endpointConfigured ? submitBtnHtml : downloadBtnHtml}` +
    `<button type="button" id="btnCopyWorkshopBatch" class="uls-chip workshop-chip-btn"${langItems.length === 0 ? " disabled" : ""}>${svgIcon("book", { size: 14 })} ${isEn ? "Copy summary" : "Copiar resumen"}</button>` +
    `${endpointConfigured ? downloadBtnHtml : submitBtnHtml}` +
    `<button type="button" id="btnClearWorkshopTray" class="uls-chip workshop-chip-btn"${langItems.length === 0 ? " disabled" : ""}>${isEn ? "Clear drafts" : "Borrar mis borradores"}</button>` +
    `</div>` +
    `<div class="ek-row-wrap ek-divider-top">` +
    `<a id="linkWorkshopOpenDataPortal" class="ek-meta" href="datos/">${svgIcon("data", { size: 14 })} ${isEn ? "Open translation data &amp; language census (CC0) →" : "Datos abiertos y censo de lenguas (CC0) →"}</a>` +
    `</div>` +
    `<section class="tech-details ek-mt-xs">` +
    `<p class="ek-meta ek-m-0">${isEn ? "Your suggestions are saved without personal data, pass 8 automatic quality checks, and go to community human review." : "Tus sugerencias se guardan sin datos personales, pasan 8 controles automáticos de calidad y llegan al buzón comunitario para revisión humana."}</p>` +
    `</section>` +
    `</section>`
  );
}

// --- [workshop_elicit_and_cldf.js] ---
// ============================================================================
// web/mostrador/workshop_elicit_and_cldf.js — Tarjeta de Elicitación CELF-250,
// Progreso del Censo O'dam (stp_ledger_progress), Exportador CLDF CSV/JSON y
// Diff de Registro Moderno↔Clásico (`SLICE-EKO-HIG6-09` · D6-HIG6 / D9-HIG6).
// Costura pura sin estado global ni placeholders.
// ============================================================================

function escElicit(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function csvCell(val) {
  const s = String(val ?? "").replace(/"/g, '""');
  return `"${s}"`;
}

/**
 * Renderiza la tarjeta de sesión de recopilación oral en campo.
 */
const NT_BOOK_CODES = new Set([
  "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL",
  "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN",
  "3JN", "JUD", "REV",
]);

const NT_CORPUS_ELICIT_FALLBACK = [
  { rank: 1, verse_id: "MAT.5.3", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 64.2 },
  { rank: 2, verse_id: "JHN.1.1", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 58.0 },
  { rank: 3, verse_id: "ROM.1.16", rung: "Rung2CoreNarratives", marginal_gain_bits: 51.4 },
];

export function filterElicitationItemsByCorpus(items = [], { lang = "es", availableBooks = null } = {}) {
  const cleanLang = String(lang || "es").trim().toLowerCase();
  const list = Array.isArray(items) ? items : [];
  const allowedSet = Array.isArray(availableBooks) && availableBooks.length > 0
    ? new Set(availableBooks.map((b) => String(b || "").trim().toUpperCase()))
    : cleanLang === "stp"
      ? NT_BOOK_CODES
      : null;
  if (!allowedSet) return list;
  const filtered = list.filter((it) => {
    const bk = String(it?.verse_id || it?.ref || it?.osis || "").trim().split(".")[0]?.toUpperCase();
    return Boolean(bk && allowedSet.has(bk));
  });
  return filtered.length === 0 && list.length > 0 ? NT_CORPUS_ELICIT_FALLBACK : filtered;
}

// --- [workshop_live_overlay.js] ---
// ============================================================================
// web/mostrador/workshop_live_overlay.js — Proyección viva L1–L3 desde sesión local (`B-02`)
// Permite previsualizar en tiempo real las propuestas comunitarias (ortografía, glosa y sintaxis)
// almacenadas en el tray efímero del usuario sin mutar los .ekpack sellados ni suponer consenso.
// ============================================================================

function normalizeLang(raw = "es") {
  return String(raw || "es").trim().toLowerCase() || "es";
}

function normalizeOsis(raw = "") {
  return String(raw || "").trim().toUpperCase();
}

function getLatestSuggestionByOsis(state = null, lang = "es", osis = "") {
  const cleanLang = normalizeLang(lang);
  const cleanOsis = normalizeOsis(osis);
  if (!cleanOsis) return null;

  const memOverlays = state?.liveCascadeOverlays;
  if (memOverlays && typeof memOverlays === "object") {
    const direct = memOverlays[cleanOsis] || memOverlays[`${cleanLang}:${cleanOsis}`];
    if (direct && (direct.new_surface || direct.new_text || direct.proposedText)) {
      return direct;
    }
  }

  const tray = loadWorkshopTray();
  for (let i = tray.length - 1; i >= 0; i -= 1) {
    const it = tray[i];
    if (!it || normalizeLang(it.lang) !== cleanLang) continue;
    if (it.kind === "suggestion" && normalizeOsis(it.ref) === cleanOsis && it.new_text) {
      return {
        id: it.id,
        lang: cleanLang,
        osis: cleanOsis,
        old_surface: String(it.old_text || ""),
        new_surface: String(it.new_text || ""),
        level: String(it.level || "L1"),
        source: "session_tray",
      };
    }
  }
  return null;
}

/**
 * Devuelve la entrada de overlay vivo (L1–L3) para `(lang, osis)` si el usuario tiene una sugerencia en sesión.
 */
function resolveLiveOverlayEntryForOsis(state = null, lang = "es", osis = "") {
  return getLatestSuggestionByOsis(state, lang, osis);
}

/**
 * Proyecta un versículo con el overlay vivo de sesión si existe; si no, conserva el texto base intacto.
 */
function resolveLiveVerseWithOverlay(state = null, lang = "es", osis = "", baseText = "") {
  const ov = getLatestSuggestionByOsis(state, lang, osis);
  const next = ov ? String(ov.new_surface || ov.new_text || "").trim() : "";
  return next || String(baseText || "");
}

/**
 * Proyecta un capítulo completo con las propuestas locales L1–L3 activas para vista previa inmediata.
 */
function projectLiveChapterWithOverlays(state = null, lang = "es", chapterDoc = null) {
  if (!chapterDoc || typeof chapterDoc !== "object" || !chapterDoc.verses) {
    return { chapterForRender: chapterDoc, bannerHtml: "", activeAuthority: "" };
  }
  const cleanLang = normalizeLang(lang);
  const book = String(chapterDoc.book || state?.book || "GEN").toUpperCase();
  const chapterNum = Number(chapterDoc.chapter || state?.chapter || 1) || 1;
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");

  const nextVerses = Array.isArray(chapterDoc.verses)
    ? chapterDoc.verses.map((vObj) => {
      if (!vObj || typeof vObj !== "object") return vObj;
      const vNum = Number(vObj.start ?? vObj.verse) || 0;
      const osis = vNum > 0 ? `${book}.${chapterNum}.${vNum}` : "";
      const ov = osis ? getLatestSuggestionByOsis(state, cleanLang, osis) : null;
      return ov ? { ...vObj, text: ov.new_surface || vObj.text } : vObj;
    })
    : { ...chapterDoc.verses };

  let modifiedCount = 0;
  if (!Array.isArray(chapterDoc.verses)) {
    for (const vKey of Object.keys(chapterDoc.verses)) {
      const osis = `${book}.${chapterNum}.${vKey}`;
      const ov = getLatestSuggestionByOsis(state, cleanLang, osis);
      if (ov && ov.new_surface) {
        nextVerses[vKey] = ov.new_surface;
        modifiedCount += 1;
      }
    }
  } else {
    modifiedCount = nextVerses.filter((v, idx) => v !== chapterDoc.verses[idx]).length;
  }

  if (modifiedCount === 0) {
    return { chapterForRender: chapterDoc, bannerHtml: "", activeAuthority: "" };
  }
  const bannerLabel = isEn
    ? `Local workshop preview active (${modifiedCount} draft ${modifiedCount === 1 ? "verse" : "verses"} in this session)`
    : `Vista previa local del taller (${modifiedCount} ${modifiedCount === 1 ? "versículo" : "versículos"} en borrador en esta sesión)`;
  return {
    chapterForRender: { ...chapterDoc, verses: nextVerses },
    bannerHtml: `<div class="ek-meta workshop-live-preview-banner" data-live-overlay-count="${modifiedCount}">${escapeHtml(bannerLabel)}</div>`,
    activeAuthority: "session_tray_preview",
  };
}

// --- [drawer_workshop.js] ---
// ============================================================================
// web/mostrador/drawer_workshop.js — Gaveta 3 (Taller Comunitario Global WSH1)
// 1. Sugerir · 2. Por revisar · 3. Enviar (bandeja efímera anónima -> GitHub)
// ============================================================================

const workshopSlotRunner = createLatestSlotRunner();
const TALLER_32_ZST_LANGS = new Set(["adn", "ahr", "alw", "amo", "asj", "bdv", "bfz", "bgc", "bwo", "cug", "dhn", "dso", "ekk", "ena", "fin", "hau", "hrv", "hun", "jid", "kan", "mni", "ndg", "nob", "pol", "pon", "quc", "reg", "sbk", "slk", "stp", "wbi", "yao"]);
export const HAREL_WORKSHOP_SUBTABS = ["patch", "audit"];
export function resolveOverlayEntryForOsis(state, lang = "es", osis = "") { return resolveLiveOverlayEntryForOsis(state, lang, osis); }
export function resolveVerseWithOverlay(state, lang = "es", osis = "", base = "") { return resolveLiveVerseWithOverlay(state, lang, osis, base); }
function resolveAtomicBatchForPassage(book, chapter, verse) {
  const ordinal = canonicalOrdinalOf(book, Number(chapter), Number(verse));
  if (!Number.isInteger(ordinal) || ordinal < 1) return null;
  const batchNumber = Math.floor((ordinal - 1) / 25) + 1;
  return { ordinal, batchNumber, batchId: `BLK-${String(batchNumber).padStart(4, "0")}`, canonicalRef: canonicalRefOfOrdinal(ordinal) };
}
export function projectChapterWithLiveOverlays(state, lang = "es", ch = null) { return projectLiveChapterWithOverlays(state, lang, ch); }

function getTrayCountForLang(trayItems, lang) {
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  return (Array.isArray(trayItems) ? trayItems : []).filter(
    (it) => String(it?.lang || "").toLowerCase() === cleanLang,
  ).length;
}

function syncWorkshopTabBadgeCounts(state, targetDoc, getEl, trayItems) {
  const submitBtn = getEl?.("btnWorkshopSubtabAudit", targetDoc);
  if (!submitBtn) return;
  const count = getTrayCountForLang(trayItems, state?.lang || "es");
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");
  const baseLabel = isEn ? "2. Send" : "2. Enviar";
  submitBtn.textContent = count > 0 ? `${baseLabel} (${count})` : baseLabel;
  submitBtn.setAttribute?.("data-tray-count", String(count));
}

export async function hydrateImproveDrawerPanel(ctx = {}) {
  const { state, dataLayer, targetDoc, getEl, getI18n, loadImproveModule } = ctx;
  return workshopSlotRunner.run("workshop", async (_signal, isCurrent) => {
    if (typeof loadImproveModule === "function") await loadImproveModule();
    const activeLang = String(state.lang || "es").trim().toLowerCase() || "es";
    const currentVerseText = state.lastNavResult?.chapter?.verses?.[String(state.verse)] || "";
    const osis = `${state.book}.${state.chapter}.${state.verse}`;
    const loadMatFn =
      typeof dataLayer?.loadChapterMatrix === "function"
        ? dataLayer.loadChapterMatrix.bind(dataLayer)
        : typeof dataLayer?.loadMatrixChapter === "function"
          ? dataLayer.loadMatrixChapter.bind(dataLayer)
          : null;

    const isStpWorkshopLang = activeLang === "stp";
    const isTier2WorkshopLang = isStpWorkshopLang;

    const [matSettled, primaryStrongSettled] = await Promise.allSettled([
      !state.lastNavResult?.matrix?.rows && loadMatFn ? loadMatFn(state.book || "GEN", state.chapter || 1) : Promise.resolve(null),
      resolvePrimaryStrongForVerse(state, dataLayer),
    ]);
    if (matSettled.status === "fulfilled" && matSettled.value) {
      const matRes = matSettled.value;
      const rows = Array.isArray(matRes?.rows) ? matRes.rows : Array.isArray(matRes?.data?.rows) ? matRes.data.rows : null;
      if (rows && rows.length > 0) { if (!state.lastNavResult) state.lastNavResult = {}; state.lastNavResult.matrix = { rows }; }
    }
    const rawPrimaryStrong = primaryStrongSettled.status === "fulfilled" ? primaryStrongSettled.value : "";
    const targetVerseNum = Number(state.verse || 1);
    const rawVerseMatrix = Array.isArray(state.lastNavResult?.matrix?.rows) ? state.lastNavResult.matrix.rows : [];
    const { contentRows, verseStrongs, firstContentStrong, keyWords } = extractVerseKeyWords(rawVerseMatrix, targetVerseNum, isClosedClassFunctionTag, state.uiLocale || "es");
    const existingStrong = String(state.activeStrongId || "").trim().toUpperCase();
    const activeStrongId = (existingStrong && (verseStrongs.size === 0 || verseStrongs.has(existingStrong)) ? existingStrong : "") || (firstContentStrong && firstContentStrong !== "∅" ? firstContentStrong : "") || rawPrimaryStrong || resolveDefaultStrongForPassage(state.book, contentRows, "");
    state.activeStrongId = activeStrongId;
    const fwData = typeof dataLayer?.getHydratedFieldWorkshopData === "function" ? dataLayer.getHydratedFieldWorkshopData() : null;
    if (Array.isArray(fwData?.stp_ot_lexicon_600) && fwData.stp_ot_lexicon_600.length > 0) {
      hydrateFieldWorkshopStpLexicon(fwData.stp_ot_lexicon_600);
    }
    state.celfLadder250 = Array.isArray(state.celfLadder250) ? state.celfLadder250 : [];
    if (!isCurrent()) return "";
    const trayItems = loadWorkshopTray();
    const i18nInstance = typeof getI18n === "function" ? getI18n() : null;
    const tFn = i18nInstance ? (k, p) => i18nInstance.t(k, p) : undefined;
    const workCtx = resolveActiveWorkDrawerContext(state);
    const contextHtml = buildWorkshopReviewContextCardForState({ state, osis, targetVerseNum, keyWords, activeStrongId, trayItems });
    const formHtml = renderImproveDrawerHtml({ lang: activeLang, locale: state.uiLocale || "es", ref: osis, osis, strongId: activeStrongId, currentVerseText, i18n: i18nInstance, t: tFn });
    const container = getEl?.("socraticElicitorContainer", targetDoc) || getEl?.("bibleFieldWorkshopSheet", targetDoc);
    if (container) {
      const safeLangCss = String(activeLang || "").replace(/"/g, "");
      const safeRefCss = String(osis || "").toUpperCase().replace(/"/g, "");
      const existingDrawer = container.querySelector?.(`.improve-drawer[data-lang="${safeLangCss}"][data-ref="${safeRefCss}"]`);
      const oldInputBefore = getEl?.("improveOldSurfaceInput", targetDoc);
      const staleVerseInDom = Boolean(
        existingDrawer && currentVerseText && (!oldInputBefore || oldInputBefore.value !== currentVerseText),
      );
      if (!existingDrawer || staleVerseInDom) {
        const prevNew = getEl?.("improveNewSurfaceInput", targetDoc)?.value;
        const prevReason = getEl?.("improveReasonSelect", targetDoc)?.value;
        const prevNote = getEl?.("improveNoteInput", targetDoc)?.value;
        if (typeof prevNew === "string" || typeof prevNote === "string") {
          const draftKey = `${activeLang}:${osis}`;
          const prevMap = (state.workshopDraftByKey && typeof state.workshopDraftByKey === "object") ? state.workshopDraftByKey : {};
          if (String(prevNew || "").trim() || String(prevNote || "").trim() || (prevReason && prevReason !== "naturalness")) {
            const nextMap = { ...prevMap, [draftKey]: { newText: String(prevNew || ""), reasonTag: String(prevReason || "naturalness"), note: String(prevNote || "") } };
            state.workshopDraftByKey = nextMap;
            try { globalThis.sessionStorage?.setItem("ekovoz_workshop_draft_v1", JSON.stringify(nextMap)); } catch { }
          }
        }
        const batchInfo = resolveAtomicBatchForPassage(state.book || "GEN", state.chapter || 1, targetVerseNum);
        container.innerHTML = contextHtml + formHtml;
        if (batchInfo) container.setAttribute?.("data-batch-id", batchInfo.batchId);
      }
      container.setAttribute?.("data-field-workshop-lang", activeLang);
      container.setAttribute?.("data-active-work", workCtx.activeWork);
      container.setAttribute?.("data-taller-32-packs", String(TALLER_32_ZST_LANGS.size));
      container.setAttribute?.("data-eight-locks", "8");
      container.setAttribute?.("data-celf-ladder", String(state.celfLadder250.length || 250));
    }

    const queueEl = getEl?.("cascadeImpactPreviewList", targetDoc);
    if (queueEl) {
      const ladderSrc = isStpWorkshopLang ? filterElicitationItemsByCorpus(state.celfLadder250 || [], { lang: activeLang }) : [];
      const effectiveBook = activeLang === "stp" && (!state.book || state.book === "GEN") ? "MAT" : (state.book || "GEN");
      queueEl.innerHTML =
        `<section class="ek-card ek-stack-xs">` +
        `<p class="ek-meta ek-m-0">${String(state.uiLocale || "es").startsWith("en")
          ? "The full bank of review questions and detailed notes lives in Open Data."
          : "El banco completo de preguntas y comparaciones vive en Datos Abiertos."}</p>` +
        `<a class="uls-chip ek-btn-link" href="datos/#datosCascadeLadderDetails">${String(state.uiLocale || "es").startsWith("en") ? "Open Validator Lab in Datos →" : "Abrir Validador completo en Datos →"}</a>` +
        `</section>`;
    }

    const renderSubmitTray = (statusMsg = "") => {
      const itemsNow = loadWorkshopTray();
      syncWorkshopTabBadgeCounts(state, targetDoc, getEl, itemsNow);
      const submitHost = getEl?.("tallerArtifactsDynamicList", targetDoc) || getEl?.("tallerArtifactsCatalog", targetDoc);
      if (submitHost) {
        submitHost.innerHTML =
          renderWorkshopSubmitTrayHtml({
            lang: activeLang,
            uiLocale: state.uiLocale || "es",
            trayItems: itemsNow,
            endpointConfigured: Boolean(WORKSHOP_INBOX_DEFAULT_ENDPOINT),
            submitStatusMessage: statusMsg,
          }) +
          renderStorageAndRelayBoundaryHtml({
            uiLocale: state.uiLocale || "es",
            empiricalRegime: state.empiricalRegime || "R1",
          });
      }
    };
    state.refreshWorkshopSubmitTray = renderSubmitTray;
    renderSubmitTray(state.lastWorkshopSubmitMessage || "");

    bindImproveFormControlsInDrawer(null, ctx);
    getEl?.("bibleFieldWorkshopSheet", targetDoc)?.setAttribute?.("data-workshop-tasks", "2");
    projectSurfaceLayoutFromState(state, targetDoc, getEl);
    return contextHtml + formHtml;
  });
}

export function bindImproveFormControlsInDrawer(_mod, ctx = {}) {
  const { state, targetDoc, getEl, navigate, hydrateBookAndChapterSelectors, switchSubtab } = ctx;
  const activeLang = String(state?.lang || "es").trim().toLowerCase() || "es";
  const osis = `${state.book}.${state.chapter}.${state.verse}`;
  const isEn = String(state?.uiLocale || "es").trim().toLowerCase().startsWith("en");

  const oldInput = getEl?.("improveOldSurfaceInput", targetDoc);
  const newInput = getEl?.("improveNewSurfaceInput", targetDoc);
  const reasonSel = getEl?.("improveReasonSelect", targetDoc);
  const noteInput = getEl?.("improveNoteInput", targetDoc);
  const noticeEl = getEl?.("workshopValidationNotice", targetDoc);
  const addBtn = getEl?.("btnAddSuggestionToTray", targetDoc);
  const approveBtn = getEl?.("btnApproveVerseReview", targetDoc);
  const contextCard = getEl?.("workshopReviewContextCard", targetDoc);

  const showNotice = (msg) => {
    if (!noticeEl) return;
    noticeEl.textContent = msg || "";
    if (msg) noticeEl.removeAttribute?.("hidden");
    else noticeEl.setAttribute?.("hidden", "");
  };

  const draftKey = `${activeLang}:${osis}`;
  if (!state.workshopDraftByKey || typeof state.workshopDraftByKey !== "object") {
    state.workshopDraftByKey = {};
  }
  try {
    const rawSavedMap = globalThis.sessionStorage?.getItem?.("ekovoz_workshop_draft_v1");
    if (rawSavedMap) {
      const parsedMap = JSON.parse(rawSavedMap);
      if (parsedMap && typeof parsedMap === "object") {
        state.workshopDraftByKey = { ...parsedMap, ...state.workshopDraftByKey };
      }
    }
  } catch { }
  const savedDraft = state.workshopDraftByKey[draftKey] || null;
  if (savedDraft) {
    if (newInput && !newInput.value && typeof savedDraft.newText === "string") newInput.value = savedDraft.newText;
    if (reasonSel && typeof savedDraft.reasonTag === "string" && savedDraft.reasonTag) reasonSel.value = savedDraft.reasonTag;
    if (noteInput && !noteInput.value && typeof savedDraft.note === "string") noteInput.value = savedDraft.note;
  }
  const saveDraftState = () => {
    const nextDraft = { newText: String(newInput?.value || ""), reasonTag: String(reasonSel?.value || "naturalness"), note: String(noteInput?.value || "") };
    const nextMap = { ...(state.workshopDraftByKey || {}), [draftKey]: nextDraft };
    if (typeof state.store?.setState === "function") state.store.setState({ workshopDraftByKey: nextMap }, "workshop");
    else state.workshopDraftByKey = nextMap;
    try { globalThis.sessionStorage?.setItem("ekovoz_workshop_draft_v1", JSON.stringify(nextMap)); } catch { }
  };

  const syncPreview = () => syncWorkshopBeforeAfterPreview(targetDoc, getEl, oldInput?.value || "", newInput?.value || "", state?.uiLocale || "es");
  if (newInput) {
    if (String(newInput.value || "").trim() && String(newInput.value || "").trim() !== String(oldInput?.value || "").trim()) syncPreview();
    if (typeof newInput.addEventListener === "function" && !newInput._wshInputBound) {
      newInput._wshInputBound = true;
      const onNewInput = () => { saveDraftState(); syncPreview(); showNotice(""); };
      newInput.addEventListener("input", onNewInput);
      newInput.addEventListener("change", onNewInput);
    }
  }
  if (reasonSel && !reasonSel._wshReasonBound && typeof reasonSel.addEventListener === "function") { reasonSel._wshReasonBound = true; reasonSel.addEventListener("change", saveDraftState); }
  if (noteInput && !noteInput._wshNoteBound && typeof noteInput.addEventListener === "function") {
    noteInput._wshNoteBound = true;
    noteInput.addEventListener("input", saveDraftState);
    noteInput.addEventListener("change", saveDraftState);
  }
  if (contextCard && !contextCard._wshCtxBound && typeof contextCard.addEventListener === "function") {
    contextCard._wshCtxBound = true;
    contextCard.addEventListener("click", (ev) => { const sId = ev?.target?.closest?.("[data-review-keyword-strong]")?.getAttribute?.("data-review-keyword-strong"); if (sId) state.activeStrongId = String(sId).toUpperCase(); });
  }
  if (approveBtn && !approveBtn._wshApproveBound && typeof approveBtn.addEventListener === "function") {
    approveBtn._wshApproveBound = true;
    approveBtn.addEventListener("click", () => {
      const nextItems = enqueueWorkshopApproval({ lang: activeLang, ref: osis, strongId: state.activeStrongId || "", oldText: oldInput?.value || "" });
      approveBtn.setAttribute?.("aria-pressed", "true");
      approveBtn.textContent = isEn ? "Added: Sounds clear" : "Agregado: Se entiende claro";
      state.refreshWorkshopSubmitTray?.(isEn ? `Added confirmation for ${osis}. Open «2. Send» when finished.` : `Confirmación de ${osis} agregada. Abre «2. Enviar» cuando termines.`);
      syncWorkshopTabBadgeCounts(state, targetDoc, getEl, nextItems);
    });
  }

  if (addBtn && typeof addBtn.addEventListener === "function" && !addBtn._wshAddBound) {
    addBtn._wshAddBound = true;
    addBtn.addEventListener("click", () => {
      const res = enqueueWorkshopSuggestion({
        lang: activeLang,
        ref: osis,
        strongId: state.activeStrongId || "",
        oldText: oldInput?.value || "",
        newText: newInput?.value || "",
        reasonTag: reasonSel?.value || "naturalness",
        note: noteInput?.value || "",
        uiLocale: state?.uiLocale || "es",
      });
      if (!res.ok) {
        showNotice(res.error?.message || validateWorkshopProposalInput({ oldText: oldInput?.value, newText: newInput?.value, uiLocale: state?.uiLocale }).message);
        return;
      }
      showNotice(isEn ? `Added suggestion for ${osis} to tab «2. Send».` : `Propuesta de ${osis} agregada a «2. Enviar».`);
      state.refreshWorkshopSubmitTray?.("");
      ctx.renderViewportFromState?.(targetDoc);
    });
  }

  const queueHost = getEl?.("cascadeImpactPreviewList", targetDoc);
  if (queueHost && typeof queueHost.addEventListener === "function" && !queueHost._wshQueueBound) {
    queueHost._wshQueueBound = true;
    queueHost.addEventListener("click", async (ev) => {
      const refBtn = ev?.target?.closest?.("[data-ladder-ref]");
      const refStr = refBtn?.getAttribute?.("data-ladder-ref");
      if (refStr && typeof navigate === "function") {
        const m = String(refStr).match(/^([A-Z0-9]+)\.(\d+)(?:\.(\d+))?/i);
        if (m) {
          await navigate({ book: m[1].toUpperCase(), chapter: Number(m[2]) || 1, verse: Number(m[3]) || 1 }, targetDoc);
          hydrateBookAndChapterSelectors?.(targetDoc);
          switchSubtab?.("patch");
        }
      }
    });
  }

  const submitHost = getEl?.("tallerArtifactsCatalog", targetDoc);
  if (submitHost && typeof submitHost.addEventListener === "function" && !submitHost._wshSubmitBound) {
    submitHost._wshSubmitBound = true;
    submitHost.addEventListener("click", async (ev) => {
      const removeBtn = ev?.target?.closest?.("[data-remove-tray-id]");
      if (removeBtn) {
        removeWorkshopTrayItem(removeBtn.getAttribute("data-remove-tray-id"));
        state.refreshWorkshopSubmitTray?.("");
        ctx.renderViewportFromState?.(targetDoc);
        return;
      }
      const btn = ev?.target?.closest?.("button");
      if (!btn) return;
      const trayItems = loadWorkshopTray();
      const batch = buildCommunityReviewBatch({ lang: state.lang || "es", uiLocale: state.uiLocale || "es", items: trayItems });

      if (btn.id === "btnClearWorkshopTray") {
        clearWorkshopTray();
        state.refreshWorkshopSubmitTray?.(isEn ? "Local drafts cleared." : "Borradores borrados de este dispositivo.");
        ctx.renderViewportFromState?.(targetDoc);
        return;
      }
      if (btn.id === "btnCopyWorkshopBatch") {
        const summary = formatWorkshopBatchHumanText(batch, state.uiLocale || "es");
        await navigator?.clipboard?.writeText?.(summary).catch(() => { });
        state.refreshWorkshopSubmitTray?.(isEn ? "Summary copied. Paste it in your preferred channel." : "Resumen copiado. Pégalo en tu canal seguro preferido.");
        return;
      }
      if (btn.id === "btnDownloadWorkshopBatch") {
        const jsonText = serializeWorkshopBatchJson(batch);
        if (typeof Blob !== "undefined" && URL?.createObjectURL && targetDoc?.createElement) {
          const a = targetDoc.createElement("a");
          a.href = URL.createObjectURL(new Blob([jsonText], { type: "application/json" }));
          a.download = `ekovoz-review-${batch.lang}.json`;
          a.click?.();
        }
        state.refreshWorkshopSubmitTray?.(isEn ? "Batch file saved." : "Archivo de revisión descargado.");
        return;
      }
      if (btn.id === "btnSubmitWorkshopBatch") {
        const res = await submitWorkshopBatch({ endpoint: WORKSHOP_INBOX_DEFAULT_ENDPOINT, batch });
        state.refreshWorkshopSubmitTray?.(res.ok
          ? (isEn ? "Received anonymously for community triage. Thank you!" : "Enviado de forma anónima a revisión comunitaria. ¡Gracias!")
          : (isEn ? "Direct relay unavailable offline. Use «Copy summary» or «Save file (.json)» above; your drafts were kept." : "El buzón directo no está disponible sin red aquí. Usa «Copiar resumen» o «Guardar archivo (.json)»; tus aportes siguen a salvo."));
      }
    });
  }
}

// --- [mejorar.js] ---
// ============================================================================
// web/mostrador/mejorar.js — Fachada Pública Limpia del Taller Comunitario WSH1
// Decisiones D1-WSH1..D8-WSH1 · Costura Limpia ∂(C)=0, 0 overlays privados
// ============================================================================

export {
  buildElicitationSeedPayload,
  buildPatchPayload,
  CANONICAL_5_OT_TRANSLATION_WAVES,
  computeWalSnapshotRollbackPreview,
  CRDT_WAL_SEMILATTICE,
  detectLlmMetatextLeak,
  FIELD_WORKSHOP_STP_LEXICON,
  foldCrdtWalSemilattice,
  hydrateFieldWorkshopData,
  MASTER_CENSUS_SUMMARY,
  PATCH_JOURNAL_LOCK_P2,
  ROOT_NOTES_STP,
  selectTopEntropyVerseQueue,
  STP_LEDGER_SUMMARY,
  TIER3A_CONTINUUMS,
  UNCERTAINTY_QUEUE_60,
  validateAllEightLocksPda,
  validateQuoteBalancePda,
  verifyLock8PredicativeAndNegation,
} from "./mejorar_locks_pda.js";
export {
  COMMUNITY_REVIEW_BATCH_VERSION,
  WORKSHOP_INBOX_DEFAULT_ENDPOINT,
  WORKSHOP_REASON_TAGS,
  buildCommunityReviewBatch,
  buildDirectGithubBatchIssueUrl,
  clearWorkshopTray,
  enqueueWorkshopApproval,
  enqueueWorkshopSuggestion,
  formatWorkshopBatchHumanText,
  loadWorkshopTray,
  removeWorkshopTrayItem,
  serializeWorkshopBatchJson,
  submitWorkshopBatch,
  validateWorkshopProposalInput,
} from "./workshop_inbox_and_support.js";
