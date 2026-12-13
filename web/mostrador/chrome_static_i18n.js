// ============================================================================
// web/mostrador/chrome_static_i18n.js — Costura C3 (`D9-V2LAP`, LCOM4 ∂(C)=0)
// Traducción determinista de rótulos estáticos del cromo bilingüe y obras hermanas.
// ============================================================================

import { humanizeTechnicalCode, isExpertVocabularyEnabled } from "./human_labels.js";
import { resolveEvangeliosRehydrateTarget } from "./evangelios_v2_route_tiny.js";

/**
 * Traduce los rótulos estáticos del cromo bilingüe y obras hermanas cuando cambia `uiLocale` (`D6-R41` / `D8-R38`).
 */
export function applyStaticChromeTranslations(targetDoc, uiLocale = "es", state = null) {
  if (!targetDoc || typeof targetDoc.getElementById !== "function") return;
  const normLoc = String(uiLocale || "es").trim().toLowerCase();
  const isEs = normLoc.startsWith("es");
  const msgs = state?.i18nCatalog?.messages || globalThis.__ekovozI18nCatalog?.messages || null;
  const pick = (key, esFb, fallback) => {
    const val = msgs && typeof msgs[key] === "string" && msgs[key].trim() ? msgs[key] : "";
    return val || (isEs ? esFb : fallback);
  };
  const getEl = (id) => targetDoc.getElementById(id);
  const expertMode = isExpertVocabularyEnabled(state?.search || targetDoc?.location?.search || globalThis.location?.search || "");
  targetDoc.documentElement?.setAttribute?.("data-expert-mode", expertMode ? "true" : "false");
  const bridgeSel = getEl("bibleBridgeLangSelect");
  if (bridgeSel?.options) {
    for (const opt of Array.from(bridgeSel.options)) {
      if (!String(opt?.value || "").trim()) {
        opt.textContent = humanizeTechnicalCode("BRIDGE: AUTO", uiLocale);
      }
    }
  }

  const workTabs = getEl("sovereignWorkTabs");
  if (workTabs && typeof workTabs.setAttribute === "function") {
    workTabs.setAttribute(
      "aria-label",
      pick("mostrador.workTabsAria", "Tres Obras: La Biblia, Los Felices y Los Evangelios", "Three Works: The Bible, The Blessed, and The Gospels"),
    );
  }
  const sheetDoors = getEl("bibleProgressiveSheetDoors");
  if (sheetDoors && typeof sheetDoors.setAttribute === "function") {
    sheetDoors.setAttribute(
      "aria-label",
      pick("mostrador.sheetDoorsAria", "Gavetas de Lectura, Impresión y Estudio", "Reading, Printing, and Study Drawers"),
    );
  }
  const btnFelOpen = getEl("btnFelicesOpenInBible");
  if (btnFelOpen) {
    btnFelOpen.textContent = pick("felices.open_in_bible", "Abrir pasaje en La Biblia", "Open passage in The Bible");
  }
  const felDichaSel = getEl("felicesDichaSelect");
  if (felDichaSel && felDichaSel.options) {
    const isFa = normLoc.startsWith("fa");
    const faDichaTitles = {
      "1": "خوشابه‌حال ۱ · مت ۵:۱ (صعود به کوه)",
      "2": "خوشابه‌حال ۲ · مت ۵:۳ (مسکینان در روح)",
      "3": "خوشابه‌حال ۳ · مت ۵:۴ (ماتم‌زدگان)",
      "4": "خوشابه‌حال ۴ · مت ۵:۵ (فروتنان)",
      "5": "خوشابه‌حال ۵ · مت ۵:۶ (تشنگان عدالت)",
      "6": "خوشابه‌حال ۶ · مت ۵:۷ (رحیم‌دلان)",
      "7": "خوشابه‌حال ۷ · مت ۵:۸ (پاک‌دلان)",
      "8": "خوشابه‌حال ۸ · مت ۵:۹ (صلح‌دهندگان)",
      "9": "خوشابه‌حال ۹ · مت ۵:۱۰ (جفادیدگان)",
      "10": "خوشابه‌حال ۱۰ · مت ۵:۱۱ (سرزنش‌شدگان)",
      "11": "خوشابه‌حال ۱۱ · مت ۵:۱۲ (شادی انبیا)",
      "12": "خوشابه‌حال ۱۲ · مکا ۲۲:۱۴ (درخت حیات)",
    };
    const enDichaTitles = {
      "1": "Beatitude 1 · Mt 5:1 (On the Mountain)",
      "2": "Beatitude 2 · Mt 5:3 (Poor in Spirit)",
      "3": "Beatitude 3 · Mt 5:4 (Those Who Mourn)",
      "4": "Beatitude 4 · Mt 5:5 (The Meek)",
      "5": "Beatitude 5 · Mt 5:6 (Hunger and Thirst)",
      "6": "Beatitude 6 · Mt 5:7 (The Merciful)",
      "7": "Beatitude 7 · Mt 5:8 (Pure in Heart)",
      "8": "Beatitude 8 · Mt 5:9 (The Peacemakers)",
      "9": "Beatitude 9 · Mt 5:10 (Persecuted)",
      "10": "Beatitude 10 · Mt 5:11 (When Reviled)",
      "11": "Beatitude 11 · Mt 5:12 (Joy of the Prophets)",
      "12": "Beatitude 12 · Rev 22:14 (Tree of Life)",
    };
    const esDichaTitles = {
      "1": "Dicha 1 · Mt 5:1 (Jesús sube al Monte)",
      "2": "Dicha 2 · Mt 5:3 (Pobres en Espíritu)",
      "3": "Dicha 3 · Mt 5:4 (Los que Lloran)",
      "4": "Dicha 4 · Mt 5:5 (Los Mansos)",
      "5": "Dicha 5 · Mt 5:6 (Hambre y Sed)",
      "6": "Dicha 6 · Mt 5:7 (Misericordiosos)",
      "7": "Dicha 7 · Mt 5:8 (Limpio Corazón)",
      "8": "Dicha 8 · Mt 5:9 (Pacificadores)",
      "9": "Dicha 9 · Mt 5:10 (Perseguidos por la Justicia)",
      "10": "Dicha 10 · Mt 5:11 (Bienaventurados cuando os vituperen)",
      "11": "Dicha 11 · Mt 5:12 (Gozo de los Profetas)",
      "12": "Dicha 12 · Ap 22:14 (Árbol de la Vida)",
    };
    for (const opt of Array.from(felDichaSel.options)) {
      const k = String(opt.value || "");
      const localized = pick(`felices.dicha.${k}`, esDichaTitles[k] || "", (isFa ? faDichaTitles[k] : "") || enDichaTitles[k] || "");
      if (localized) opt.textContent = localized;
    }
  }
  const felPlateSel = getEl("felicesPlateSelect");
  if (felPlateSel && felPlateSel.options) {
    const isFaPlate = normLoc.startsWith("fa");
    for (const opt of Array.from(felPlateSel.options)) {
      const txt = String(opt.textContent || "");
      opt.textContent = isEs
        ? txt.replace(/^Plate\b/i, "Lámina").replace(/\(Ps\s+/g, "(Sal ")
        : isFaPlate
          ? txt.replace(/^(?:Lámina|Plate)\b/i, "لوحه").replace(/\(Mt\s+/g, "(مت ").replace(/\((?:Ps|Sal)\s+/g, "(مز ")
          : txt.replace(/^Lámina\b/i, "Plate").replace(/\(Sal\s+/g, "(Ps ");
    }
  }
  const rosettaInp = getEl("rosettaSearchInput");
  if (rosettaInp) {
    rosettaInp.placeholder = pick("study.rosettaPlaceholder", "Buscar H7225, G3056, GEN.31.55...", "Search H7225, G3056, GEN.31.55...");
  }
  const stpLexInp = getEl("stpLexiconSearchInput");
  if (stpLexInp) {
    stpLexInp.placeholder = pick("workshop.stpLexPlaceholder", "Filtrar léxico Tepehuano (H0430, Dios, Jich Xoi'kam...)", "Filter Tepehuan lexicon (H0430, Dios, Jich Xoi'kam...)");
  }
  const diaSummary = getEl("diachronicSubstitutionsSummary");
  if (diaSummary) {
    diaSummary.textContent = pick("study.diachronic_summary", "Ver sustituciones 1909 → Siglo XXI en este capítulo", "View 1909 → 21st Century substitutions in this chapter");
  }
  if (state && !state._evangeliosBootDefer && typeof state.hydrateEvangeliosSection === "function" && state.activeWork === "evangelios") {
    state.hydrateEvangeliosSection(...resolveEvangeliosRehydrateTarget(state));
  }
}
