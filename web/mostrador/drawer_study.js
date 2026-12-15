import { resolveSurfacePlane } from "./boot.js";
import {
  escapeHtml,
  compareUbsSixTraditions,
  svgIcon,
  CANONICAL_TOTAL_VERSES,
} from "./bridge_and_chapter.js";
import { hydrateDiachronicRegister, renderAnalyticalThermometerHtml } from "./diachronic_register.js";
import {
  hydrateCulturalGlossesLexicon,
  hydratePhilologyRosettaIndex,
  renderPhilologyRosettaExplorerHtml,
  renderPhilologyRosettaInspectorHtml,
  renderPhilologyRosettaResultsRowsHtml,
  searchPhilologyRosettaIndex,
} from "./estudio_rosetta_and_realia.js";
import {
  highlightStudyCardByStrongId,
  isClosedClassFunctionTag,
  buildRosettaMultiPivotCompareHtml,
  bindStudyWordPagerEvents,
  resolveDefaultStudyPageSize,
} from "./estudio.js";
import { hydratePericopesAndGlosses } from "./evangelios.js";
import { formatFormulaicTemplateCopy } from "./i18n.js";
import { listOrthographyProfilesForLang, renderWfstAndScriptioContinuaInspectorHtml, parseBiblicalCoordinateReference } from "./orthography_wfst.js";
import {
  bindSurfaceActions,
  patchTextAndAttrs,
  patchStoreState,
  reconcileKeyedList,
  attachRovingTabindex,
  selectStudyMasterWordIndex,
} from "./surface_contracts.js";

// --- [study_onomasticon_and_ubs.js] ---
// ============================================================================
// web/mostrador/study_onomasticon_and_ubs.js — Explorador del Onomasticon (3,657)
// y Comparador Interactivo de 6 Tradiciones Bicanonicas UBS (ORG/LXX/VUL/RSC/RSO/ENG)
// Decisiones D5-R2, D6-R2 · Cero estilos inline · Costura limpia ∂(C)=0
// ============================================================================

const CURATED_ONOMASTICON_SEED = Object.freeze([
  { id: "ONO-0001", entity_class: "PERSON", strong: "H0085", name_es: "Abraham", name_en: "Abraham", original: "אַבְרָהָם", first_ref: "GEN.17.5", cv_skeleton: "VC.CV.CVC" },
  { id: "ONO-0002", entity_class: "PERSON", strong: "H8283", name_es: "Sara", name_en: "Sarah", original: "שָׂרָה", first_ref: "GEN.17.15", cv_skeleton: "CV.CV" },
  { id: "ONO-0003", entity_class: "PERSON", strong: "H3327", name_es: "Isaac", name_en: "Isaac", original: "יִצְחָק", first_ref: "GEN.17.19", cv_skeleton: "VC.CVC" },
  { id: "ONO-0010", entity_class: "PLACE", strong: "H3389", name_es: "Jerusalén", name_en: "Jerusalem", original: "יְרוּשָׁלִַם", first_ref: "JOS.10.1", cv_skeleton: "CV.CV.CV.CVC" },
  { id: "ONO-0014", entity_class: "PERSON", strong: "H1732", name_es: "David", name_en: "David", original: "דָּוִד", first_ref: "RUT.4.17", cv_skeleton: "CV.CVC" },
  { id: "ONO-0022", entity_class: "PLACE", strong: "H1035", name_es: "Belén", name_en: "Bethlehem", original: "בֵּית לֶחֶם", first_ref: "GEN.35.19", cv_skeleton: "CVC.CV.CVC" },
  { id: "ONO-0041", entity_class: "GENTILIC", strong: "H3478", name_es: "Israelita / Israel", name_en: "Israel / Israelite", original: "יִשְׂרָאֵל", first_ref: "GEN.32.28", cv_skeleton: "VC.CV.VC" },
  { id: "ONO-0055", entity_class: "GENTILIC", strong: "H3063", name_es: "Judaíta / Judá", name_en: "Judah / Judean", original: "יְהוּדָה", first_ref: "GEN.29.35", cv_skeleton: "CV.CV.CV" },
  { id: "ONO-NT-P-G2424", entity_class: "PERSON", strong: "G2424", name_es: "Jesús", name_en: "Jesus", original: "Ἰησοῦς", first_ref: "MAT.1.1", cv_skeleton: "CV.CVC" },
  { id: "ONO-NT-P-G3972", entity_class: "PERSON", strong: "G3972", name_es: "Pablo", name_en: "Paul", original: "Παῦλος", first_ref: "ACT.13.9", cv_skeleton: "CV.CVC" },
  { id: "ONO-NT-L-G1056", entity_class: "PLACE", strong: "G1056", name_es: "Galilea", name_en: "Galilee", original: "Γαλιλαία", first_ref: "MAT.2.22", cv_skeleton: "CV.CV.CV" },
  { id: "ONO-NT-G-G1672", entity_class: "GENTILIC", strong: "G1672", name_es: "Griego / Helenista", name_en: "Greek", original: "Ἕλλην", first_ref: "JHN.7.35", cv_skeleton: "VC.CVC" },
]);

function normalizeOnomasticonClass(rawClass = "", id = "") {
  const upper = String(rawClass || "").trim().toUpperCase();
  if (upper === "PERSON" || upper === "PLACE" || upper === "GENTILIC") return upper;
  if (String(id).includes("-L-")) return "PLACE";
  if (String(id).includes("-G-")) return "GENTILIC";
  return "PERSON";
}

function filterOnomasticonItems(entries = [], query = "", entityClass = "ALL", limit = 50, page = 1) {
  const list = Array.isArray(entries) && entries.length > 0 ? entries : CURATED_ONOMASTICON_SEED;
  const q = String(query || "").trim().toLowerCase();
  const cls = String(entityClass || "ALL").trim().toUpperCase();
  const safeLimit = Math.min(50, Math.max(1, Number(limit) || 24));
  const safePage = Math.max(1, Math.trunc(Number(page) || 1));
  const allMatched = [];
  for (const item of list) {
    const normCls = normalizeOnomasticonClass(item.entity_class, item.id);
    if (cls !== "ALL" && normCls !== cls) continue;
    if (q) {
      const hay = `${item.id || ""} ${item.name_es || ""} ${item.name_en || ""} ${item.strong || ""} ${item.original || ""} ${item.first_ref || ""}`.toLowerCase();
      if (!hay.includes(q)) continue;
    }
    allMatched.push({ ...item, entity_class: normCls });
  }
  const totalPages = Math.max(1, Math.ceil(allMatched.length / safeLimit));
  const clampedPage = Math.min(safePage, totalPages);
  const start = (clampedPage - 1) * safeLimit;
  return {
    items: allMatched.slice(start, start + safeLimit),
    totalMatched: allMatched.length,
    page: clampedPage,
    totalPages,
  };
}

function renderOnomasticonRowsHtml(items = [], isEn = false) {
  if (!Array.isArray(items) || items.length === 0) {
    return `<p class="onomasticon-empty">${isEn ? "No matching proper names in the active filter." : "Sin nombres propios coincidentes en el filtro activo."}</p>`;
  }
  return items
    .map(
      (r) =>
        `<div class="onomasticon-entry-row" data-onomasticon-id="${escapeHtml(r.id)}" data-onomasticon-class="${escapeHtml(r.entity_class)}">` +
        `<div class="onomasticon-entry-main">` +
        `<strong>${escapeHtml(isEn && r.name_en ? r.name_en : r.name_es)}</strong> ` +
        `<code>${escapeHtml(r.original || "")}</code> ` +
        `<span class="uls-badge">${escapeHtml(r.strong || r.id)} · ${escapeHtml(r.entity_class)}</span>` +
        `</div>` +
        `<button type="button" class="uls-chip onomasticon-jump-btn" data-onomasticon-ref="${escapeHtml(r.first_ref || "GEN.1.1")}">${svgIcon("book", { size: 13 })} ${escapeHtml(r.first_ref || "GEN.1.1")}</button>` +
        `</div>`,
    )
    .join("");
}

export function renderOnomasticonExplorerHtml({
  entries = CURATED_ONOMASTICON_SEED,
  totalCount = 3657,
  query = "",
  entityClass = "ALL",
  page = 1,
  pageSize = 24,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cls = String(entityClass || "ALL").trim().toUpperCase();
  const safeList = Array.isArray(entries) && entries.length > 0 ? entries : CURATED_ONOMASTICON_SEED;
  const isFullHydrated = safeList.length >= 100;
  const { items: results, totalMatched, page: activePage, totalPages } = filterOnomasticonItems(
    safeList,
    query,
    cls,
    pageSize,
    page,
  );
  const effectiveTotal = Math.max(Number(totalCount) || 3657, safeList.length || 0);

  const filterButtons = [
    ["ALL", isEn ? `All (${effectiveTotal.toLocaleString("en-US")})` : `Todos (${effectiveTotal.toLocaleString("en-US")})`],
    ["PERSON", isEn ? "Anthroponyms (People)" : "Antropónimos (Personas)"],
    ["PLACE", isEn ? "Toponyms (Places)" : "Topónimos (Lugares)"],
    ["GENTILIC", isEn ? "Gentilics / Peoples" : "Gentilicios / Pueblos"],
  ]
    .map(([code, label]) => {
      const active = cls === code;
      return `<button type="button" class="uls-chip onomasticon-filter-btn${active ? " is-active" : ""}" data-onomasticon-filter="${code}" aria-pressed="${active ? "true" : "false"}">${escapeHtml(label)}</button>`;
    })
    .join(" ");

  const rowsHtml = renderOnomasticonRowsHtml(results, isEn);
  const sourceBannerText = isFullHydrated
    ? isEn
      ? `Full catalog active (${safeList.length.toLocaleString("en-US")} entries · showing ${results.length} · p.${activePage}/${totalPages})`
      : `Catálogo completo cargado (${safeList.length.toLocaleString("en-US")} nombres · mostrando ${results.length} · pág. ${activePage}/${totalPages})`
    : isEn
      ? `Curated sample (${safeList.length} of ${effectiveTotal.toLocaleString("en-US")} names)`
      : `Muestra curada (${safeList.length} de ${effectiveTotal.toLocaleString("en-US")} nombres)`;
  const pagerHtml =
    totalPages > 1
      ? `<div class="ek-row-wrap">` +
      `<button type="button" class="uls-chip" data-onomasticon-page="${Math.max(1, activePage - 1)}"${activePage <= 1 ? " disabled" : ""}>◀</button>` +
      `<button type="button" class="uls-chip" data-onomasticon-page="${Math.min(totalPages, activePage + 1)}"${activePage >= totalPages ? " disabled" : ""}>▶</button>` +
      `</div>`
      : "";

  return (
    `<section id="studyOnomasticonExplorerPanel" class="onomasticon-explorer-card" data-onomasticon-total="${effectiveTotal}" data-onomasticon-loaded-count="${safeList.length}" data-onomasticon-hydrated="${isFullHydrated ? "true" : "false"}" data-onomasticon-filter-active="${escapeHtml(cls)}" data-onomasticon-page="${activePage}">` +
    `<header class="onomasticon-explorer-header">` +
    `<strong>${svgIcon("search", { size: 14 })} ${isEn ? `Biblical Onomasticon Explorer (${effectiveTotal.toLocaleString("en-US")} names + NT supplement)` : `Explorador del Onomasticon Bíblico (${effectiveTotal.toLocaleString("en-US")} nombres + suplemento NT)`}</strong>` +
    `</header>` +
    `<div class="onomasticon-controls">` +
    `<input type="search" id="onomasticonSearchInput" class="field-search-input" value="${escapeHtml(query)}" aria-label="${isEn ? "Search proper names, Strong ID, or verse" : "Buscar nombres propios, Strong o pasaje"}" placeholder="${isEn ? "Search Abraham, Jerusalem, G2424, GEN.17..." : "Buscar Abraham, Jerusalén, H0085, GEN.17..."}" />` +
    `<div class="onomasticon-filter-row" role="group" aria-label="${isEn ? "Name categories" : "Categorías del Onomasticon"}">${filterButtons}</div>` +
    `</div>` +
    `<div class="onomasticon-source-banner" data-onomasticon-source="${isFullHydrated ? "full" : "sample"}" data-onomasticon-matched="${totalMatched}"><span>${escapeHtml(sourceBannerText)}</span>${pagerHtml}</div>` +
    `<div id="onomasticonResultsList" class="onomasticon-results-list" data-results-count="${results.length}">${rowsHtml}</div>` +
    `</section>`
  );
}

export function renderUbsSixTraditionsComparatorHtml({
  book = "PSA",
  chapter = 23,
  verse = 1,
  activeTradition = "ORG",
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanTrad = ["ORG", "LXX", "VUL", "RSC", "RSO", "ENG"].includes(String(activeTradition || "").toUpperCase())
    ? String(activeTradition).toUpperCase()
    : "ORG";
  const cmp = compareUbsSixTraditions(book, chapter, verse, uiLocale);

  const selectorPills = ["ORG", "LXX", "VUL", "RSC", "RSO", "ENG"]
    .map((code) => {
      const tr = cmp.traditions[code];
      const selected = code === cleanTrad;
      return (
        `<button type="button" class="uls-chip ubs-tradition-btn${selected ? " is-active" : ""}" ` +
        `data-ubs-tradition="${code}" aria-pressed="${selected ? "true" : "false"}">` +
        `${code}: <strong>${escapeHtml(tr.ref)}</strong>` +
        `</button>`
      );
    })
    .join(" ");

  const focused = cmp.traditions[cleanTrad] || cmp.traditions.ORG;
  const tableRows = ["ORG", "LXX", "VUL", "RSC", "RSO", "ENG"]
    .map((code) => {
      const tr = cmp.traditions[code];
      return (
        `<tr data-ubs-row="${code}" data-ubs-divergent="${tr.divergesFromEng ? "true" : "false"}">` +
        `<td><code>${code}</code></td>` +
        `<td>${escapeHtml(tr.label)}</td>` +
        `<td><strong>${escapeHtml(tr.ref)}</strong></td>` +
        `<td>${escapeHtml(tr.note)}</td>` +
        `</tr>`
      );
    })
    .join("");

  return (
    `<section id="studyUbsComparatorPanel" class="ubs-comparator-card" data-ubs-regime="${escapeHtml(cmp.regime)}" data-ubs-has-divergence="${cmp.hasDivergence ? "true" : "false"}" data-active-tradition="${escapeHtml(cleanTrad)}">` +
    `<header class="ubs-comparator-header">` +
    `<strong>${svgIcon("layers", { size: 14 })} ${isEn ? "Parallel Verse & Chapter Numbering (6 Traditions)" : "Numeración en Biblias y Manuscritos Paralelos (6 tradiciones)"}</strong>` +
    `<span class="uls-badge">${escapeHtml(cmp.summary)}</span>` +
    `</header>` +
    `<div class="ubs-tradition-pills" role="group" aria-label="${isEn ? "Select UBS Tradition" : "Seleccionar tradición UBS"}">${selectorPills}</div>` +
    `<p class="ubs-focused-note" data-focused-tradition="${escapeHtml(cleanTrad)}">` +
    `<strong>${escapeHtml(cleanTrad)} · ${escapeHtml(focused.ref)}:</strong> ${escapeHtml(focused.label)} — ${escapeHtml(focused.note)}` +
    `</p>` +
    `<table class="ubs-comparator-table">` +
    `<thead><tr><th>UBS</th><th>${isEn ? "Tradition" : "Tradición"}</th><th>${isEn ? "Ref" : "Cita"}</th><th>${isEn ? "Alignment Note" : "Nota de alineación"}</th></tr></thead>` +
    `<tbody>${tableRows}</tbody>` +
    `</table>` +
    `</section>`
  );
}

async function fetchPackDatasetIfAvailable(state, dataLayer) {
  if (Array.isArray(state.onomasticonEntries) && state.onomasticonEntries.length > 0) {
    return state.onomasticonEntries;
  }
  if (typeof dataLayer?.loadOnomasticonCatalog === "function") {
    try {
      const loaded = await dataLayer.loadOnomasticonCatalog();
      if (Array.isArray(loaded?.entries) && loaded.entries.length > 0) {
        state.onomasticonEntries = loaded.entries;
        state.onomasticonTotalCount = Number(loaded.total_count || loaded.entries.length) || 3657;
        return state.onomasticonEntries;
      }
    } catch {
      // Fallback to built-in seed in headless/offline minimal harnesses
    }
  }
  return CURATED_ONOMASTICON_SEED;
}

export async function hydrateOnomasticonAndUbsPanels(ctx = {}) {
  const { state = {}, dataLayer = null, targetDoc = null, getEl, navigate, hydrateBookAndChapterSelectors, parseBiblicalCoordinateReference } = ctx;
  const resolve = typeof getEl === "function" ? (id) => getEl(id, targetDoc) : (id) => targetDoc?.getElementById?.(id) || null;
  const uiLocale = state.uiLocale || "es";

  const ubsHost = resolve("studyUbsComparatorHost");
  if (ubsHost) {
    ubsHost.innerHTML = renderUbsSixTraditionsComparatorHtml({
      book: state.book || "GEN",
      chapter: state.chapter || 1,
      verse: state.verse || 1,
      activeTradition: state.ubsActiveTradition || "ORG",
      uiLocale,
    });
    if (typeof ubsHost.addEventListener === "function") {
      const handleUbsTradition = (_e, btn) => {
        const trad = btn?.getAttribute?.("data-ubs-tradition");
        if (!trad) return;
        state.ubsActiveTradition = trad;
        ubsHost.innerHTML = renderUbsSixTraditionsComparatorHtml({
          book: state.book || "GEN",
          chapter: state.chapter || 1,
          verse: state.verse || 1,
          activeTradition: trad,
          uiLocale: state.uiLocale || "es",
        });
        patchTextAndAttrs(ubsHost, [{ attrs: { "data-ubs-rendered": trad } }]);
      };
      bindSurfaceActions(
        ubsHost,
        Object.fromEntries(["ORG", "LXX", "VUL", "RSC", "RSO", "ENG"].map((k) => [k, handleUbsTradition])),
        { scope: "ubs-tradition", actionAttr: "data-ubs-tradition", events: ["click"] },
      );
    }
  }

  const onoHost = resolve("studyOnomasticonExplorerHost");
  if (onoHost) {
    const entries = await fetchPackDatasetIfAvailable(state, dataLayer);
    const rerenderOno = () => {
      onoHost.innerHTML = renderOnomasticonExplorerHtml({
        entries,
        totalCount: state.onomasticonTotalCount || 3657,
        query: state.onomasticonQuery || "",
        entityClass: state.onomasticonFilter || "ALL",
        page: state.onomasticonPage || 1,
        pageSize: 24,
        uiLocale: state.uiLocale || "es",
      });
    };
    rerenderOno();
    if (typeof onoHost.addEventListener === "function" && !onoHost._onoBound) {
      onoHost._onoBound = true;
      const onSearch = (e) => {
        if (e?.target?.id !== "onomasticonSearchInput") return;
        state.onomasticonQuery = String(e.target.value || "");
        state.onomasticonPage = 1;
        const activeEntries =
          Array.isArray(state.onomasticonEntries) && state.onomasticonEntries.length > 0
            ? state.onomasticonEntries
            : entries;
        const listEl = resolve("onomasticonResultsList");
        if (listEl) {
          const isEnSearch = String(state.uiLocale || "es").trim().toLowerCase().startsWith("en");
          const { items } = filterOnomasticonItems(
            activeEntries,
            state.onomasticonQuery,
            state.onomasticonFilter || "ALL",
            24,
            1,
          );
          listEl.setAttribute("data-results-count", String(items.length));
          listEl.innerHTML = renderOnomasticonRowsHtml(items, isEnSearch);
        }
      };
      onoHost.addEventListener("input", onSearch);
      onoHost.addEventListener("change", onSearch);
      onoHost.addEventListener("click", async (e) => {
        const pageBtn = e?.target?.closest ? e.target.closest("[data-onomasticon-page]") : e?.target?.getAttribute?.("data-onomasticon-page") ? e.target : null;
        const nextPage = pageBtn?.getAttribute?.("data-onomasticon-page");
        if (nextPage) {
          state.onomasticonPage = Math.max(1, Number(nextPage) || 1);
          rerenderOno();
          return;
        }
        const filterBtn = e?.target?.closest ? e.target.closest("[data-onomasticon-filter]") : e?.target?.getAttribute?.("data-onomasticon-filter") ? e.target : null;
        const nextCls = filterBtn?.getAttribute?.("data-onomasticon-filter");
        if (nextCls) {
          state.onomasticonFilter = nextCls;
          state.onomasticonPage = 1;
          rerenderOno();
          return;
        }
        const jumpBtn = e?.target?.closest ? e.target.closest("[data-onomasticon-ref]") : e?.target?.getAttribute?.("data-onomasticon-ref") ? e.target : null;
        const targetRef = jumpBtn?.getAttribute?.("data-onomasticon-ref");
        if (targetRef && typeof parseBiblicalCoordinateReference === "function" && typeof navigate === "function") {
          const parsed = parseBiblicalCoordinateReference(targetRef);
          if (parsed && parsed.bookCode) {
            await navigate({ book: parsed.bookCode, chapter: parsed.chapter || 1, verse: parsed.verse || 1 }, targetDoc);
            if (typeof hydrateBookAndChapterSelectors === "function") hydrateBookAndChapterSelectors(targetDoc);
          }
        }
      });
    }
  }
}

const DEFAULT_FORMULAIC_QUOTES_SEED = Object.freeze([
  { nt_ref: "MAT.1.23", ot_ref: "ISA.7.14", strong_anchor: "H6005_Immanuel_G1694" },
  { nt_ref: "MAT.4.4", ot_ref: "DEU.8.3", strong_anchor: "H3899_lechem_G0740" },
  { nt_ref: "MAT.5.5", ot_ref: "PSA.37.11", strong_anchor: "H6035_anav_G4239" },
  { nt_ref: "MAT.27.46", ot_ref: "PSA.22.1", strong_anchor: "H0410_El_G2316" },
  { nt_ref: "ROM.1.17", ot_ref: "HAB.2.4", strong_anchor: "H0530_emunah_G4102" },
  { nt_ref: "JHN.1.23", ot_ref: "ISA.40.3", strong_anchor: "H6963_qol_G5456" },
]);

export function renderFormulaicParallelsCardHtml({
  book = "GEN",
  chapter = 1,
  verse = 1,
  formulaicIndex = null,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanBook = String(book || "GEN").trim().toUpperCase();
  const cleanChapter = Number(chapter) || 1;
  const cleanVerse = Number(verse) || 1;
  const osisRef = `${cleanBook}.${cleanChapter}.${cleanVerse}`;
  const chapPrefix = `${cleanBook}.${cleanChapter}.`;

  const rawQuotes = Array.isArray(formulaicIndex?.ot_in_nt_quotations) && formulaicIndex.ot_in_nt_quotations.length > 0
    ? formulaicIndex.ot_in_nt_quotations
    : DEFAULT_FORMULAIC_QUOTES_SEED;
  const rawTemplates = Array.isArray(formulaicIndex?.templates) ? formulaicIndex.templates : [];

  const exactQuotes = rawQuotes.filter((q) => {
    const nt = String(q?.nt_ref || "").toUpperCase();
    const ot = String(q?.ot_ref || "").toUpperCase();
    return nt === osisRef || ot === osisRef || nt.startsWith(chapPrefix) || ot.startsWith(chapPrefix);
  });
  const matchedQuotes = exactQuotes.slice(0, 3);
  const matchingTemplates = rawTemplates
    .filter((tpl) => {
      const anchor = String(tpl?.canonical_anchor_ref || "").toUpperCase();
      const samples = Array.isArray(tpl?.sample_instance_refs) ? tpl.sample_instance_refs : [];
      return anchor === osisRef || anchor.startsWith(chapPrefix) || samples.some((r) => String(r).toUpperCase().startsWith(chapPrefix));
    })
    .slice(0, 3);

  const quoteChips = matchedQuotes
    .map((q) => {
      const targetRef = String(q.nt_ref).toUpperCase() === osisRef ? q.ot_ref : q.nt_ref;
      const otherRef = String(q.nt_ref).toUpperCase() === osisRef ? q.nt_ref : q.ot_ref;
      return (
        `<button type="button" class="uls-chip formulaic-jump-chip" data-formulaic-ref="${escapeHtml(targetRef)}" data-strong-anchor="${escapeHtml(q.strong_anchor || "")}">` +
        `${svgIcon("book", { size: 13 })} ${escapeHtml(otherRef)} ↔ ${escapeHtml(targetRef)} (${escapeHtml(String(q.strong_anchor || "").split("_")[0])})` +
        `</button>`
      );
    })
    .join(" ");

  const tplSummaryHtml = matchingTemplates.length > 0
    ? `<div id="formulaicSkeletonsDetails" class="tech-details ek-mt-xs">` +
    `<div class="ek-meta ek-stack-xs ek-mt-xs">` +
    matchingTemplates
      .map((t) => {
        const { categoryLabel, skeletonText } = formatFormulaicTemplateCopy(t, uiLocale);
        return (
          `<div data-formulaic-template="${escapeHtml(t.template_id || "")}">` +
          `<strong>${svgIcon("layers", { size: 13 })} ${escapeHtml(categoryLabel)}</strong> (${Number(t.covered_verses_count || 0)} vv. · ${escapeHtml(t.canonical_anchor_ref)})` +
          (skeletonText ? `<br><span class="ek-meta">${escapeHtml(skeletonText)}</span>` : "") +
          `</div>`
        );
      })
      .join("") +
    `</div></div>`
    : "";

  const totalParallels = rawQuotes.length + rawTemplates.length;
  const deduplicatedOtVerses = Number(formulaicIndex?.total_deduplicated_ot_verses || 4200);
  const formattedDeduplicated = deduplicatedOtVerses.toLocaleString("en-US");
  const hasMatches = matchedQuotes.length > 0 || matchingTemplates.length > 0;
  return (
    `<article id="formulaicParallelsCard" class="ek-card-muted" data-formulaic-osis="${escapeHtml(osisRef)}" data-formulaic-total="${totalParallels}" data-formulaic-matched="${matchedQuotes.length}" data-deduplicated-ot-verses="${deduplicatedOtVerses}">` +
    `<div class="ek-row-between">` +
    `<strong>${svgIcon("link", { size: 14 })} ${isEn ? "OT ↔ NT Formulaic Parallels" : "Paralelos Formulaicos AT ↔ NT"}</strong>` +
    `<span class="uls-badge ek-badge-compact">${exactQuotes.length > 0 ? `${exactQuotes.length} ${isEn ? "in chapter" : "en capítulo"}` : (isEn ? "No direct parallel in chapter" : "Sin paralelo directo en capítulo")}</span>` +
    `</div>` +
    (hasMatches
      ? `<p class="ek-meta ek-mt-xs">${isEn ? `${formattedDeduplicated} Old Testament anchor verses deduplicated across canonical templates` : `${formattedDeduplicated} versículos del Antiguo Testamento unificados en plantillas canónicas`}</p>` +
        (quoteChips ? `<div class="ek-row-wrap ek-mt-xs">${quoteChips}</div>` : "") +
        tplSummaryHtml
      : `<p class="ek-meta ek-mt-xs">${isEn ? "No direct quotation or canonical pattern matches this chapter." : "No hay cita directa ni patrón formulaico específico en este capítulo."}</p>`) +
    `</article>`
  );
}

const TRAIL_BTN_TO_TRAIL_ID = Object.freeze({
  btnTrailConsuelo: "TRAIL_CONSUELO",
  btnTrailPaz: "TRAIL_PAZ_ANSIEDAD",
  btnTrailPerdon: "TRAIL_PERDON",
  btnTrailSabiduria: "TRAIL_SABIDURIA",
  btnTrailFamilia: "TRAIL_FAMILIA",
  btnTrailEsperanza: "TRAIL_ESPERANZA",
  btnTrailOracion: "TRAIL_JUSTICIA",
  btnTrailCreacion: "TRAIL_CAMINO_JESUS",
});

function parseLifeTrailRefString(osisRef = "") {
  const m = String(osisRef || "").trim().match(/^([1-3]?[A-Z]{2,3})\.(\d+)\.(\d+)$/i);
  if (!m) return null;
  const book = m[1].toUpperCase(), chapter = Number(m[2]) || 1, verse = Number(m[3]) || 1;
  return { book, chapter, verse, osis: `${book}.${chapter}.${verse}` };
}

export function hydrateLifeTrailsFromPericopesArtifact(artifact = null) {
  const rawTrails = Array.isArray(artifact?.life_trails) ? artifact.life_trails : [];
  const lifeTrails = rawTrails.map((t) => ({
    ...t,
    parsedAnchors: (Array.isArray(t?.anchor_refs) ? t.anchor_refs : []).map(parseLifeTrailRefString).filter(Boolean),
  }));
  const trailByButtonId = {};
  for (const [btnId, trailId] of Object.entries(TRAIL_BTN_TO_TRAIL_ID)) {
    const found = lifeTrails.find((t) => t.trail_id === trailId);
    if (found) trailByButtonId[btnId] = found;
  }
  return {
    lifeTrails,
    trailByButtonId,
    chapterPericopes: artifact?.chapter_pericopes && typeof artifact.chapter_pericopes === "object" ? artifact.chapter_pericopes : {},
    masoreticAndGospel: Array.isArray(artifact?.masoretic_and_gospel_pericopes) ? artifact.masoretic_and_gospel_pericopes : [],
    felices12Dichas: Array.isArray(artifact?.felices_12_dichas) ? artifact.felices_12_dichas : [],
    felices28Plates: Array.isArray(artifact?.felices_28_plates) ? artifact.felices_28_plates : [],
  };
}

export function bindLifeTrailsNavigation({
  state,
  dataLayer,
  targetDoc,
  getEl,
  navigate,
  hydrateBookAndChapterSelectors,
  anchors = {},
} = {}) {
  const escapeTrailTitle = (trail) => escapeHtml(trail?.title_es || trail?.trail_id || "");
  const renderStepper = (trail, stepIdx) => {
    const stepperEl = getEl("activeLifeTrailStepper", targetDoc);
    const list = Array.isArray(trail?.stepperAnchors) ? trail.stepperAnchors : trail?.parsedAnchors;
    if (!stepperEl || !Array.isArray(list) || list.length === 0) return;
    const total = list.length;
    const safeIdx = ((Number(stepIdx ?? state.activeLifeTrailStepIndex ?? 0) || 0) % total + total) % total;
    stepperEl.setAttribute?.("data-active-step-index", String(safeIdx));
    const cur = list[safeIdx];
    const nextIdx = (safeIdx + 1) % total;
    const isEn = String(state.uiLocale || "es").toLowerCase().startsWith("en");
    const chips = list.map((s, i) => `<button type="button" class="uls-chip" data-trail-step-index="${i}" aria-pressed="${i === safeIdx ? "true" : "false"}">${i + 1}. ${escapeHtml(`${s.book} ${s.chapter}:${s.verse}`)}</button>`).join(" ");
    stepperEl.hidden = false;
    stepperEl.setAttribute?.("data-active-trail-id", String(trail.trail_id || ""));
    stepperEl.setAttribute?.("data-active-trail-icon", String(trail.icon_svg_id || ""));
    stepperEl.innerHTML = `<span data-trail-step-counter="true"><strong>${escapeTrailTitle(trail)}</strong> · ${isEn ? `Step ${safeIdx + 1}/${total}` : `Paso ${safeIdx + 1}/${total}`} (${escapeHtml(`${cur.book} ${cur.chapter}:${cur.verse}`)})</span>${chips}<button type="button" id="btnLifeTrailNextStep" class="uls-chip" data-trail-step-index="${nextIdx}">${isEn ? `Next (${nextIdx + 1}/${total}) →` : `Siguiente (${nextIdx + 1}/${total}) →`}</button>`;
    if (!stepperEl._trailStepperBound && typeof stepperEl.addEventListener === "function") {
      stepperEl._trailStepperBound = true;
      stepperEl.addEventListener("click", async (ev) => {
        const idxAttr = (ev?.target?.closest ? ev.target.closest("[data-trail-step-index]") : ev?.target)?.getAttribute?.("data-trail-step-index");
        const active = state.activeLifeTrail;
        const stops = active?.stepperAnchors || active?.parsedAnchors || [];
        if (idxAttr == null || stops.length === 0) return;
        const targetIdx = Number(idxAttr) || 0;
        const stop = stops[targetIdx];
        if (!stop) return;
        state.activeLifeTrailStepIndex = targetIdx;
        await navigate({ book: stop.book, chapter: stop.chapter, verse: stop.verse }, targetDoc);
        hydrateBookAndChapterSelectors(targetDoc);
        renderStepper(active, targetIdx);
      });
    }
  };
  const TRAIL_FALLBACK_REFS = { btnTrailConsuelo: ["PSA.23.1", "PSA.46.1", "MAT.11.28", "REV.21.4"], btnTrailPaz: ["JHN.14.27", "PHP.4.6", "ISA.26.3", "PSA.4.8"], btnTrailPerdon: ["LUK.15.11", "1JN.1.9", "PSA.103.12", "ISA.1.18"], btnTrailSabiduria: ["JAS.1.5", "PRO.3.5", "PSA.119.105", "COL.3.16"], btnTrailAmor: ["1CO.13.4", "1JN.4.8", "JHN.3.16", "ROM.8.39"], btnTrailFamilia: ["1CO.13.4", "EPH.5.25", "COL.3.13", "JOS.24.15"], btnTrailEsperanza: ["ROM.8.28", "JER.29.11", "HEB.11.1", "TIT.2.13"], btnTrailOracion: ["MAT.6.9", "PHP.4.6", "1TH.5.17", "PSA.145.18"], btnTrailCreacion: ["GEN.1.1", "PSA.19.1", "JHN.1.3", "COL.1.16"] };
  for (const [trailBtnId, anchor] of Object.entries(anchors)) {
    const tBtn = getEl(trailBtnId, targetDoc);
    if (!tBtn || typeof tBtn.addEventListener !== "function") continue;
    tBtn.addEventListener("click", async () => {
      state.activeTrailId = trailBtnId;
      const fbStops = (TRAIL_FALLBACK_REFS[trailBtnId] || []).map(parseLifeTrailRefString).filter(Boolean);
      const immediateTrail = state.hydratedLifeTrails?.trailByButtonId?.[trailBtnId] || { trail_id: trailBtnId, title_es: anchor?.label || tBtn.textContent?.trim() || trailBtnId, parsedAnchors: fbStops.length > 0 ? fbStops : [{ book: anchor.book, chapter: anchor.chapter, verse: anchor.verse, osis: `${anchor.book}.${anchor.chapter}.${anchor.verse}` }] };
      if ((immediateTrail.parsedAnchors || []).length > 0) {
        state.activeLifeTrail = { ...immediateTrail, stepperAnchors: immediateTrail.parsedAnchors };
        state.activeLifeTrailStepIndex = 0;
        renderStepper(state.activeLifeTrail, 0);
      }
      if (!state.hydratedLifeTrails && typeof dataLayer?.loadPericopesAndGlosses === "function") {
        try {
          const pgData = await dataLayer.loadPericopesAndGlosses();
          if (pgData) state.hydratedLifeTrails = hydrateLifeTrailsFromPericopesArtifact(pgData);
        } catch { /* Fallback */ }
      }
      const trailObj = state.hydratedLifeTrails?.trailByButtonId?.[trailBtnId] || immediateTrail;
      if (trailObj?.icon_svg_id) tBtn.setAttribute?.("data-trail-icon", String(trailObj.icon_svg_id));
      const baseAnchors = Array.isArray(trailObj?.parsedAnchors) ? trailObj.parsedAnchors : [];
      let startIdx = baseAnchors.findIndex((a) => a.book === anchor.book && a.chapter === anchor.chapter && a.verse === anchor.verse);
      const primaryStop = { book: anchor.book, chapter: anchor.chapter, verse: anchor.verse, osis: `${anchor.book}.${anchor.chapter}.${anchor.verse}` };
      const stepperAnchors = startIdx >= 0 ? baseAnchors : [primaryStop, ...baseAnchors];
      if (startIdx < 0) startIdx = 0;
      const stop = stepperAnchors[startIdx] || anchor;
      await navigate({ book: stop.book, chapter: stop.chapter, verse: stop.verse }, targetDoc);
      hydrateBookAndChapterSelectors(targetDoc);
      if (trailObj && stepperAnchors.length > 0) {
        state.activeLifeTrail = { ...trailObj, stepperAnchors };
        state.activeLifeTrailStepIndex = startIdx;
        renderStepper(state.activeLifeTrail, startIdx);
      }
    });
  }
}

// --- [drawer_study.js] ---
// ============================================================================
// web/mostrador/drawer_study.js — Gaveta 1 (Estudio 15-Col, Rosetta NSM-65 & Calibración WFST/Diacrónica)
// Decisiones D1-R41, D2-R41, D3-R41, D8-R41 · Costura Limpia ∂(C)=0
// ============================================================================

export const HAREL_STUDY_SUBTABS = ["words", "rosetta", "calibrate"];

function escHtml(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function renderProBovedaStudyAccordionHtml(uiLocale = "es", { lang = "es", work = "biblia" } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const datosHref = `datos/?work=${encodeURIComponent(work)}&lang=${encodeURIComponent(lang)}#calibracion`;
  return (
    `<details id="proBovedaCalibrationDetails" class="r9-stratum-accordion ek-mt-sm" data-pro-boveda="true" data-contextual-details="true" data-canonical-total-verses="${CANONICAL_TOTAL_VERSES}">` +
    `<summary>${isEn ? "More details & open data" : "Más detalles y datos abiertos"}</summary>` +
    `<div id="proBovedaStudyCalibSlot" class="ek-mt-xs"><p class="ek-meta">${isEn ? "Open to review passage style clarity, or explore complete research benchmarks in Open Data." : "Abre para revisar la claridad del pasaje o consulta la investigación completa en Datos Abiertos."} <a class="ek-btn-link" href="${escHtml(datosHref)}">${isEn ? "Open calibration lab in Open Data →" : "Abrir laboratorio en Datos Abiertos →"}</a></p></div>` +
    `</details>`
  );
}

/** Hidrata metadatos de nombres de libros (`web/data/book_names/<lang>.json`). */
export function hydrateBookNamesSourceBadge(bookNamesDoc = null) {
  const books = Array.isArray(bookNamesDoc?.books) ? bookNamesDoc.books : [];
  return { lang: String(bookNamesDoc?.lang || "es"), nameSource: String(bookNamesDoc?.name_source || bookNamesDoc?.lang || "es"), booksCount: books.length, sampleNsmSubtitle: String(books[0]?.nsm_subtitle || "") };
}

/** Hidrata integridad de módulos WASM (`web/wasm/wasm_manifest.json`). */
export function hydrateWasmManifestStatus(wasmManifest = null) {
  const modules = wasmManifest?.modules && typeof wasmManifest.modules === "object" ? wasmManifest.modules : { ekovoz_player_wasm: { path: "wasm/ekovoz_player_wasm.wasm" } };
  return { modules, hasPlayerWasm: Boolean(modules.ekovoz_player_wasm) };
}

/**
* Monta el HTML de una tarjeta con `id` raíz dentro de su contenedor anfitrión existente
* sin anidar un segundo `<div id="...">` duplicado (Apple HIG R36 — Decisión 4A / INV-ERG-16).
*/
export function mountCardHtmlIntoHost(hostEl, fullCardHtml) {
  if (!hostEl || typeof fullCardHtml !== "string") return false;
  const trimmed = fullCardHtml.trim();
  const hostId = typeof hostEl.getAttribute === "function" ? hostEl.getAttribute("id") : hostEl.id;
  if (hostId && trimmed.startsWith("<") && trimmed.includes(`id="${hostId}"`)) {
    const firstTagEnd = trimmed.indexOf(">");
    const lastTagStart = trimmed.lastIndexOf("</");
    if (firstTagEnd > 0 && lastTagStart > firstTagEnd) {
      const openTag = trimmed.slice(0, firstTagEnd + 1);
      const innerHtml = trimmed.slice(firstTagEnd + 1, lastTagStart);
      const attrRegex = /([a-zA-Z0-9_-]+)="([^"]*)"/g;
      let match;
      while ((match = attrRegex.exec(openTag)) !== null) {
        const [, attrName, attrVal] = match;
        if (attrName !== "id" && typeof hostEl.setAttribute === "function") {
          hostEl.setAttribute(attrName, attrVal);
        }
      }
      hostEl.innerHTML = innerHtml;
      return true;
    }
  }
  hostEl.innerHTML = trimmed;
  return true;
}

/**
* Sincroniza un código Strong activo en la Gaveta 1 (`#bibleEasyDrawerPanel`):
* resalta la tarjeta de la Matriz 15-Col, actualiza `#rosettaSearchInput` y filtra `#rosettaExplorerResultsRows` (`D2-R38`).
*/
export function syncActiveStrongInStudyDrawer(
  strongId,
  { state, targetDoc, getEl, mod = null, rosettaIndex = null } = {},
) {
  const cleanStrong = String(strongId || "").trim().toUpperCase();
  if (!cleanStrong || cleanStrong === "∅") return "";
  if (state) {
    state.activeStrongId = cleanStrong;
    state.rosettaQuery = cleanStrong;
  }
  if (!targetDoc || typeof getEl !== "function") return cleanStrong;

  const container = getEl("leipzig14ColStratumAction", targetDoc) || getEl("bibleEasyDrawerPanel", targetDoc);
  if (container) (mod?.highlightStudyCardByStrongId || highlightStudyCardByStrongId)(container, cleanStrong);
  const searchInp = getEl("rosettaSearchInput", targetDoc);
  if (searchInp) searchInp.value = cleanStrong;
  const rowsEl = getEl("rosettaExplorerResultsRows", targetDoc);
  if (rowsEl) {
    const renderRowsFn = mod?.renderPhilologyRosettaResultsRowsHtml || renderPhilologyRosettaResultsRowsHtml;
    const activeCat = state?.rosettaCategory || "all";
    const activeRef = state?.book ? `${state.book}.${Number(state.chapter) || 1}.${Number(state.verse) || 1}` : "";
    const idx = rosettaIndex || state?.rosettaIndex || null;
    rowsEl.innerHTML = renderRowsFn({ query: cleanStrong, category: activeCat, activeRef, rosettaIndex: idx });
    const listEl = getEl("rosettaExplorerResultsList", targetDoc);
    if (listEl) listEl.setAttribute("data-results-count", String(searchPhilologyRosettaIndex(cleanStrong, activeCat, 12, idx, activeRef).length));
  }
  return cleanStrong;
}

/**
* Hidrata la Gaveta 1 (Estudio 15-Col + Rosetta + Calibración WFST/Diacrónica) (`D3-R41` / `D10-R38` / `D2-R38`).
*/
export async function hydrateStudyDrawerPanel(ctx = {}) {
  const {
    state,
    dataLayer,
    targetDoc,
    getEl,
    getI18n,
    loadStudyModule,
    navigate,
    hydrateBookAndChapterSelectors,
    transitionSheet,
  } = ctx;
  const profilesSync = listOrthographyProfilesForLang(state.lang);
  const wfstHostSync = getEl("wfstAndScriptioContinuaHost", targetDoc);
  if (wfstHostSync) wfstHostSync.innerHTML = renderWfstAndScriptioContinuaInspectorHtml({ lang: state.lang, profileId: state.orthographyProfile || profilesSync[0]?.id || "INALI_PRACTICAL", sampleText: state.lastNavResult?.chapter?.verses?.[String(state.verse)] || undefined, uiLocale: state.uiLocale || "es" });
  const thermoPanelSync = getEl("bibleAnalyticalThermometerPanel", targetDoc);
  if (thermoPanelSync) thermoPanelSync.innerHTML = renderAnalyticalThermometerHtml({ verses: state.lastNavResult?.chapter?.verses || {}, bookCode: state.book, osisRef: `${state.book}.${state.chapter}.${state.verse}`, includeInlineSubstitutionsDetails: false, uiLocale: state.uiLocale || state.lang || "es" });
  const [mod, matrixChapter, nsmLexicon, rosettaIndex] = await Promise.all([
    loadStudyModule(),
    dataLayer.loadMatrixChapter(state.book, state.chapter),
    typeof dataLayer.loadNsmRealiaLexicon === "function" ? dataLayer.loadNsmRealiaLexicon() : null,
    typeof dataLayer.loadPhilologyRosettaIndex === "function" ? dataLayer.loadPhilologyRosettaIndex() : null,
  ]);
  if (rosettaIndex) { hydratePhilologyRosettaIndex(rosettaIndex); state.rosettaIndex = rosettaIndex; }
  if (!state.pericopesAndGlossesLoaded && typeof dataLayer.loadPericopesAndGlosses === "function") {
    state.pericopesAndGlossesLoaded = true;
    try { const pgData = await dataLayer.loadPericopesAndGlosses(); if (pgData) { hydratePericopesAndGlosses(pgData); hydrateCulturalGlossesLexicon(pgData.cultural_glosses || pgData); state.hydratedLifeTrails = hydrateLifeTrailsFromPericopesArtifact(pgData); } } catch { /* Non-fatal */ }
  }
  if (!state.diachronicRegisterLoaded && typeof dataLayer.loadDiachronicRegisterAudit === "function") {
    state.diachronicRegisterLoaded = true;
    try { const drData = await dataLayer.loadDiachronicRegisterAudit(); if (drData) { hydrateDiachronicRegister(drData); } } catch { /* Non-fatal */ }
  }
  // L2 reports (annotationIndexReport, blindCalibrationReport) load exclusively in /datos/#calibracion
  const i18nInstance = typeof getI18n === "function" ? getI18n() : null;
  const staticRosettaHostEl = getEl("philologyRosettaStaticHost", targetDoc);
  const studyOpts = {
    book: state.book, chapter: state.chapter, verse: state.verse, lang: state.lang,
    uiLocale: state.uiLocale || "es", scope: state.studyScope || "verse",
    studyWordPage: state.studyWordPage || 1, pageSize: resolveDefaultStudyPageSize(targetDoc?.defaultView),
    activeStrongId: state.activeStrongId || "", nsmLexicon, rosettaIndex,
    rosettaQuery: state.rosettaQuery || "", rosettaCategory: state.rosettaCategory || "all",
    includeInlineStrata: false, includeRosettaInspector: !staticRosettaHostEl, includeExplorer: !staticRosettaHostEl,
    i18n: i18nInstance, t: i18nInstance ? (k, p) => i18nInstance.t(k, p) : undefined,
  };
  const html = mod.renderStudy14ColDrawerHtml(matrixChapter, studyOpts);
  const container =
    getEl("leipzig14ColStratumAction", targetDoc) ||
    getEl("bibleEasyDrawerPanel", targetDoc);
  if (container) {
    container.setAttribute?.("data-study-contextual-tabs", "3");
    if (targetDoc?.activeElement?.id !== "rosettaSearchInput") {
      container.innerHTML = html;
    }
    if (state.activeStrongId) {
      syncActiveStrongInStudyDrawer(state.activeStrongId, {
        state,
        targetDoc,
        getEl,
        mod,
        rosettaIndex,
      });
    }
    const staticRowsEl = getEl("rosettaExplorerResultsRows", targetDoc);
    if (staticRosettaHostEl) {
      if (!staticRosettaHostEl.innerHTML || !staticRosettaHostEl.innerHTML.includes("rosettaExplorerResultsRows")) {
        const renderExplorerFn =
          typeof mod.renderPhilologyRosettaExplorerHtml === "function"
            ? mod.renderPhilologyRosettaExplorerHtml
            : renderPhilologyRosettaExplorerHtml;
        staticRosettaHostEl.innerHTML = renderExplorerFn({
          query: state.rosettaQuery || "",
          category: state.rosettaCategory || "all",
          activeRef: `${state.book}.${state.chapter}.${state.verse}`,
          rosettaIndex,
          uiLocale: state.uiLocale || "es",
        });
      }
      let summarySlot = getEl("philologyRosettaSummarySlot", targetDoc);
      if (!summarySlot && targetDoc?.createElement && typeof staticRosettaHostEl.appendChild === "function") {
        let auditDetails = getEl("rosettaCalibrationAuditDetails", targetDoc);
        if (!auditDetails) {
          auditDetails = targetDoc.createElement("details");
          auditDetails.id = "rosettaCalibrationAuditDetails";
          auditDetails.className = "r9-stratum-accordion ek-mt-sm";
          const auditSummary = targetDoc.createElement("summary");
          const isEnLoc = String(state.uiLocale || "es").toLowerCase().startsWith("en");
          auditSummary.innerHTML = `${svgIcon("layers", { size: 14 })} ${isEnLoc
            ? "Roots in this passage vs global search (12 languages)"
            : "En este pasaje vs búsqueda global (12 lenguas)"}`;
          summarySlot = targetDoc.createElement("div");
          summarySlot.id = "philologyRosettaSummarySlot";
          summarySlot.setAttribute?.("data-passage-ref", `${state.book}.${state.chapter}.${state.verse}`);
          auditDetails.appendChild(auditSummary);
          auditDetails.appendChild(summarySlot);
          staticRosettaHostEl.appendChild(auditDetails);
        } else {
          summarySlot = getEl("philologyRosettaSummarySlot", targetDoc);
        }
      }
      if (summarySlot) {
        const renderInspectorFn =
          typeof mod.renderPhilologyRosettaInspectorHtml === "function"
            ? mod.renderPhilologyRosettaInspectorHtml
            : renderPhilologyRosettaInspectorHtml;
        summarySlot.innerHTML =
          renderInspectorFn(matrixChapter?.rows || [], {
            ...studyOpts,
            includeExplorer: false,
          }) +
          buildRosettaMultiPivotCompareHtml({
            book: state.book,
            chapter: state.chapter,
            verse: state.verse,
            rosettaIndex,
            activeRows: matrixChapter?.rows || [],
            uiLocale: state.uiLocale || "es",
          });
      }
      if (staticRowsEl) {
        const renderRowsFn =
          typeof mod.renderPhilologyRosettaResultsRowsHtml === "function"
            ? mod.renderPhilologyRosettaResultsRowsHtml
            : renderPhilologyRosettaResultsRowsHtml;
        staticRowsEl.innerHTML = renderRowsFn({
          query: state.rosettaQuery || "",
          category: state.rosettaCategory || "all",
          activeRef: `${state.book}.${state.chapter}.${state.verse}`,
          rosettaIndex,
        });
      }
    }
    const syncRosettaRows = () => {
      const rowsEl = getEl("rosettaExplorerResultsRows", targetDoc);
      if (!rowsEl) return false;
      const activeRef = `${state.book}.${state.chapter}.${state.verse}`;
      const bookPref = `${String(state.book || "").toUpperCase()}.`;
      const cleanRq = String(state.rosettaQuery || "").trim();
      const items = searchPhilologyRosettaIndex(cleanRq, state.rosettaCategory || "all", cleanRq ? 12 : 1, rosettaIndex, activeRef)
        .sort((a, b) => (String(b?.ref || "").toUpperCase().startsWith(bookPref) ? 1 : 0) - (String(a?.ref || "").toUpperCase().startsWith(bookPref) ? 1 : 0));
      if (typeof rowsEl.insertBefore === "function" && targetDoc?.createElement) {
        reconcileKeyedList(rowsEl, items, (it) => it.id, (_it, _i, d) => d.createElement("button"), (btn, it) => {
          btn.type = "button";
          btn.className = "uls-chip rosetta-jump-chip";
          patchTextAndAttrs(btn, [{ text: `${it.title} → ${it.ref}`, attrs: { "data-rosetta-ref": it.ref, "data-rosetta-strong": it.strong, "data-rosetta-category": it.category, title: it.detail } }]);
        });
      } else {
        reconcileKeyedList(rowsEl, items, (it) => it.id, (it) => it);
        const renderRowsFn = typeof mod.renderPhilologyRosettaResultsRowsHtml === "function" ? mod.renderPhilologyRosettaResultsRowsHtml : renderPhilologyRosettaResultsRowsHtml;
        rowsEl.innerHTML = renderRowsFn({ query: state.rosettaQuery || "", category: state.rosettaCategory || "all", activeRef, rosettaIndex });
      }
      const listEl = getEl("rosettaExplorerResultsList", targetDoc);
      if (listEl) patchTextAndAttrs(listEl, [{ attrs: { "data-results-count": String(items.length) } }]);
      return true;
    };
    const catSel = getEl("rosettaFilterCategorySelect", targetDoc);
    if (catSel && typeof catSel.addEventListener === "function") {
      catSel.setAttribute?.("data-action", "rosetta-filter-cat");
      bindSurfaceActions(catSel, { "rosetta-filter-cat": async (e) => { patchStoreState(ctx, { rosettaCategory: String(e?.target?.value || catSel.value || "all") }); if (!syncRosettaRows()) await hydrateStudyDrawerPanel(ctx); } }, { scope: "rosetta-cat", events: ["change"] });
    }
    const searchInp = getEl("rosettaSearchInput", targetDoc);
    if (searchInp && typeof searchInp.addEventListener === "function") {
      searchInp.setAttribute?.("data-action", "rosetta-search");
      bindSurfaceActions(searchInp, { "rosetta-search": async (e) => { patchStoreState(ctx, { rosettaQuery: String(e?.target?.value ?? searchInp.value ?? "") }); if (!syncRosettaRows()) await hydrateStudyDrawerPanel(ctx); } }, { scope: "rosetta-search", events: ["input", "change"] });
    }
    const handleRosettaNavClick = async (e) => {
      const rosettaBtn = e?.target?.closest ? e.target.closest("[data-rosetta-ref]") : e?.target?.getAttribute?.("data-rosetta-ref") ? e.target : null;
      const rosettaRef = rosettaBtn?.getAttribute?.("data-rosetta-ref");
      if (!rosettaRef) return false;
      const rosettaStrong = rosettaBtn?.getAttribute?.("data-rosetta-strong");
      if (rosettaStrong) state.activeStrongId = String(rosettaStrong).toUpperCase();
      const parsedRosetta = parseBiblicalCoordinateReference(rosettaRef);
      if (parsedRosetta && parsedRosetta.bookCode) {
        await navigate({ book: parsedRosetta.bookCode, chapter: parsedRosetta.chapter || 1, verse: parsedRosetta.verse || 1 }, targetDoc);
        hydrateBookAndChapterSelectors(targetDoc);
      }
      return true;
    };
    if (staticRosettaHostEl && typeof staticRosettaHostEl.addEventListener === "function" && !staticRosettaHostEl._rosettaClickBound) {
      staticRosettaHostEl._rosettaClickBound = true;
      staticRosettaHostEl.addEventListener("click", handleRosettaNavClick);
    }
    bindStudyWordPagerEvents({ containerEl: container, state, onPageChange: () => hydrateStudyDrawerPanel(ctx) });
    if (typeof container.addEventListener === "function" && !container._scopeListenerBound) {
      container._scopeListenerBound = true;
      container.addEventListener("click", async (e) => {
        if (await handleRosettaNavClick(e)) return;
        const proposeBtn = e?.target?.closest ? e.target.closest("[data-propose-strong-id]") : e?.target?.getAttribute?.("data-propose-strong-id") ? e.target : null;
        if (proposeBtn) {
          const propStrong = proposeBtn.getAttribute?.("data-propose-strong-id");
          if (propStrong && propStrong !== "∅") state.activeStrongId = String(propStrong).toUpperCase();
          await transitionSheet("field", targetDoc);
          return;
        }
        const slotBtn = e?.target?.closest ? e.target.closest("[data-elicitation-slot]") : e?.target?.getAttribute?.("data-elicitation-slot") ? e.target : null;
        if (slotBtn) {
          const slotStrong = slotBtn.getAttribute?.("data-strong") || slotBtn.getAttribute?.("data-strong-id");
          const slotVerse = Number(slotBtn.getAttribute?.("data-verse")) || state.verse;
          if (slotStrong && slotStrong !== "∅") state.activeStrongId = String(slotStrong).toUpperCase();
          state.verse = slotVerse;
          await transitionSheet("field", targetDoc);
          return;
        }
        const mdChip = e?.target?.closest?.("[data-study-word-idx]");
        if (mdChip) {
          const nextIdx = Number(mdChip.getAttribute?.("data-study-word-idx"));
          if (Number.isInteger(nextIdx)) {
            state.activeWordIdx = nextIdx;
            const hitStrong = selectStudyMasterWordIndex(container, nextIdx)?.getAttribute?.("data-strong-id");
            if (hitStrong && hitStrong !== "∅") syncActiveStrongInStudyDrawer(hitStrong, { state, targetDoc, getEl, mod, rosettaIndex });
          }
          return;
        }
        const mdNav = e?.target?.closest?.("[data-md-nav]");
        if (mdNav && !mdNav.disabled) {
          const cards = Array.from(container.querySelectorAll?.(".leipzig-14col-card") || []);
          const curIdx = Math.max(0, cards.findIndex((c) => !c.hidden));
          const delta = mdNav.getAttribute?.("data-md-nav") === "prev" ? -1 : 1;
          const nextIdx = Math.max(0, Math.min(cards.length - 1, curIdx + delta));
          state.activeWordIdx = nextIdx;
          const hitStrong = selectStudyMasterWordIndex(container, nextIdx)?.getAttribute?.("data-strong-id");
          if (hitStrong && hitStrong !== "∅") syncActiveStrongInStudyDrawer(hitStrong, { state, targetDoc, getEl, mod, rosettaIndex });
          return;
        }
        const cardEl = e?.target?.closest ? e.target.closest(".leipzig-14col-card[data-strong-id]") : e?.target?.getAttribute?.("data-strong-id") ? e.target : null;
        if (cardEl) {
          const cardStrong = cardEl.getAttribute?.("data-strong-id");
          if (cardStrong && cardStrong !== "∅") syncActiveStrongInStudyDrawer(cardStrong, { state, targetDoc, getEl, mod, rosettaIndex });
          return;
        }
        const btn = e?.target?.closest ? e.target.closest("[data-study-scope]") : e?.target?.getAttribute?.("data-study-scope") ? e.target : null;
        const nextScope = btn?.getAttribute?.("data-study-scope");
        if (nextScope === "verse" || nextScope === "chapter" || nextScope === "gmis") {
          state.studyScope = nextScope;
          state.studyWordPage = 1;
          await hydrateStudyDrawerPanel(ctx);
        }
      });
    }
  }

  if (typeof mod.renderStudyStrataCards === "function") {
    const strata = mod.renderStudyStrataCards(matrixChapter, studyOpts);
    const nsmCard = getEl("nsm65StratumCard", targetDoc);
    if (nsmCard) nsmCard.innerHTML = strata.nsmHtml;
    const realiaCard = getEl("realiaMetrologyStratumCard", targetDoc);
    if (realiaCard) realiaCard.innerHTML = strata.realiaHtml;
    const tskCard = getEl("tskCrossRefsStratumCard", targetDoc);
    if (tskCard) tskCard.innerHTML = strata.tskHtml;
  }

  await hydrateOnomasticonAndUbsPanels({ state, dataLayer, targetDoc, getEl, navigate, hydrateBookAndChapterSelectors, parseBiblicalCoordinateReference });
  const formulaicHost = getEl("studyFormulaicParallelsHost", targetDoc);
  if (formulaicHost) {
    if (!state.formulaicIndexData && typeof dataLayer?.loadJson === "function") {
      try { const fj = await dataLayer.loadJson("data/formulaic_index.json"); if (fj) state.formulaicIndexData = fj; } catch { /* Non-fatal fallback */ }
    }
    formulaicHost.innerHTML = renderFormulaicParallelsCardHtml({ book: state.book, chapter: state.chapter, verse: state.verse, formulaicIndex: state.formulaicIndexData || null, uiLocale: state.uiLocale || "es" });
    if (typeof formulaicHost.addEventListener === "function" && !formulaicHost._formulaicBound) {
      formulaicHost._formulaicBound = true;
      formulaicHost.addEventListener("click", async (e) => {
        const btn = e?.target?.closest ? e.target.closest("[data-formulaic-ref]") : e?.target?.getAttribute?.("data-formulaic-ref") ? e.target : null;
        const targetRef = btn?.getAttribute?.("data-formulaic-ref");
        if (!targetRef) return;
        const parsed = parseBiblicalCoordinateReference(targetRef);
        if (parsed && parsed.bookCode && typeof navigate === "function") {
          await navigate({ book: parsed.bookCode, chapter: parsed.chapter || 1, verse: parsed.verse || 1 }, targetDoc);
          if (typeof hydrateBookAndChapterSelectors === "function") hydrateBookAndChapterSelectors(targetDoc);
        }
      });
    }
  }

  const strataChipsBar = getEl("studyStrataChipsBar", targetDoc);
  const stratumTargets = ["studyTskFormulaicAccordion", "studyOnomasticonAccordion", "studyUbsAccordion", "studyRealiaAccordion"];
  const applySingleActiveStratum = (activeId) => {
    const chosenId = stratumTargets.includes(activeId) ? activeId : stratumTargets[0];
    state.activeStudyStratum = chosenId;
    if (container) container.setAttribute?.("data-single-active-stratum", chosenId);
    for (const sId of stratumTargets) {
      const panel = getEl(sId, targetDoc);
      if (!panel) continue;
      const openThis = sId === chosenId;
      panel.hidden = !openThis;
      if ("open" in panel) panel.open = openThis;
      panel.setAttribute?.("data-active-stratum", openThis ? "true" : "false");
    }
    if (strataChipsBar) {
      for (const btn of Array.from(strataChipsBar.querySelectorAll?.("[data-stratum-target]") || [])) {
        const isSel = btn.getAttribute?.("data-stratum-target") === chosenId;
        btn.classList?.toggle?.("is-active", isSel);
        btn.setAttribute?.("aria-selected", isSel ? "true" : "false");
      }
    }
  };
  applySingleActiveStratum(state.activeStudyStratum || stratumTargets[0]);
  if (strataChipsBar) {
    attachRovingTabindex(strataChipsBar, '[role="tab"]', { activateOnArrow: true });
    if (typeof strataChipsBar.addEventListener === "function" && !strataChipsBar._strataChipsBound) {
      strataChipsBar._strataChipsBound = true;
      strataChipsBar.addEventListener("click", (ev) => {
        const targetId = ev?.target?.closest?.("[data-stratum-target]")?.getAttribute?.("data-stratum-target");
        if (!targetId) return;
        applySingleActiveStratum(targetId);
        getEl(targetId, targetDoc)?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
      });
    }
  }

  const mdStripEl = container?.querySelector?.(".md-master-strip");
  if (mdStripEl) {
    attachRovingTabindex(mdStripEl, '[role="tab"]', {
      activateOnArrow: true,
      onSelect: (_el, idx) => {
        state.activeWordIdx = idx;
        const hitStrong = selectStudyMasterWordIndex(container, idx)?.getAttribute?.("data-strong-id");
        if (hitStrong && hitStrong !== "∅") syncActiveStrongInStudyDrawer(hitStrong, { state, targetDoc, getEl, mod, rosettaIndex });
      },
    });
  }

  const proAccSlot = getEl("proBovedaStudyAccordionSlot", targetDoc);
  resolveSurfacePlane(state);
  if (proAccSlot) {
    mountCardHtmlIntoHost(
      proAccSlot,
      renderProBovedaStudyAccordionHtml(state.uiLocale || "es", {
        lang: state.lang || "es",
        work: state.activeWork || "biblia",
      }),
    );
  }

  return html;
}

export async function resolvePrimaryStrongForVerse(state, dataLayer) {
  try {
    const matrixChapter = await dataLayer.loadMatrixChapter(state.book, state.chapter);
    const rows = Array.isArray(matrixChapter?.rows) ? matrixChapter.rows : [];
    let fallbackStrong = "";
    for (const r of rows) {
      const isArr = Array.isArray(r);
      const vNum = isArr ? Number(r[1]) : Number(r?.verse);
      const strong = String(isArr ? (r[6] || "") : (r?.c07_strong_id || "")).trim().toUpperCase();
      if (vNum !== Number(state.verse) || !strong || strong === "∅") continue;
      if (!fallbackStrong) fallbackStrong = strong;
      const morph = isArr ? (r[4] || "") : (r?.c08_morph_code || "");
      const role = isArr ? (r[9] || "") : (r?.c09_macula_role || "");
      const domain = isArr ? (r[5] || "") : (r?.c11_semantic_domain || "");
      const nsm = isArr ? (r[11] || "") : (r?.c13_nsm_65 || "");
      if (strong.includes("+") || !isClosedClassFunctionTag(domain, role, morph, nsm)) return strong;
    }
    if (fallbackStrong) return fallbackStrong;
  } catch {
    // Fallback by testament
  }
  return "";
}
