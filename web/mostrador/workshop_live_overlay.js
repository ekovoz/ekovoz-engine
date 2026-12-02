// ============================================================================
// web/mostrador/workshop_live_overlay.js — Proyección viva L1–L3 desde sesión local (`B-02`)
// Permite previsualizar en tiempo real las propuestas comunitarias (ortografía, glosa y sintaxis)
// almacenadas en el tray efímero del usuario sin mutar los .ekpack sellados ni suponer consenso.
// ============================================================================

import { escapeHtml } from "./bridge_and_chapter.js";
import { loadWorkshopTray } from "./workshop_inbox_client.js";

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
export function resolveLiveOverlayEntryForOsis(state = null, lang = "es", osis = "") {
  return getLatestSuggestionByOsis(state, lang, osis);
}

/**
 * Proyecta un versículo con el overlay vivo de sesión si existe; si no, conserva el texto base intacto.
 */
export function resolveLiveVerseWithOverlay(state = null, lang = "es", osis = "", baseText = "") {
  const ov = getLatestSuggestionByOsis(state, lang, osis);
  const next = ov ? String(ov.new_surface || ov.new_text || "").trim() : "";
  return next || String(baseText || "");
}

/**
 * Proyecta un capítulo completo con las propuestas locales L1–L3 activas para vista previa inmediata.
 */
export function projectLiveChapterWithOverlays(state = null, lang = "es", chapterDoc = null) {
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
    ? `✏️ Local workshop preview active (${modifiedCount} draft ${modifiedCount === 1 ? "verse" : "verses"} in this session)`
    : `✏️ Vista previa local del taller (${modifiedCount} ${modifiedCount === 1 ? "versículo" : "versículos"} en borrador en esta sesión)`;
  return {
    chapterForRender: { ...chapterDoc, verses: nextVerses },
    bannerHtml: `<div class="ek-meta workshop-live-preview-banner" data-live-overlay-count="${modifiedCount}">${escapeHtml(bannerLabel)}</div>`,
    activeAuthority: "session_tray_preview",
  };
}
