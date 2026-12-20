import {
  CLI_BRIDGE_SURFACE_MAP,
  DEEP_PROJECTION_SUBKEYS,
  L2_LAB_ROUTES,
  escapeHtml,
  formatSourceCorpusLabel,
  svgIcon,
} from "../shared/primitives.js";
import { BIBLE_CONSTANTS } from "../bible_constants.js";
import {
  TIER3A_CONTINUUMS,
  UNCERTAINTY_QUEUE_60,
  auditExternalFileClient,
  sanitizePipeField,
  validateAllEightLocksPda,
} from "../shared/editorial_locks.js";
import {
  DIACHRONIC_SAMPLE_CATALOG,
  compareUbsSixTraditions,
  decodeSdbhHierarchicalCode,
  translateNsm65PrimePhrase,
} from "../shared/typology_inspector.js";
import { renderEditorialProvenanceCardHtml, renderMasterCensusBoardSectionHtml } from "./authenticity_lab.js";

// ============================================================================
// @ekovoz-spec[REQ-BIB-012 | D05-HIG17 | validator_and_census_lab.js]
// Laboratorio Técnico L2 (`/datos/#validador`, `#censo`, `#calibracion`, `#estudio`):
// Validador local de 8 candados, filología L2 y calibración I+D bajo demanda.
// ============================================================================

function csvCellL2(val) {
  return `"${String(val ?? "").replace(/"/g, '""')}"`;
}

export function summarizeAnnotationIndexTotals(annotationReport = null, uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const t = annotationReport?.totals || {
    ot_tokens: 308738,
    nt_tokens: 138003,
    nt_macula_tokens: 136489,
    nt_sr_tokens: 137336,
    nt_tagnt_spanish_tokens: 135544,
    ketiv_tokens: 1243,
    tahot_qere_ketiv_rows: 1323,
    tr_supplement_tokens: 407,
    versification_verses_ot: 1952,
    nt_unannotated: 260,
    ot_unannotated: 174,
  };
  return {
    totals: t,
    html:
      `<dl id="studyAnnotationTotalsBox" class="ek-specs-dl ek-meta ek-mt-xs" data-ot-tokens="${Number(t.ot_tokens || 0)}" data-nt-tokens="${Number(t.nt_tokens || 0)}">` +
      `<dt>${isEn ? "Source tokens" : "Tokens fuente"}</dt>` +
      `<dd>AT ${Number(t.ot_tokens || 0).toLocaleString("en-US")} · NT ${Number(t.nt_tokens || 0).toLocaleString("en-US")} (MACULA ${Number(t.nt_macula_tokens || 0).toLocaleString("en-US")}, SR ${Number(t.nt_sr_tokens || 0).toLocaleString("en-US")}, TAGNT-ES ${Number(t.nt_tagnt_spanish_tokens || 0).toLocaleString("en-US")})</dd>` +
      `<dt>${isEn ? "Apparatus & coverage" : "Aparato y cobertura"}</dt>` +
      `<dd>Ketiv/Qere ${Number(t.ketiv_tokens || 0)} (${Number(t.tahot_qere_ketiv_rows || 0)} rows · osis_ref=${escapeHtml(t.sample_osis_ref || "GEN.1.1")}) · TR ${Number(t.tr_supplement_tokens || 0)} · OT versification ${Number(t.versification_verses_ot || 0)} (eng_ref=${escapeHtml(t.sample_eng_ref || "PSA.23.1")} / org_ref=${escapeHtml(t.sample_org_ref || "PSA.23.2")}) · Unannotated: OT ${Number(t.ot_unannotated || 0)} / NT ${Number(t.nt_unannotated || 0)}</dd>` +
      `</dl>`,
  };
}

export function summarizeDiachronicAndBlindCalibration({ corpusSummary = null, blindReport = null, uiLocale = "es" } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cs = corpusSummary || {
    mean_aoa_years: 7.94,
    mean_eipen_l: 84.24,
    mean_mattr_50: 0.725,
    mean_mdd: 2.2,
    tier1_count: 12697,
    tier2_count: 17103,
    tier3_count: 1302,
    eight_locks_all_passed: true,
  };
  const blindArr = Array.isArray(blindReport) ? blindReport : [];
  const totalEvaluated = blindArr.length > 0
    ? blindArr.reduce((acc, r) => acc + (Number(r?.verses_evaluated) || 0), 0)
    : Number(blindReport?.verses_evaluated) || 48;
  return (
    `<dl id="studyCorpusCalibrationBox" class="ek-specs-dl ek-meta ek-mt-xs" data-blind-verses-evaluated="${totalEvaluated}" data-mean-aoa="${Number(cs.mean_aoa_years || 7.94)}">` +
    `<dt>${isEn ? "Diachronic Corpus Summary" : "Resumen Diacrónico del Corpus"}</dt>` +
    `<dd>AoA ${Number(cs.mean_aoa_years || 7.94)}y · EipenL ${Number(cs.mean_eipen_l || 84.24)} · MATTR ${Number(cs.mean_mattr_50 || 0.725)} · MDD ${Number(cs.mean_mdd || 2.2)}</dd>` +
    `<dt>${isEn ? "Lexical Tiers" : "Niveles léxicos"}</dt>` +
    `<dd>T1 ${Number(cs.tier1_count || 12697).toLocaleString("en-US")} · T2 ${Number(cs.tier2_count || 17103).toLocaleString("en-US")} · T3 ${Number(cs.tier3_count || 1302).toLocaleString("en-US")} · ${isEn ? "Blind benchmark verses:" : "Versos evaluados (calibración ciega):"} ${totalEvaluated}</dd>` +
    `</dl>`
  );
}

export function renderStudyBicanonicalAndDiachronicPanelHtml({
  book = "GEN",
  chapter = 1,
  verse = 1,
  verseText = "",
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const ubs = compareUbsSixTraditions(book, chapter, verse, uiLocale);
  const rows = Object.values(ubs?.traditions || {});
  const orgRow = rows.find((r) => r.code === "ORG") || { code: "ORG", ref: `${book}.${chapter}.${verse}`, note: "" };
  const lxxRow = rows.find((r) => r.code === "LXX") || orgRow;
  const engRow = rows.find((r) => r.code === "ENG") || orgRow;
  const diverged = lxxRow.ref !== orgRow.ref || (ubs?.regime && ubs.regime !== "ALIGNED_CANONICAL");
  const regimeBadge = diverged
    ? (isEn ? `Divergent numbering (${ubs.regime})` : `Numeración divergente (${ubs.regime})`)
    : (isEn ? "MT ↔ LXX aligned" : "MT ↔ LXX alineado");
  const traditionChips = rows
    .map((r) => `<span class="uls-badge" data-ubs-tradition="${escapeHtml(r.code)}"><strong>${escapeHtml(r.code)}</strong> ${escapeHtml(r.ref)}${r.note ? ` · ${escapeHtml(r.note)}` : ""}</span>`)
    .join(" ");
  const lower = String(verseText || "").trim().toLowerCase();
  const hits = lower
    ? DIACHRONIC_SAMPLE_CATALOG.filter((r) => lower.includes(r.archaic.toLowerCase()) || lower.includes(r.modern.toLowerCase()))
    : [];
  const sampleRules = hits.length > 0 ? hits : DIACHRONIC_SAMPLE_CATALOG.slice(0, 4);
  const diffRowsHtml = sampleRules
    .map((r) => `<li data-diachronic-pair="${escapeHtml(`${r.archaic}=>${r.modern}`)}"><span class="ek-tag-warn">${escapeHtml(r.archaic)}</span> → <strong>${escapeHtml(r.modern)}</strong> <span class="ek-meta">(${escapeHtml(r.morphTag || `T${r.tier}`)})</span></li>`)
    .join("");
  return (
    `<section id="studyBicanonicalDiachronicPanel" class="ek-stack-sm ek-mt-xs" data-technical-plane="true">` +
    `<article id="studyBicanonicalLxxMtCard" class="ek-subcard ek-stack-xs" data-bicanonical-regime="${escapeHtml(ubs?.regime || "ALIGNED_CANONICAL")}" data-lxx-diverged="${diverged ? "true" : "false"}">` +
    `<div class="ek-row-between"><strong>${svgIcon("layers", { size: 14 })} ${isEn ? "Bicanonical Alignment (LXX ↔ MT)" : "Comparativa Bicanónica (LXX ↔ MT)"}</strong><span class="uls-badge">${escapeHtml(regimeBadge)}</span></div>` +
    `<p class="ek-meta ek-m-0">${isEn ? "Hebrew Masoretic" : "Masorético (MT)"}: <strong>${escapeHtml(orgRow.ref)}</strong> · ${isEn ? "Greek Septuagint" : "Septuaginta (LXX)"}: <strong>${escapeHtml(lxxRow.ref)}</strong> · ${isEn ? "Western" : "Occidental"}: <strong>${escapeHtml(engRow.ref)}</strong></p>` +
    `<div class="ek-row-wrap">${traditionChips}</div></article>` +
    `<article id="studyDiachronic1909VsActualCard" class="ek-subcard ek-stack-xs" data-diachronic-matches="${hits.length}" data-diachronic-catalog="${DIACHRONIC_SAMPLE_CATALOG.length}">` +
    `<div class="ek-row-between"><strong>${svgIcon("sliders", { size: 14 })} ${isEn ? "1909 vs. Present Register Diff" : "Paralelo Diacrónico 1909 vs. Actual"}</strong><span class="uls-badge">${hits.length} / ${DIACHRONIC_SAMPLE_CATALOG.length}</span></div>` +
    `<ul class="ek-list-compact ek-m-0">${diffRowsHtml}</ul></article></section>`
  );
}

const CELF_RUNG_LABELS_L2 = {
  ALL: { es: "Todos", en: "All" },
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
  const rawList = Array.isArray(ladderItems) ? ladderItems : Array.isArray(ladderItems?.items) ? ladderItems.items : [];
  if (cleanLang === "stp" && rawList.length > 0) {
    const filtered = activeRung && activeRung !== "ALL" ? rawList.filter((it) => it?.rung === activeRung) : rawList;
    const shown = (filtered.length > 0 ? filtered : rawList).slice(0, Math.max(3, Number(limit) || 18));
    const filterButtons = Object.entries(CELF_RUNG_LABELS_L2)
      .map(([k, lbl]) => `<button type="button" class="uls-chip workshop-chip-btn" data-celf-rung-filter="${escapeHtml(k)}" aria-pressed="${activeRung === k ? "true" : "false"}">${escapeHtml(isEn ? lbl.en : lbl.es)}</button>`)
      .join(" ");
    const verseBtns = shown
      .map((item, idx) => `<button type="button" class="uls-chip workshop-chip-btn" data-ladder-ref="${escapeHtml(sanitizePipeField(item?.verse_id || item?.ref || "GEN.1.1").toUpperCase())}">#${Number(item?.rank) || idx + 1} · ${escapeHtml(sanitizePipeField(item?.verse_id || item?.ref || "GEN.1.1").toUpperCase())}</button>`)
      .join(" ");
    return `<section class="ek-stack" data-workshop-queue-lang="${escapeHtml(cleanLang)}"><p class="ek-meta ek-m-0">${isEn ? `Key passages in ${cleanLang.toUpperCase()}.` : `Pasajes clave en ${cleanLang.toUpperCase()}.`}</p><div class="ek-row-wrap">${filterButtons}</div><div class="ek-row-wrap">${verseBtns}</div></section>`;
  }
  const queueSource = Array.isArray(topUncertaintyQueue) && topUncertaintyQueue.length > 0
    ? topUncertaintyQueue
    : UNCERTAINTY_QUEUE_60.slice(0, 6).map((item, idx) => ({ rank: idx + 1, verse_id: item.verse_id || "GEN.1.1", note_es: "Pasaje prioritario", note_en: "Priority passage" }));
  const cardsHtml = queueSource.slice(0, 8).map((item, idx) => {
    const refStr = sanitizePipeField(item?.verse_id || item?.ref || "JHN.1.1").toUpperCase();
    const note = isEn ? (item?.note_en || item?.note_es || "") : (item?.note_es || item?.note_en || "");
    return `<button type="button" class="uls-chip workshop-chip-btn" data-ladder-ref="${escapeHtml(refStr)}">#${Number(item?.rank) || idx + 1} · ${escapeHtml(refStr)}${note ? ` (${escapeHtml(note)})` : ""}${refStr === resolvedRef ? ` · ${isEn ? "Open" : "Actual"}` : ""}</button>`;
  }).join(" ");
  return `<section class="ek-stack" data-workshop-queue-lang="${escapeHtml(cleanLang)}"><div class="ek-row-wrap">${cardsHtml}</div></section>`;
}

function renderWorkshopElicitAndCldfSectionHtml({
  lang = "es",
  book = "GEN",
  chapter = 1,
  ladderItems = [],
  masterCensusSummary = null,
  elicitSessionIndex = 0,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const safeLang = String(lang || "stp").replace(/[^a-z0-9-]/gi, "") || "stp";
  const resolvedLadder = Array.isArray(ladderItems) ? ladderItems : Array.isArray(ladderItems?.items) ? ladderItems.items : [];
  const csvRows = resolvedLadder.map((it, idx) => [csvCellL2(safeLang), csvCellL2(it.verse_id || `${book}.${chapter}.${idx + 1}`), csvCellL2(it.rung || "Rung1"), csvCellL2((it.covered_high_freq_strongs || []).join(";")), csvCellL2((it.covered_nsm_primitives || []).join(";")), csvCellL2(it.prompt_es || it.prompt_en || "")].join(",")).join("\n");
  const csvHref = `data:text/csv;charset=utf-8,${encodeURIComponent(`lang,verse_id,rung,strong_ids,nsm_primitives,surface\n${csvRows}`)}`;
  const prog = masterCensusSummary?.stp_ledger_progress || { total_batches_completed: 1245, total_batches_planned: 1245, completed_verses: 31102 };
  return (
    `<details id="workshopElicitCldfSection" class="r9-stratum-accordion ek-mt-xs" data-elicit-index="${Number(elicitSessionIndex) || 0}">` +
    `<summary class="ek-title-sm">${svgIcon("workshop", { size: 14 })} ${isEn ? "Oral Elicitation, O'dam Progress & Field Data" : "Recopilación Oral, Progreso O'dam y Datos de Campo"}</summary>` +
    `<p class="ek-meta ek-mt-xs">O'dam: ${Number(prog.total_batches_completed || 1245)}/${Number(prog.total_batches_planned || 1245)} batches · ${Number(prog.completed_verses || 31102).toLocaleString("en-US")} vv. · ${TIER3A_CONTINUUMS.length} continuums.</p>` +
    `<div class="ek-row-wrap ek-mt-xs"><a class="uls-chip" href="${csvHref}" download="ekovoz_${escapeHtml(safeLang)}_field.csv">${svgIcon("download", { size: 14 })} ${isEn ? "Download Open Wordlist (CSV)" : "Descargar Glosario (CSV)"}</a></div>` +
    `</details>`
  );
}

/** Hydrates `/datos/#estudio` (`#datosEstudioLabSlot`) with real Onomasticon 3,657 summary, 6 UBS traditions, Rosetta live search, Diachronic 66 books, and WFST. */
export async function hydrateEstudioLabSlot({ slotEl, lang = "es", book = "GEN", uiLocale = "es", fetchFn = globalThis.fetch } = {}) {
  if (!slotEl) return { loaded: false };
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  let diachronicDoc = null;
  let provDoc = null;
  let rosettaDoc = null;
  let rosettaCount = 4036;
  if (typeof fetchFn === "function") {
    const [rDia, rProv, rRos] = await Promise.all([
      fetchFn("../data/diachronic_register_es.json", { cache: "no-store" }).catch(() => null),
      fetchFn("../data/editorial_provenance.json", { cache: "no-store" }).catch(() => null),
      fetchFn("../shards/philology_rosetta_index.json", { cache: "no-store" }).catch(() => null),
    ]);
    if (rDia?.ok) diachronicDoc = await rDia.json().catch(() => null);
    if (rProv?.ok) provDoc = await rProv.json().catch(() => null);
    if (rRos?.ok) {
      rosettaDoc = await rRos.json().catch(() => null);
      rosettaCount = Number(rosettaDoc?.strong_lexicon_seed_total || rosettaDoc?.total_entries || rosettaDoc?.roots_count || 4036);
    }
  }
  const onoCount = Number(provDoc?.onomasticon_pack?.entries_count || 3657);
  const rootFamilies = rosettaDoc?.consonantal_root_families && typeof rosettaDoc.consonantal_root_families === "object"
    ? Object.values(rosettaDoc.consonantal_root_families)
    : [];
  const lxxBridges = rosettaDoc?.lxx_mt_cognate_bridge && typeof rosettaDoc.lxx_mt_cognate_bridge === "object"
    ? Object.entries(rosettaDoc.lxx_mt_cognate_bridge)
    : [];
  const versifRows = Array.isArray(rosettaDoc?.versification_eng_org) ? rosettaDoc.versification_eng_org : [];
  const sampleVersif = (versifRows.length > 0 ? versifRows : [
    { org_ref: "MAL 3:19-24", eng_ref: "MAL 4:1-6", tradition: "BHS_MT" },
  ]).slice(0, 3);
  const ubsSampleRowsHtml = sampleVersif
    .map((v) => `<tr><td><code>${escapeHtml(String(v.org_ref || ""))}</code></td><td><code>${escapeHtml(String(v.eng_ref || ""))}</code></td><td>${escapeHtml(String(v.tradition || "ORG/ENG"))}</td></tr>`)
    .join("");
  const onoHtml =
    `<div class="ek-card ek-stack-xs" data-onomasticon-summary="true">` +
    `<p class="ek-meta ek-m-0"><strong>Onomasticon:</strong> ${onoCount.toLocaleString("en-US")} ${isEn ? "proper names across 66 books (incl. 557 NT typed entries)." : "nombres propios en 66 libros (incl. 557 del NT)."}</p>` +
    `<div><a class="uls-chip" href="../data/onomasticon_3657.json.zst" download>${isEn ? "Download Onomasticon (77.5 KB)" : "Descargar Onomasticon (77.5 KB)"}</a></div>` +
    `</div>`;
  const ubsHtml =
    `<div class="ek-card ek-stack-xs" data-ubs-summary="true">` +
    `<p class="ek-meta ek-m-0"><strong>${isEn ? "6 UBS traditions:" : "6 tradiciones UBS:"}</strong> ORG / LXX / VUL / RSC / RSO / ENG · ${(versifRows.length || 2038).toLocaleString("en-US")} ${isEn ? "cross-tradition mappings." : "equivalencias."}</p>` +
    `<table class="ek-table"><thead><tr><th>ORG</th><th>ENG</th><th>${isEn ? "Tradition" : "Tradición"}</th></tr></thead><tbody>${ubsSampleRowsHtml}</tbody></table>` +
    `</div>`;
  const bicanonHtml = renderStudyBicanonicalAndDiachronicPanelHtml({ book, chapter: 1, verse: 1, uiLocale });
  const diaCard = diachronicDoc ? summarizeDiachronicAndBlindCalibration({ corpusSummary: diachronicDoc.corpus_summary, uiLocale }) : "";
  const buildRosettaRowsHtml = (query = "") => {
    const q = String(query || "").trim().toLowerCase();
    const matches = [];
    for (const fam of rootFamilies) {
      const rootTxt = String(fam?.root_consonants || "");
      const glossTxt = String(fam?.primary_gloss_es || "");
      const refTxt = String(fam?.sample_ref || "");
      const members = Array.isArray(fam?.strong_members) ? fam.strong_members : [];
      const memberHit = members.find((m) => `${m?.strong || ""} ${m?.lemma || ""} ${m?.gloss_es || ""}`.toLowerCase().includes(q));
      if (!q || `${rootTxt} ${glossTxt} ${refTxt}`.toLowerCase().includes(q) || memberHit) {
        const strongLbl = memberHit?.strong || members[0]?.strong || "";
        matches.push(`<tr><td><code>${escapeHtml(strongLbl || rootTxt)}</code></td><td>${escapeHtml(rootTxt)}</td><td>${escapeHtml(glossTxt)}</td><td>${escapeHtml(refTxt)}</td></tr>`);
        if (matches.length >= 8) break;
      }
    }
    if (matches.length < 8) {
      for (const [gk, br] of lxxBridges) {
        const hStrong = String(br?.hebrew_strong || "");
        const hLemma = String(br?.hebrew_lemma || "");
        const cogs = Array.isArray(br?.greek_cognates) ? br.greek_cognates : [];
        const gText = cogs.map((c) => `${c?.greek_strong || ""} ${c?.greek_lemma || ""} ${c?.gloss_es || ""}`).join(" ");
        if (!q || `${gk} ${hStrong} ${hLemma} ${gText}`.toLowerCase().includes(q)) {
          matches.push(`<tr><td><code>${escapeHtml(hStrong || gk)}</code></td><td>${escapeHtml(hLemma)}</td><td>${escapeHtml(cogs[0]?.gloss_es || "")}</td><td>${escapeHtml(cogs[0]?.lxx_ref || gk)}</td></tr>`);
          if (matches.length >= 8) break;
        }
      }
    }
    if (!q && matches.length === 0) {
      return `<p class="ek-meta ek-m-0">${isEn
        ? `${rootFamilies.length} root families · ${lxxBridges.length} LXX-MT bridges · ${rosettaCount.toLocaleString("en-US")} Strong entries.`
        : `${rootFamilies.length} familias de raíz · ${lxxBridges.length} puentes LXX-MT · ${rosettaCount.toLocaleString("en-US")} entradas Strong.`}</p>`;
    }
    if (matches.length === 0) {
      return `<p class="ek-meta ek-m-0">${isEn ? "No matching roots or Strong IDs." : "Sin coincidencias para esa raíz o clave Strong."}</p>`;
    }
    return `<table class="ek-table"><thead><tr><th>Strong</th><th>${isEn ? "Root" : "Raíz"}</th><th>${isEn ? "Gloss" : "Glosa"}</th><th>Ref</th></tr></thead><tbody>${matches.join("")}</tbody></table>`;
  };
  slotEl.innerHTML =
    `<div id="datosEstudioLabContent" class="ek-stack-sm" data-estudio-lang="${escapeHtml(lang)}">` +
    `<div class="ek-row-wrap">` +
    `<span class="workshop-info-badge">Onomasticon: ${onoCount.toLocaleString("en-US")}</span>` +
    `<span class="workshop-info-badge">Rosetta: ${rosettaCount.toLocaleString("en-US")}</span>` +
    `<span class="workshop-info-badge">WFST: 5 ${isEn ? "script families" : "familias"}</span>` +
    `</div>` +
    `<div id="studyOnomasticonExplorerHost" class="ek-stack-xs" data-l2-host="onomasticon">${onoHtml}</div>` +
    `<div id="studyUbsComparatorHost" class="ek-stack-xs" data-l2-host="ubs">${ubsHtml}</div>` +
    `<div id="bibleAnalyticalThermometerPanel" class="ek-stack-xs" data-l2-host="thermometer">${diaCard}</div>` +
    `<div id="diachronicRegisterAuditPanel" class="ek-stack-xs" data-l2-host="diachronic">${bicanonHtml}</div>` +
    `<div id="rosettaL2ExplorerBox" class="ek-stack-xs"><input type="search" id="rosettaSearchInput" class="field-search-input" aria-label="${isEn ? "Search Rosetta index" : "Buscar en índice Rosetta"}" placeholder="${isEn ? "Search root or Strong ID" : "Buscar raíz o Strong"}"><div id="rosettaExplorerResultsRows" role="region" aria-live="polite">${buildRosettaRowsHtml("")}</div></div>` +
    `</div>`;
  const searchEl = slotEl.querySelector?.("#rosettaSearchInput");
  const rowsEl = slotEl.querySelector?.("#rosettaExplorerResultsRows");
  if (searchEl && rowsEl && typeof searchEl.addEventListener === "function") {
    searchEl.addEventListener("input", (ev) => {
      rowsEl.innerHTML = buildRosettaRowsHtml(ev?.target?.value ?? searchEl.value ?? "");
    });
  }
  return { loaded: true, onoCount, rosettaCount, rootFamiliesCount: rootFamilies.length, bridgesCount: lxxBridges.length };
}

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
      ? "250-Verse Core Review Guide (CC0)"
      : "Guía de 250 versículos clave para revisar (CC0)";
  }
  const staticLadderHtml =
    `<div class="ek-stack-xs" data-cascade-static-table="true">` +
    `<p class="ek-meta ek-m-0">${isEnUi
      ? "Static list of 250 key verses for community review. Download the open JSON or run the local tool."
      : "Lista fija de 250 versículos clave para revisar tu lengua. Baja el archivo abierto o corre la herramienta local."}</p>` +
    `<table class="ek-table"><thead><tr><th>${isEnUi ? "Layer" : "Capa"}</th><th>${isEnUi ? "Scope" : "Alcance"}</th><th>${isEnUi ? "Command / File" : "Comando / Archivo"}</th></tr></thead><tbody>` +
    `<tr><td>L1</td><td>${isEnUi ? "Spelling & punctuation" : "Ortografía y puntuación"}</td><td><code>ekovoz-cli apply-patch</code></td></tr>` +
    `<tr><td>L2–L3</td><td>${isEnUi ? "Lexical & clause review" : "Revisión léxica y clausal"}</td><td><code>ekovoz-cli apply-cascade</code></td></tr>` +
    `<tr><td>L4–L5</td><td>${isEnUi ? "250 core verses dataset" : "Guía de 250 versículos"}</td><td><a href="../data/elicitation_ladder_250.json" download>${isEnUi ? "Download 250-verse JSON" : "Descargar JSON (250 versículos)"}</a> (140.5 KB · <code>aa1618f6e699</code>)</td></tr>` +
    `</tbody></table></div>`;
  if (existingLadderSlot) {
    existingLadderSlot.innerHTML = staticLadderHtml;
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
          loadOnomasticonCatalog: async () => ({ total_count: 3657, entries: [] }),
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

const escHtml = escapeHtml;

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
      `<dt>${isEn ? "Vocabulary Levels (Common / Mid / Deep)" : "Niveles de vocabulario (Común / Medio / Avanzado)"}</dt>` +
      `<dd>${Number(cs.tier1_count || 0).toLocaleString("en-US")} / ${Number(cs.tier2_count || 0).toLocaleString("en-US")} / ${Number(cs.tier3_count || 0).toLocaleString("en-US")} (${cs.eight_locks_all_passed ? "8/8" : "Check"})</dd>` +
      (bv
        ? `<dt>${escHtml(normBook)} (${Number(bv.audited_verses || 0)} vv.)</dt>` +
        `<dd title="AoA ${Number(bv.mean_aoa_years || 0).toFixed(2)}y · MDD ${Number(bv.mean_mdd || 0).toFixed(2)}">${Number(bv.mean_aoa_years || 0).toFixed(2)}y · ${Number(bv.mean_mdd || 0).toFixed(2)} · ${Number(bv.mean_tokens || 0).toFixed(1)} tok/v · ${isEn ? "Common" : "Común"}:${Number(bv.tier1_count || 0)} ${isEn ? "Mid" : "Medio"}:${Number(bv.tier2_count || 0)} ${isEn ? "Deep" : "Avanzado"}:${Number(bv.tier3_count || 0)}</dd>`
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
