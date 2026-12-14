// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D05-HIG17 | validator_and_census_lab.js]
// Laboratorio Técnico L2 (`/datos/#validador`, `#censo`, `#calibracion`):
// Validador local de 8 candados y calibración I+D cargado por hash en demanda.
// ============================================================================

import { auditExternalFileClient } from "../mostrador/concordance_search.js";
import { BIBLE_CONSTANTS } from "../mostrador/data_layer.js";
import { decodeSdbhHierarchicalCode, translateNsm65PrimePhrase } from "../mostrador/estudio.js";
import { formatSourceCorpusLabel } from "../mostrador/human_labels.js";
import { renderCascadeAndLadderHtml } from "../mostrador/mejorar.js";
import { validateAllEightLocksPda } from "../mostrador/mejorar_locks_pda.js";
import { renderWorkshopElicitAndCldfSectionHtml } from "../mostrador/workshop_elicit_and_cldf.js";
import { summarizeAnnotationIndexTotals, summarizeDiachronicAndBlindCalibration } from "../mostrador/study_verse_viewmodel.js";
import { renderStudyBicanonicalAndDiachronicPanelHtml } from "../mostrador/study_bicanonical_and_diachronic.js";
import { svgIcon } from "../mostrador/svg_icons.js";
import {
  renderEditorialProvenanceCardHtml,
  renderMasterCensusBoardSectionHtml,
} from "./authenticity_lab.js";
import {
  CLI_BRIDGE_SURFACE_MAP,
  DEEP_PROJECTION_SUBKEYS,
  L2_LAB_ROUTES,
} from "../mostrador/lab_and_cli_contract.js";

/**
 * Monta los oyentes locales del Validador USFM/DOCX (8 controles deterministas) en `#datosExternalValidatorHost`.
 */
export function mountValidatorAndCensusLab({
  doc = globalThis.document,
  getUiLocale = () => "es",
  esc = (v) => String(v ?? ""),
} = {}) {
  if (!doc) return { bound: false, cliCount: Object.keys(CLI_BRIDGE_SURFACE_MAP).length };

  const fileInput = doc.getElementById("datosDraftFileInput");
  const draftInput = doc.getElementById("datosDraftInput");
  const runBtn = doc.getElementById("btnRunDatosAudit");
  const outEl = doc.getElementById("datosAuditResult");

  if (fileInput && !fileInput._ekLabBound) {
    fileInput._ekLabBound = true;
    fileInput.addEventListener("change", async () => {
      const f = fileInput.files?.[0];
      if (!f || !draftInput) return;
      try {
        const res = await auditExternalFileClient({
          fileName: f.name,
          bytes: new Uint8Array(await f.arrayBuffer()),
        });
        draftInput.value = res.extractedText || "";
      } catch (err) {
        if (outEl) {
          outEl.hidden = false;
          outEl.textContent = `Error reading/lectura: ${err?.message || "unknown"}`;
        }
      }
    });
  }

  if (runBtn && !runBtn._ekLabBound) {
    runBtn._ekLabBound = true;
    runBtn.addEventListener("click", () => {
      const isEn = String(getUiLocale() || "es").toLowerCase().startsWith("en");
      const text = String(draftInput?.value || "").trim();
      if (!outEl) return;
      outEl.hidden = false;
      if (!text) {
        outEl.textContent = isEn
          ? "Paste or load a .usfm/.txt/.docx draft first."
          : "Escribe o carga un borrador .usfm/.txt/.docx primero.";
        return;
      }
      const res = validateAllEightLocksPda({ oldSurface: text, newSurface: text });
      const passedCount = res.locks.filter((l) => l.passed).length;
      const badges = res.locks
        .map((lk) => `<span class="workshop-info-badge">${lk.passed ? svgIcon("check", { size: 13 }) : "×"} ${esc(lk.label)}</span>`)
        .join(" ");
      const heading = isEn
        ? `Result: ${passedCount}/${res.locks.length} editorial checks passed`
        : `Resultado: ${passedCount}/${res.locks.length} controles aprobados`;
      outEl.innerHTML = `<strong>${heading}</strong><div class="ek-row-wrap ek-mt-xs">${badges}</div>`;
    });
  }

  const existingLadderSlot = doc.getElementById("datosCascadeLadderSlot");
  const isEnUi = String(getUiLocale() || "es").toLowerCase().startsWith("en");
  const cascadeTitleEl = doc.getElementById("datosCascadeTitle");
  if (cascadeTitleEl) {
    cascadeTitleEl.textContent = isEnUi
      ? "Community Cascade (L1–L5) & 250-Verse Elicitation Ladder"
      : "Cascada Comunitaria (L1–L5) y Escalera de 250 Versículos";
  }
  const ladderContentHtml =
    renderCascadeAndLadderHtml({ lang: "stp", uiLocale: isEnUi ? "en" : "es" }) +
    renderWorkshopElicitAndCldfSectionHtml({ lang: "stp", uiLocale: isEnUi ? "en" : "es" });
  if (existingLadderSlot) {
    existingLadderSlot.innerHTML = ladderContentHtml;
  } else {
    const validatorHost = doc.getElementById("datosExternalValidatorHost");
    if (validatorHost && typeof doc.createElement === "function") {
      const details = doc.createElement("details");
      details.id = "datosCascadeLadderDetails";
      details.className = "r9-stratum-accordion ek-mt-xs";
      const summary = doc.createElement("summary");
      summary.className = "ek-title-sm";
      summary.textContent = isEnUi
        ? "Community Cascade (L1–L5) & 250-Verse Elicitation Ladder"
        : "Cascada Comunitaria (L1–L5) y Escalera de 250 Versículos";
      const slot = doc.createElement("div");
      slot.id = "datosCascadeLadderSlot";
      slot.className = "ek-stack-xs ek-mt-xs";
      slot.innerHTML = ladderContentHtml;
      details.appendChild?.(summary);
      details.appendChild?.(slot);
      validatorHost.appendChild?.(details);
    }
  }

  return {
    bound: true,
    routes: L2_LAB_ROUTES,
    schemaArtifacts: Object.keys(DEEP_PROJECTION_SUBKEYS).length,
    cliCommands: Object.keys(CLI_BRIDGE_SURFACE_MAP).length,
  };
}

/**
 * Carga métricas de calibración e índice de anotación para `/datos/#calibracion`.
 */
export async function hydrateCalibrationLabSlot({
  slotEl,
  lang = "es",
  uiLocale = "es",
  fetchFn = globalThis.fetch,
} = {}) {
  if (!slotEl || typeof fetchFn !== "function") return { loaded: false };
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  try {
    const [annResp, blindResp] = await Promise.all([
      fetchFn("../data/annotation_index_report.json", { cache: "no-store" }),
      fetchFn("../data/blind_calibration_report.json", { cache: "no-store" }),
    ]);
    const ann = annResp?.ok ? await annResp.json() : null;
    const blind = blindResp?.ok ? await blindResp.json() : null;
    const tot = ann?.totals || {};
    const evals = Array.isArray(blind) ? blind.length : Number(blind?.verses_evaluated || 0);
    const macula = Number(tot.nt_macula_tokens || 0);
    const tagnt = Number(tot.nt_tagnt_spanish_tokens || 0);
    const versesNt = Number(tot.versification_verses_nt || 0);
    const versesOt = Number(tot.versification_verses_ot || 0);
    slotEl.innerHTML =
      `<div id="proBovedaCalibrationDetails" class="ek-stack-xs" data-lab-lang="${String(lang || "es")}">` +
      `<div class="ek-row-wrap">` +
      `<span class="workshop-info-badge">MACULA NT: ${macula.toLocaleString("en-US")}</span>` +
      `<span class="workshop-info-badge">TAGNT ES: ${tagnt.toLocaleString("en-US")}</span>` +
      `<span class="workshop-info-badge">Verses AT+NT: ${(versesOt + versesNt).toLocaleString("en-US")}</span>` +
      `<span class="workshop-info-badge">${isEn ? "Blind cal.:" : "Cal. ciega:"} ${evals.toLocaleString("en-US")}</span>` +
      `</div>` +
      `<div id="proBovedaFullCardsSlot"></div>` +
      `<p class="ek-meta ek-m-0">${isEn ? "Full technical calibration schemas loaded on demand." : "Esquemas técnicos cargados bajo demanda en esta vista."}</p>` +
      `</div>`;
    const fullSlot = slotEl.querySelector?.("#proBovedaFullCardsSlot");
    if (fullSlot) {
      await hydrateProBovedaStudyCalibration({
        slotEl: fullSlot,
        state: {
          lang,
          book: "GEN",
          uiLocale,
          annotationIndexReport: ann,
          blindCalibrationReport: blind,
        },
        dataLayer: {
          loadDiachronicRegisterAudit: async () => {
            const r = await fetchFn("../data/diachronic_register_es.json", { cache: "no-store" });
            return r?.ok ? r.json() : null;
          },
          loadOnomasticonCatalog: async () => null,
        },
      }).catch(() => {});
    }
    return { loaded: true, macula, evals };
  } catch {
    slotEl.textContent = isEn
      ? "Calibration metrics available via /data/*.json."
      : "Métricas de calibración disponibles al consultar /data/*.json.";
    return { loaded: false };
  }
}

function escHtml(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/**
 * Proyecta métricas I+D de conservación léxica (`annotation_index_report.json`) y benchmark `chrF++`
 * (`blind_calibration_report.json`) dentro del plano técnico L2 (`/datos/#calibracion`).
 */
export function renderAnnotationAndBlindCalibrationCardHtml({
  annotationReport = null,
  blindCalibrationRows = null,
  diachronicRegister = null,
  masterCensus = null,
  editorialProvenance = null,
  onomasticonTotalCount = 0,
  sampleRow = null,
  activeLang = "es",
  activeBook = "GEN",
  uiLocale = "es",
  includeMacroChips = true,
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const canonicalVerses = Number(BIBLE_CONSTANTS?.CANONICAL_VERSES_COUNT || 31102);
  const canonicalCols = Number(
    BIBLE_CONSTANTS?.MATRIX_TIER0_DESCRIPTORS_COUNT || BIBLE_CONSTANTS?.MATRIX_COLUMNS_COUNT || 15,
  );
  const sampleSdbh = sampleRow?.c11_semantic_domain
    ? decodeSdbhHierarchicalCode(sampleRow.c11_semantic_domain, uiLocale).label
    : "";
  const sampleNsm = sampleRow?.c13_nsm_65
    ? translateNsm65PrimePhrase(sampleRow.c13_nsm_65, uiLocale)
    : "";

  const parts = [];
  if (annotationReport && typeof annotationReport === "object") {
    const totals = annotationReport.totals || {};
    const ratios = annotationReport.ratios || {};
    const thresholds = annotationReport.thresholds || {};
    const residualsByKind = annotationReport.residuals_by_kind || {};
    const sources = Array.isArray(annotationReport.sources) ? annotationReport.sources : [];
    const indexSha = String(annotationReport.index_sha256 || "");
    const residualsSha = String(annotationReport.residuals_sha256 || "");
    const otTokens = Number(totals.ot_tokens || 0);
    const ntTokens = Number(totals.nt_tokens || 0);
    const totalTokens = otTokens + ntTokens;
    const residualEntries = Object.entries(residualsByKind);
    const totalResiduals = residualEntries.reduce((acc, [, v]) => acc + (Number(v) || 0), 0);
    const residualBadges = residualEntries
      .map(
        ([kind, count]) =>
          `<span class="uls-badge" data-residual-kind="${escHtml(kind)}">${escHtml(kind)}: <strong>${Number(count) || 0}</strong></span>`,
      )
      .join(" ");
    const sourceBadges = sources
      .map(
        (src) =>
          `<span class="uls-badge" data-open-source-id="${escHtml(src.id)}" title="SHA-256: ${escHtml(src.sha256)}">${escHtml(formatSourceCorpusLabel(src.id, uiLocale))} (${escHtml(src.license)} · <code>${escHtml(String(src.sha256 || "").slice(0, 8))}</code>)</span>`,
      )
      .join(" ");
    const gatePass = Boolean(thresholds.pass);
    const ntSpanRatio = ((Number(ratios.nt_tagnt_spanish) || 0) * 100).toFixed(2);
    const minNtSpan = ((Number(thresholds.min_nt_tagnt_spanish) || 0.95) * 100).toFixed(0);
    const otUnannRatio = ((Number(ratios.ot_unannotated) || 0) * 100).toFixed(3);
    const ntUnannRatio = ((Number(ratios.nt_unannotated) || 0) * 100).toFixed(3);
    const otKetivRatio = ((Number(ratios.ot_ketiv) || 0) * 100).toFixed(3);
    const indexRelPath = String(
      annotationReport.index_rel_path || "obras/biblia/original_matrix/annotation_index_v1.tsv.zst",
    );

    parts.push(
      `<section class="calibration-mass-conservation-card" data-annotation-mass-conservation="true" data-total-tokens="${totalTokens}" data-total-residuals="${totalResiduals}" data-canonical-verses="${canonicalVerses}" data-matrix-columns="${canonicalCols}" data-index-sha256="${escHtml(indexSha.slice(0, 16))}" data-residuals-sha256="${escHtml(residualsSha.slice(0, 16))}" data-index-rel-path="${escHtml(indexRelPath)}">` +
      `<div class="calib-card-header">` +
      `<strong>${isEn ? "Lexical Concordance Coverage" : "Cobertura Léxica Completa"} (${totalTokens.toLocaleString("en-US")} ${isEn ? "words" : "palabras"} · ${canonicalVerses.toLocaleString("en-US")} vv.)</strong>` +
      `<span class="uls-badge" data-chrf-plus-plus="true" data-thresholds-pass="${gatePass}">${gatePass ? (isEn ? "Verified" : "Verificada") : "Check"}</span>` +
      `</div>` +
      `<div class="ek-stack-sm ek-mt-sm">` +
      `<span class="uls-badge">${isEn ? `NT Coverage ${ntSpanRatio}% (>=${minNtSpan}%) · OT Gap ${otUnannRatio}% · NT Gap ${ntUnannRatio}% · Variant ${otKetivRatio}%` : `Cobertura NT ${ntSpanRatio}% (>=${minNtSpan}%) · Brecha AT ${otUnannRatio}% · Brecha NT ${ntUnannRatio}% · Variantes ${otKetivRatio}%`}</span>` +
      (includeMacroChips && (sampleSdbh || sampleNsm)
        ? `<div class="hig-tech-meta">${sampleSdbh ? `<span>SDBH: ${escHtml(sampleSdbh)}</span>` : ""}${sampleSdbh && sampleNsm ? " · " : ""}${sampleNsm ? `<span>Semántica base: ${escHtml(sampleNsm)}</span>` : ""}</div>`
        : "") +
      (includeMacroChips
        ? `<div class="calib-badge-row"><span class="calib-row-label">${isEn ? `5 Residual Classes (${totalResiduals.toLocaleString("en-US")}):` : `5 Clases Residuales (${totalResiduals.toLocaleString("en-US")}):`}</span> ${residualBadges}</div>` +
          `<div class="calib-badge-row calib-sources-row"><span class="calib-row-label">${isEn ? `${sources.length} Open Sources:` : `${sources.length} Fuentes Abiertas:`}</span> ${sourceBadges}</div>`
        : `<p class="ek-meta ek-m-0">${isEn ? `${sources.length} open sources and ${totalResiduals.toLocaleString("en-US")} textual variants audited.` : `${sources.length} fuentes abiertas y ${totalResiduals.toLocaleString("en-US")} variantes auditadas.`}</p>`) +
      `</div></section>`,
    );
  }

  if (Array.isArray(blindCalibrationRows) && blindCalibrationRows.length > 0) {
    const booksOrder = ["GEN", "PSA", "ISA", "JON"];
    const byLang = new Map();
    for (const row of blindCalibrationRows) {
      const lc = String(row.lang_code || "").trim();
      if (!lc) continue;
      if (!byLang.has(lc)) {
        byLang.set(lc, { langCode: lc, macroFamily: String(row.macro_family || ""), cells: new Map() });
      }
      byLang.get(lc).cells.set(String(row.book_usfm || "").toUpperCase(), row);
    }
    const normLang = String(activeLang || "es").split("-")[0].toLowerCase();
    const normBook = String(activeBook || "GEN").toUpperCase();
    const headerCells = booksOrder
      .map((bk) => {
        const isActiveCol = bk === normBook;
        return `<th class="calib-th${isActiveCol ? " is-active-col" : ""}" data-book-col="${bk}" data-active-book-col="${isActiveCol}">${bk}</th>`;
      })
      .join("");
    const bodyRows = Array.from(byLang.values())
      .map((entry) => {
        const isActiveRow = entry.langCode.toLowerCase() === normLang;
        const tds = booksOrder
          .map((bk) => {
            const cell = entry.cells.get(bk);
            const isActiveCol = bk === normBook;
            if (!cell) return `<td class="calib-td-num">—</td>`;
            const chrf = Number(cell.chrf_plus_plus || 0).toFixed(1);
            const charF2 = Number(cell.char_f2 || 0).toFixed(1);
            const wordF2 = Number(cell.word_f2 || 0).toFixed(1);
            const lr = Number(cell.length_ratio_gale_church || 1).toFixed(2);
            const mattr = Number(cell.mattr_50 || 1).toFixed(2);
            const passGate = Boolean(cell.passes_release_gate);
            return `<td class="calib-td-num${isActiveRow && isActiveCol ? " is-active-cell" : ""}" data-calib-cell="${escHtml(entry.langCode)}:${bk}" data-passes-gate="${passGate}" data-active-cell="${isActiveRow && isActiveCol}" title="charF2=${charF2} · wordF2=${wordF2} · Gale-Church=${lr} · MATTR50=${mattr}">${chrf}${passGate ? "" : "⚠"}</td>`;
          })
          .join("");
        return (
          `<tr class="${isActiveRow ? "is-active-lang-row" : ""}" data-calib-lang="${escHtml(entry.langCode)}" data-active-lang-row="${isActiveRow}">` +
          `<td class="calib-td-lang"><code>${escHtml(entry.langCode)}</code> <span class="calib-family-tag">(${escHtml(entry.macroFamily)})</span></td>` +
          tds +
          `</tr>`
        );
      })
      .join("");

    parts.push(
      `<section class="blind-calibration-chrf-card ek-mt-sm" data-blind-calibration-matrix="true" data-langs-count="${byLang.size}" data-books-count="${booksOrder.length}">` +
      `<strong class="calib-matrix-title">${svgIcon("sliders", { size: 14 })} ${isEn ? `Cross-Language Benchmark (${byLang.size} Languages × 4 Passages)` : `Calibración Comparativa I+D (${byLang.size} Lenguas × 4 Pasajes)`}</strong>` +
      `<div class="hig-tech-meta" data-scientific-metrics="chrF++|Gale-Church|MATTR50">${isEn ? "Character fidelity · Alignment ratio · Vocabulary richness · Tier 1–3" : "Fidelidad de caracteres · Alineación de longitud · Riqueza léxica · Niveles 1–3"}</div>` +
      `<table class="calib-matrix-table"><thead><tr><th class="calib-th-lang">${isEn ? "Lang / Family" : "Lengua / Familia"}</th>${headerCells}</tr></thead><tbody>${bodyRows}</tbody></table>` +
      `</section>`,
    );
  }

  if (diachronicRegister && typeof diachronicRegister === "object") {
    const cs = diachronicRegister.corpus_summary || {};
    const bookVectors = diachronicRegister.book_vectors_66 || {};
    const normBook = String(activeBook || "GEN").toUpperCase();
    const bv = bookVectors[normBook] || null;
    const totalBooks = Object.keys(bookVectors).length;
    parts.push(
      `<section class="ek-card ek-mt-sm" data-diachronic-book-vector="${escHtml(normBook)}" data-diachronic-books-total="${totalBooks}">` +
      `<strong>${svgIcon("layers", { size: 14 })} ${isEn ? `Diachronic Register (${totalBooks || 66} Books · ${normBook})` : `Registro Diacrónico (${totalBooks || 66} Libros · ${normBook})`}</strong>` +
      `<dl class="ek-specs-dl ek-mt-xs">` +
      `<dt title="Mean AoA / EipenL">${isEn ? "Reading age / Clarity index" : "Edad de lectura / Índice de claridad"}</dt>` +
      `<dd>${Number(cs.mean_aoa_years || 0).toFixed(2)}y · ${Number(cs.mean_eipen_l || 0).toFixed(2)}</dd>` +
      `<dt title="MATTR-50 / MDD">${isEn ? "Vocabulary richness / Sentence depth" : "Riqueza léxica / Complejidad sintáctica"}</dt>` +
      `<dd>${Number(cs.mean_mattr_50 || 0).toFixed(3)} · ${Number(cs.mean_mdd || 0).toFixed(2)}</dd>` +
      `<dt>${isEn ? "Corpus Tiers (T1 / T2 / T3)" : "Niveles Corpus (T1 / T2 / T3)"}</dt>` +
      `<dd>${Number(cs.tier1_count || 0).toLocaleString("en-US")} / ${Number(cs.tier2_count || 0).toLocaleString("en-US")} / ${Number(cs.tier3_count || 0).toLocaleString("en-US")} (${cs.eight_locks_all_passed ? "8/8" : "Check"})</dd>` +
      (bv
        ? `<dt>${escHtml(normBook)} (${Number(bv.audited_verses || 0)} vv.)</dt>` +
        `<dd title="AoA ${Number(bv.mean_aoa_years || 0).toFixed(2)}y · MDD ${Number(bv.mean_mdd || 0).toFixed(2)}">${Number(bv.mean_aoa_years || 0).toFixed(2)}y · ${Number(bv.mean_mdd || 0).toFixed(2)} · ${Number(bv.mean_tokens || 0).toFixed(1)} tok/v · T1:${Number(bv.tier1_count || 0)} T2:${Number(bv.tier2_count || 0)} T3:${Number(bv.tier3_count || 0)}</dd>`
        : "") +
      `</dl></section>`,
    );
  }

  if (includeMacroChips && (annotationReport || diachronicRegister)) {
    const totHtml = annotationReport ? summarizeAnnotationIndexTotals(annotationReport, uiLocale).html : "";
    const calHtml = diachronicRegister
      ? summarizeDiachronicAndBlindCalibration({
          corpusSummary: diachronicRegister?.corpus_summary || null,
          blindReport: blindCalibrationRows,
          uiLocale,
        })
      : "";
    if (totHtml || calHtml) parts.push(`<section class="ek-card ek-mt-sm" data-pro-boveda-corpus="true">${totHtml}${calHtml}</section>`);
  }

  if (diachronicRegister) {
    parts.push(
      renderStudyBicanonicalAndDiachronicPanelHtml({
        book: activeBook || "GEN",
        chapter: 1,
        verse: 1,
        uiLocale,
      }),
    );
  }

  if (masterCensus && typeof masterCensus === "object") {
    parts.push(renderMasterCensusBoardSectionHtml(masterCensus, uiLocale));
  }

  if (onomasticonTotalCount > 0) {
    parts.push(
      `<section class="ek-card ek-mt-sm" data-pro-boveda-onomasticon="true" data-onomasticon-total="${Number(onomasticonTotalCount) || 3657}">` +
      `<strong>${svgIcon("book", { size: 14 })} ${isEn ? `Onomasticon & Semantic Domains (${Number(onomasticonTotalCount).toLocaleString("en-US")})` : `Onomasticon y Dominios Semánticos (${Number(onomasticonTotalCount).toLocaleString("en-US")})`}</strong>` +
      `<p class="ek-meta ek-mt-xs">${isEn ? "Complete Biblical proper names, Strong cross-links, and 15-descriptor matrix active in Study." : "Nombres propios bíblicos, enlaces Strong y matriz de 15 descriptores disponibles in situ dentro de Estudiar."}</p>` +
      `</section>`,
    );
  }

  if (editorialProvenance && typeof editorialProvenance === "object") {
    parts.push(
      renderEditorialProvenanceCardHtml(editorialProvenance, uiLocale, {
        masterCensus,
        includeBerneForm: false,
        idSuffix: "ProBoveda",
      }),
    );
  }

  return parts.join("");
}

/**
 * Hidrata bajo demanda los datos de Bóveda Pro dentro de `/datos/#calibracion` (`annotationReport` + `blindCalibrationRows` + `diachronicRegister` + `onomasticon`).
 */
export async function hydrateProBovedaStudyCalibration({
  slotEl,
  state,
  dataLayer,
  sampleRow = null,
} = {}) {
  if (!slotEl || !state) return false;
  const uiLocale = state.uiLocale || "es";
  const isEn = String(uiLocale).toLowerCase().startsWith("en");
  if (!state.annotationIndexReport && typeof dataLayer?.loadAnnotationIndexReport === "function") {
    try { state.annotationIndexReport = await dataLayer.loadAnnotationIndexReport(); } catch { }
  }
  if (!state.blindCalibrationReport && typeof dataLayer?.loadBlindCalibrationReport === "function") {
    try { state.blindCalibrationReport = await dataLayer.loadBlindCalibrationReport(); } catch { }
  }
  if (!state.diachronicRegisterPayload && typeof dataLayer?.loadDiachronicRegisterAudit === "function") {
    try { state.diachronicRegisterPayload = await dataLayer.loadDiachronicRegisterAudit(); } catch { }
  }
  if (!state.masterCensusSummary && typeof dataLayer?.loadMasterCensusSummary === "function") {
    try { state.masterCensusSummary = await dataLayer.loadMasterCensusSummary(); } catch { }
  }
  if (!state.editorialProvenance && typeof dataLayer?.loadEditorialProvenance === "function") {
    try { state.editorialProvenance = await dataLayer.loadEditorialProvenance(); } catch { }
  }
  if (!state.onomasticonEntries && typeof dataLayer?.loadOnomasticonCatalog === "function") {
    try {
      const onoLoaded = await dataLayer.loadOnomasticonCatalog();
      if (Array.isArray(onoLoaded?.entries)) {
        state.onomasticonEntries = onoLoaded.entries;
        state.onomasticonTotalCount = Number(onoLoaded.total_count || onoLoaded.entries.length) || 3657;
      }
    } catch { }
  }
  const html = renderAnnotationAndBlindCalibrationCardHtml({
    annotationReport: state.annotationIndexReport || dataLayer?.getHydratedAnnotationIndexReport?.() || null,
    blindCalibrationRows: Array.isArray(state.blindCalibrationReport)
      ? state.blindCalibrationReport
      : (state.blindCalibrationReport?.rows || dataLayer?.getHydratedBlindCalibrationRows?.() || null),
    diachronicRegister: state.diachronicRegisterPayload || null,
    masterCensus: null,
    editorialProvenance: null,
    onomasticonTotalCount: Number(state.onomasticonTotalCount || state.onomasticonEntries?.length || 0),
    sampleRow,
    activeLang: state.lang,
    activeBook: state.book,
    uiLocale,
    includeMacroChips: false,
  });
  slotEl.innerHTML = html || `<p class="ek-meta">${isEn ? "Calibration indices available when dataset loads." : "Índices I+D disponibles al cargar el corpus completo."}</p>`;
  slotEl.setAttribute?.("data-pro-boveda-hydrated", "true");
  return true;
}
