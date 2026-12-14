// ============================================================================
// web/mostrador/mejorar_renderers.js — Renderizadores Humanos de 3 Pestañas (Taller WSH1)
// 1. Sugerir · 2. Por revisar (idioma activo) · 3. Enviar (bandeja efímera anónima)
// Decisiones D1-WSH1, D3-WSH1, D5-WSH1, D6-WSH1, D8-WSH1 · SLICE-EKO-WSH1-08
// ============================================================================

import { sanitizePipeField, UNCERTAINTY_QUEUE_60 } from "./mejorar_locks_pda.js";
import { svgIcon } from "./svg_icons.js";
import {
  buildCommunityReviewBatch,
  buildDirectGithubBatchIssueUrl,
  formatWorkshopBatchHumanText,
  WORKSHOP_REASON_TAGS,
} from "./workshop_inbox_client.js";

function esc(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

export const IMPROVE_I18N_FALLBACKS = {
  "workshop.subtab.patch": "1. Suggest",
  "workshop.subtab.ladder": "2. To review",
  "workshop.subtab.audit": "3. Send",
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
  "workshop.subtab.ladder": "2. Por revisar",
  "workshop.subtab.audit": "3. Enviar",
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

export function buildWorkshopReviewContextCardForState({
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

export function syncWorkshopBeforeAfterPreview(targetDoc, getEl, oldSurface, newSurface, uiLocale = "es") {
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

export function renderCascadeAndLadderHtml({
  ladderItems = [],
  lang = "es",
  currentRef = "",
  osis = "",
  activeRung = "ALL",
  limit = 18,
  uiLocale = "es",
  topUncertaintyQueue = [],
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanLang = sanitizePipeField(lang || "es").toLowerCase() || "es";
  const resolvedRef = sanitizePipeField(currentRef || osis || "JHN.1.1").toUpperCase();
  const isUnderConstruction = cleanLang === "stp";
  const rawList = Array.isArray(ladderItems)
    ? ladderItems
    : Array.isArray(ladderItems?.items)
      ? ladderItems.items
      : [];

  if (isUnderConstruction && rawList.length > 0) {
    const filtered = activeRung && activeRung !== "ALL"
      ? rawList.filter((it) => it?.rung === activeRung)
      : rawList;
    const shown = (filtered.length > 0 ? filtered : rawList).slice(0, Math.max(3, Number(limit) || 18));
    const filterButtons = Object.entries(CELF_RUNG_HUMAN_LABELS)
      .map(([rungKey, lbl]) =>
        `<button type="button" class="uls-chip workshop-chip-btn" data-celf-rung-filter="${esc(rungKey)}" aria-pressed="${activeRung === rungKey ? "true" : "false"}">${esc(isEn ? lbl.en : lbl.es)}</button>`,
      )
      .join(" ");
    const verseBtns = shown
      .map((item, idx) => {
        const refStr = sanitizePipeField(item?.verse_id || item?.ref || "GEN.1.1").toUpperCase();
        const rankNum = Number(item?.rank) || idx + 1;
        return `<button type="button" class="uls-chip workshop-chip-btn" data-ladder-ref="${esc(refStr)}">#${rankNum} · ${esc(refStr)}</button>`;
      })
      .join(" ");
    return (
      `<section class="ek-stack" data-workshop-queue-lang="${esc(cleanLang)}">` +
      `<p class="ek-meta ek-m-0">${isEn ? `Key passages needing speaker review in ${cleanLang.toUpperCase()}. Tap any passage to review it.` : `Pasajes clave que necesitan revisión en ${cleanLang.toUpperCase()}. Pulsa cualquiera para revisarlo.`}</p>` +
      `<div class="ek-row-wrap">${filterButtons}</div>` +
      `<div class="ek-row-wrap">${verseBtns}</div>` +
      `</section>`
    );
  }

  const queueSource =
    Array.isArray(topUncertaintyQueue) && topUncertaintyQueue.length > 0
      ? topUncertaintyQueue
      : cleanLang === "stp" && UNCERTAINTY_QUEUE_60.length > 0
        ? UNCERTAINTY_QUEUE_60.slice(0, 6).map((item, idx) => ({
          rank: idx + 1,
          verse_id: item.ref || "GEN.1.1",
          note_es: item.reason_es || "Pasaje prioritario",
          note_en: item.reason_en || "Priority passage",
        }))
        : MATURE_LANG_PRIORITY_VERSES;

  const cardsHtml = queueSource
    .slice(0, 8)
    .map((item, idx) => {
      const refStr = sanitizePipeField(item?.verse_id || item?.ref || "JHN.1.1").toUpperCase();
      const note = isEn ? (item?.note_en || item?.note_es || "") : (item?.note_es || item?.note_en || "");
      const activeTag = refStr === resolvedRef ? ` · ${isEn ? "Open" : "Actual"}` : "";
      return (
        `<button type="button" class="uls-chip workshop-chip-btn" data-ladder-ref="${esc(refStr)}">` +
        `#${Number(item?.rank) || idx + 1} · ${esc(refStr)}${note ? ` (${esc(note)})` : ""}${activeTag}` +
        `</button>`
      );
    })
    .join(" ");

  return (
    `<section class="ek-stack" data-workshop-queue-lang="${esc(cleanLang)}">` +
    `<p class="ek-meta ek-m-0">${isEn
      ? `Priority passages for ${cleanLang.toUpperCase()}. Tap any reference to open it and suggest a clearer wording or confirm it reads well.`
      : `Pasajes prioritarios para revisar en ${cleanLang.toUpperCase()}. Pulsa cualquiera para abrirlo, confirmarlo o sugerir una mejora.`}</p>` +
    `<div class="ek-row-wrap">${cardsHtml}</div>` +
    `</section>`
  );
}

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
