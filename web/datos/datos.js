// ============================================================================
// web/datos/datos.js — Portal Dedicado de Datos Abiertos, Censo 7,164 y Validador USFM/DOCX
// Decisión D7-WSH1 · SLICE-EKO-HIG16B-08 (Bilingüe ES/EN, 32 paquetes de taller Zstd, Berna 15.3)
// ============================================================================

import {
  SEED_FULL_BIBLES_COUNT,
  SEED_NEW_TESTAMENTS_COUNT,
  SEED_ORIGINAL_T0_COUNT,
  SEED_PACKS_FALLBACK_COUNT,
  SEED_PORTIONS_COUNT,
  formatEditionBreakdownLabel,
} from "../mostrador/catalog_counts_ssot.js";
import { formatIsoLangPillBadge } from "../mostrador/human_labels.js";
import { svgIcon } from "../mostrador/svg_icons.js";
import { CLI_BRIDGE_SURFACE_MAP, L2_LAB_ROUTES } from "../mostrador/lab_and_cli_contract.js";
import { mountCensusGeoExplorer } from "./census_geo_explorer.js";
import {
  MASTER_CENSUS_SUMMARY,
  TALLER_CC0_ARTIFACTS,
  TIER3A_CONTINUUMS,
} from "../mostrador/mejorar_locks_pda.js";

function esc(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

const MATERIALIZED_TALLER_LANGS = new Set(["es", "en", "stp", "he", "grc"]);
export const TALLER_PACK_ZST_32_LANGS = Object.freeze([
  "adn", "ahr", "alw", "amo", "asj", "bdv", "bfz", "bgc",
  "bwo", "cug", "dhn", "dso", "ekk", "ena", "fin", "hau",
  "hrv", "hun", "jid", "kan", "mni", "ndg", "nob", "pol",
  "pon", "quc", "reg", "sbk", "slk", "stp", "wbi", "yao",
]);

function detectDatosUiLocale() {
  try {
    const q = new URLSearchParams(globalThis.location?.search || "");
    const raw = q.get("ui") || globalThis.localStorage?.getItem("ekovoz_ui_locale") || globalThis.document?.documentElement?.lang || "es";
    return String(raw).toLowerCase().startsWith("en") ? "en" : "es";
  } catch {
    return "es";
  }
}

export function buildDatosTargetHref(rawHref = "../", uiLocale = "es", langCode = "", workCode = "") {
  const cleanUi = String(uiLocale || "es").toLowerCase().startsWith("en") ? "en" : "es";
  const [basePart, hashPart = ""] = String(rawHref || "../").split("#");
  const [pathPart, queryPart = ""] = basePart.split("?");
  const params = new URLSearchParams(queryPart);
  params.set("ui", cleanUi);
  const cleanLang = String(langCode || "").trim().toLowerCase();
  if (cleanLang && !params.has("lang")) params.set("lang", cleanLang);
  const cleanWork = String(workCode || "").trim().toLowerCase();
  if (cleanWork && !params.has("work")) params.set("work", cleanWork);
  const qs = params.toString();
  return `${pathPart || "../"}${qs ? `?${qs}` : ""}${hashPart ? `#${hashPart}` : ""}`;
}

export function resolveDatosContextFromSearch(search = "", uiLocale = "es") {
  const q = new URLSearchParams(String(search || "").replace(/^\?/, ""));
  const lang = String(q.get("lang") || "").trim().toLowerCase();
  const work = String(q.get("work") || "").trim().toLowerCase();
  const territory = String(q.get("territory") || q.get("country") || "").trim().toUpperCase();
  const backHref = buildDatosTargetHref("../", uiLocale, lang, work);
  return { lang, work, territory, backHref };
}

let activeDatosUiLocale = detectDatosUiLocale();

function buildArtifactDownloadSpec(langCode, art) {
  const cleanLang = String(langCode || "es").replace(/[^a-zA-Z0-9-]/g, "").toLowerCase() || "es";
  if (MATERIALIZED_TALLER_LANGS.has(cleanLang)) {
    return {
      href: `../obras/biblia/taller/${cleanLang}/${art.file}`,
      downloadName: art.file,
    };
  }
  const body = `# Ekovoz CC0 Field Resource (${cleanLang})\n# Artifact: ${art.file}\n`;
  return {
    href: `data:text/plain;charset=utf-8,${encodeURIComponent(body)}`,
    downloadName: `${cleanLang}_${art.file}`,
  };
}

export function renderCensusCard(censusData, uiLocale = activeDatosUiLocale) {
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  const census = censusData || MASTER_CENSUS_SUMMARY || {};
  const totalLangs = Number(census.total_living_languages ?? census.total_world_languages) || 7164;
  const totalSubclades = Number(census.total_phylogenetic_subclades ?? census.glottolog_subclades_total) || 380;
  const regions = Array.isArray(census.macro_regions_12)
    ? census.macro_regions_12
    : Array.isArray(census.regions)
      ? census.regions
      : [];
  const rawTiers = Array.isArray(census.tier_completeness?.tiers)
    ? census.tier_completeness.tiers
    : Array.isArray(census.tiers)
      ? census.tiers
      : [];
  const tierMap = new Map(rawTiers.map((t) => [String(t.tier || `T${t.tier_num}`), Number(t.active_count || 0)]));
  const tiers = rawTiers.length > 0
    ? (isEn
      ? [
        { label: "Level 0 · Original Sources (Hebrew & Greek)", count: tierMap.get("T0") ?? 2 },
        { label: "Level 1 · Complete Human Bible (66/66)", count: tierMap.get("T1") ?? 0 },
        { label: "Level 2 · Complete NT (27 books)", count: tierMap.get("T2") ?? 0 },
        { label: "Level 3 · Verified Portions", count: tierMap.get("T3") ?? 0 },
        { label: "Level 4 · Community Workshop Ready", count: tierMap.get("T4") ?? 0 },
      ]
      : [
        { label: "Nivel 0 · Fuentes originales (hebreo y griego)", count: tierMap.get("T0") ?? 2 },
        { label: "Nivel 1 · Biblia Humana Completa (66/66)", count: tierMap.get("T1") ?? 0 },
        { label: "Nivel 2 · Nuevo Testamento Completo (27)", count: tierMap.get("T2") ?? 0 },
        { label: "Nivel 3 · Porciones Verificadas", count: tierMap.get("T3") ?? 0 },
        { label: "Nivel 4 · Lista para taller comunitario", count: tierMap.get("T4") ?? 0 },
      ])
    : [
      {
        label: isEn
          ? "Catalog status · Syncing live Tier counts from master_census_summary.json"
          : "Estado del catálogo · Sincroniza conteos vivos desde master_census_summary.json",
        count: totalLangs,
      },
    ];

  const tiersSummaryText = tiers
    .map((t) => `${t.label}: ${Number(t.count).toLocaleString("en-US")}`)
    .join(" · ");
  const tierTableRows = tiers
    .map((t) => `<tr><td>${esc(t.label)}</td><td><strong>${Number(t.count).toLocaleString("en-US")}</strong></td></tr>`)
    .join("");
  const regionTableRows = regions
    .slice(0, 12)
    .map((r, idx) => {
      const id = r.id || `R${String(r.macro_region_id ?? idx + 1).padStart(2, "0")}`;
      const name = isEn ? (r.region_name_en || r.region_name_es || r.name || id) : (r.region_name_es || r.name || id);
      const langs = Number(r.total_languages ?? r.languages ?? 0);
      return `<tr><td><code>${esc(id)}</code></td><td>${esc(name)}</td><td>${langs}</td></tr>`;
    })
    .join("");

  const t0 = Number(tierMap.get("T0") ?? SEED_ORIGINAL_T0_COUNT);
  const t1 = Number(tierMap.get("T1") ?? SEED_FULL_BIBLES_COUNT);
  const t2 = Number(tierMap.get("T2") ?? SEED_NEW_TESTAMENTS_COUNT);
  const t3 = Number(tierMap.get("T3") ?? SEED_PORTIONS_COUNT);
  const editionBreakdown = formatEditionBreakdownLabel(
    {
      completeBibles: t1,
      newTestaments: t2,
      portions: t3,
      totalPacks: t0 + t1 + t2 + t3 || SEED_PACKS_FALLBACK_COUNT,
    },
    uiLocale,
  );
  const title = isEn
    ? `${svgIcon("data", { size: 15 })} Universal Master Census (${totalLangs.toLocaleString("en-US")} Languages · 12 Regions) — ${editionBreakdown}`
    : `${svgIcon("data", { size: 15 })} Relación Maestra Universal (${totalLangs.toLocaleString("en-US")} Lenguas · 12 Regiones) — ${editionBreakdown}`;
  const cladesLabel = isEn ? `${totalSubclades} linguistic branches` : `${totalSubclades} ramas lingüísticas`;
  const breakdownSummary = isEn
    ? `View breakdown by readiness level (${tiers.length}) & 12 regions`
    : `Ver desglose por nivel (${tiers.length}) y 12 regiones`;

  return (
    `<div class="ek-row-between"><strong>${title}</strong>` +
    `<span class="ek-meta">${cladesLabel}</span></div>` +
    `<p class="ek-meta ek-m-0">${esc(tiersSummaryText)}</p>` +
    `<details id="datosCensusBreakdownDetails" class="r9-stratum-accordion">` +
    `<summary class="ek-meta">${breakdownSummary}</summary>` +
    `<table class="ek-table ek-mt-xs"><tbody>${tierTableRows}${regionTableRows ? `</tbody><thead><tr><th>ID</th><th>${isEn ? "Region" : "Región"}</th><th>${isEn ? "Langs" : "Lenguas"}</th></tr></thead><tbody>${regionTableRows}` : ""}</tbody></table>` +
    `</details>`
  );
}

function renderCc0Links(langCode, uiLocale = activeDatosUiLocale) {
  const host = document.getElementById("datosCc0LinksList");
  if (!host) return;
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  const cleanLang = String(langCode || "es").replace(/[^a-zA-Z0-9-]/g, "").toLowerCase() || "es";
  const baseLinks = TALLER_CC0_ARTIFACTS.map((art) => {
    const spec = buildArtifactDownloadSpec(cleanLang, art);
    return `<a class="uls-chip workshop-chip-btn" href="${esc(spec.href)}" download="${esc(spec.downloadName)}">${esc(art.label)}</a>`;
  });
  if (TALLER_PACK_ZST_32_LANGS.includes(cleanLang)) {
    baseLinks.unshift(
      `<a class="uls-chip workshop-chip-btn" href="../packs/taller/${esc(cleanLang)}.json.zst" download="${esc(cleanLang)}.json.zst">${svgIcon("download", { size: 14 })} ${isEn ? `Workshop pack (${cleanLang.toUpperCase()})` : `Paquete de taller (${cleanLang.toUpperCase()})`}</a>`,
    );
  }
  host.innerHTML = baseLinks.join(" ");
}

function renderRelatedLanguages(uiLocale = activeDatosUiLocale) {
  const host = document.getElementById("datosRelatedLangsHost");
  if (!host) return;
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  const rows = TIER3A_CONTINUUMS.map(
    (p) =>
      `<li>${formatIsoLangPillBadge(p.donor_lang, `→ ${p.target_lang}`)} · ${esc(p.sample_projected_cognates)}</li>`,
  ).join("");
  host.innerHTML = `<strong class="ek-title-sm">${svgIcon("compass", { size: 14 })} ${isEn ? "Related languages & shared vocabulary" : "Lenguas cercanas y vocabulario compartido"}</strong><ul class="ek-list-compact">${rows}</ul>`;
}

function applyDatosPortalLocaleChrome(uiLocale) {
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  document.documentElement.lang = isEn ? "en" : "es";
  const mapText = {
    datosTitle: isEn ? "Open Data & Linguistic Research (CC0)" : "Datos Abiertos e Investigación Lingüística (CC0)",
    datosSubtitle: isEn ? "Public-domain field resources for linguists, translators, and researchers." : "Recursos de campo libres para lingüistas, traductores e investigadores.",
    datosUiToggleBtn: isEn ? "Español" : "English",
    datosBackLink: isEn ? "← Back to reader" : "← Volver al lector",
    datosCc0Title: isEn
      ? "Open translation artifacts (CC0-1.0) · Field workshop packs (SSOT)"
      : "Artefactos abiertos de traducción (CC0-1.0) · Paquetes con perfil tipográfico de campo",
    datosLangInputLabel: isEn ? "ISO 639 code:" : "Idioma ISO 639:",
    datosTallerSelectLabel: isEn ? "Field workshop packs (compressed profiles):" : "Perfiles tipográficos de taller:",
    datosValidatorTitle: isEn ? "Local draft validator (.usfm / .txt / .docx · 8 checks)" : "Validador local de borradores (.usfm / .txt / .docx · 8 controles)",
    datosValidatorDesc: isEn ? "Run all 8 editorial integrity checks locally in your browser with zero uploads." : "Ejecuta los 8 controles editoriales localmente en tu navegador sin subir archivos a internet.",
    btnRunDatosAudit: isEn ? "Check 8 editorial gates" : "Verificar 8 controles",
    datosProBovedaTitle: isEn ? "Pro Vault · Linguistic Calibration & Annotation Matrix" : "Bóveda Pro · Calibración Lingüística y Matriz de Anotación",
    datosProBovedaDesc: isEn ? "Full R&D metrics (textual fidelity, residual classes, SHA-256 hashes & cross-language benchmark)." : "Métricas I+D completas (fidelidad textual, clases residuales, hashes SHA-256 y calibración comparativa).",
    datosBerneTitle: isEn ? "Authenticity & Authorship Commitment" : "Verificación de Autenticidad y Autoría",
  };
  for (const [id, text] of Object.entries(mapText)) {
    const el = document.getElementById(id);
    if (el) el.textContent = text;
  }
  const draftInp = document.getElementById("datosDraftInput");
  if (draftInp) {
    draftInp.placeholder = isEn
      ? "Paste a USFM draft or verse (\\id GEN \\c 1 \\v 1 ...)"
      : "Pega un borrador o versículo USFM (\\id GEN \\c 1 \\v 1 ...)";
  }
}

async function bootDatosPortal() {
  const censusHost = document.getElementById("datosCensusHost");
  let censusJson = null;
  let provJson = null;
  try {
    const [respCensus, respProv] = await Promise.all([
      fetch("../data/master_census_summary.json", { cache: "no-store" }),
      fetch("../data/editorial_provenance.json", { cache: "no-store" }),
    ]);
    if (respCensus.ok) censusJson = await respCensus.json();
    if (respProv.ok) provJson = await respProv.json();
  } catch {
    censusJson = censusJson || null;
  }

  const langInput = document.getElementById("datosLangInput");
  const tallerSel = document.getElementById("datosTallerLangSelect");
  const backLink = document.getElementById("datosBackLink");
  const initialCtx = resolveDatosContextFromSearch(globalThis.location?.search || "", activeDatosUiLocale);
  if (langInput && initialCtx.lang) {
    langInput.value = initialCtx.lang;
  }
  const syncBackLinkHref = () => {
    const activeLang = String(langInput?.value || initialCtx.lang || "").trim().toLowerCase();
    if (backLink) backLink.href = buildDatosTargetHref("../", activeDatosUiLocale, activeLang, initialCtx.work || "");
    for (const anchor of Array.from(document.querySelectorAll('main a[href^="../?"]'))) {
      const rawHref = anchor.getAttribute("data-base-href") || anchor.getAttribute("href") || "../?";
      if (!anchor.hasAttribute("data-base-href")) anchor.setAttribute("data-base-href", rawHref);
      anchor.setAttribute("href", buildDatosTargetHref(rawHref, activeDatosUiLocale, activeLang, initialCtx.work || ""));
    }
  };
  let radarDocsCache = null;
  const renderOpenLicensingRadarSection = () => {
    const ndSlot = document.getElementById("datosOpenLicensingRadarSlot");
    if (!ndSlot || !radarDocsCache) return;
    const { doc, bridgesDoc, countriesDoc } = radarDocsCache;
    const bridgesMap = bridgesDoc?.bridges || {};
    const rows = (Array.isArray(doc?.targets) ? doc.targets : [])
      .map((t) => {
        const l1m = (Number(t.l1_speakers || 0) / 1e6).toFixed(1);
        const isoKey = String(t.iso639_3 || "").toLowerCase();
        const ssotBridge = bridgesMap[isoKey]?.bridge_label || t.active_vehicular_bridge || "";
        return `<tr><td>${Number(t.rank)}</td><td><code>${esc(t.iso639_3)}</code></td><td>${l1m}M (${Number(t.pct_world_l1 || 0).toFixed(2)}%)</td><td>${esc(ssotBridge)}</td></tr>`;
      })
      .join("");
    const headLabel = activeDatosUiLocale === "en"
      ? `Total legal -ND / no open supply: ${(Number(doc.total_legal_nd_l1_speakers || 0) / 1e6).toFixed(1)}M L1 (${Number(doc.pct_world_legal_nd || 0).toFixed(2)}%)`
      : `Barrera -ND / sin oferta abierta: ${(Number(doc.total_legal_nd_l1_speakers || 0) / 1e6).toFixed(1)}M L1 (${Number(doc.pct_world_legal_nd || 0).toFixed(2)}%)`;
    const ctxFilterBanner = initialCtx.lang || initialCtx.territory
      ? `<p class="ek-meta ek-m-0" data-datos-context-filter="true">${activeDatosUiLocale === "en" ? "Filtered context" : "Contexto activo"}: <code>${esc([initialCtx.lang && `lang=${initialCtx.lang}`, initialCtx.territory && `territory=${initialCtx.territory}`].filter(Boolean).join(" · "))}</code> · <a href="${esc(buildDatosTargetHref("../", activeDatosUiLocale, initialCtx.lang, initialCtx.work))}">← ${activeDatosUiLocale === "en" ? "Open in reader" : "Abrir en lector"}</a></p>`
      : "";
    const allGapCandidates = Array.isArray(countriesDoc?.top_priority_gaps) ? countriesDoc.top_priority_gaps : [];
    const territoryFilteredGaps = initialCtx.territory
      ? allGapCandidates.filter((c) => String(c.iso2 || "").toUpperCase() === initialCtx.territory)
      : initialCtx.lang
        ? allGapCandidates.filter(
          (c) =>
            String(c.matched_bridge_iso3 || "").toLowerCase() === initialCtx.lang ||
            (c.primary_l1_iso3 || []).some((x) => String(x).toLowerCase() === initialCtx.lang),
        )
        : [];
    const shownGapRows = territoryFilteredGaps.length > 0 ? territoryFilteredGaps : allGapCandidates;
    let countryBlockHtml = "";
    if (countriesDoc && Number(countriesDoc.total_countries) > 0) {
      const isEn = activeDatosUiLocale === "en";
      const cTitle = isEn
        ? `Noah's Ark · ${Number(countriesDoc.total_countries)} Countries (ISO 3166-1 · HRV v1.3.0)`
        : `Arca de Noé · ${Number(countriesDoc.total_countries)} Países (ISO 3166-1 · HRV v1.3.0)`;
      const cSummary = isEn
        ? `T1 L1 #1: ${Number(countriesDoc.t1_majority_countries)}/${Number(countriesDoc.total_countries)} (${Number(countriesDoc.pct_t1_majority_countries).toFixed(2)}% · ${(Number(countriesDoc.t1_majority_population || 0) / 1e6).toFixed(1)}M) · T1 Co-Nat: ${Number(countriesDoc.t1_co_national_countries)}/${Number(countriesDoc.total_countries)} · T2/T3: ${Number(countriesDoc.active_native_countries - countriesDoc.t1_native_countries)} · Vehicular Only: ${Number(countriesDoc.vehicular_only_countries)} · No open pack or official bridge: ${Number(countriesDoc.uncovered_zero_countries)} (${(Number(countriesDoc.uncovered_zero_population || 0) / 1e6).toFixed(1)}M)`
        : `T1 L1 #1: ${Number(countriesDoc.t1_majority_countries)}/${Number(countriesDoc.total_countries)} (${Number(countriesDoc.pct_t1_majority_countries).toFixed(2)}% · ${(Number(countriesDoc.t1_majority_population || 0) / 1e6).toFixed(1)}M) · T1 Co-Nac: ${Number(countriesDoc.t1_co_national_countries)}/${Number(countriesDoc.total_countries)} · T2/T3: ${Number(countriesDoc.active_native_countries - countriesDoc.t1_native_countries)} · Solo Puente: ${Number(countriesDoc.vehicular_only_countries)} · Sin pack abierto ni puente oficial: ${Number(countriesDoc.uncovered_zero_countries)} (${(Number(countriesDoc.uncovered_zero_population || 0) / 1e6).toFixed(1)}M)`;
      const t1TierRow = Array.isArray(censusJson?.tier_completeness?.tiers)
        ? censusJson.tier_completeness.tiers.find((t) => String(t.tier || "") === "T1" || Number(t.tier_num) === 1)
        : null;
      const t1L1M = Number(t1TierRow?.l1_speakers || 0) / 1e6;
      const t1CountryM = Number(countriesDoc.t1_majority_population || 0) / 1e6;
      const intraGapM = Math.max(0, t1CountryM - t1L1M);
      const bridgeBadgeHtml = t1TierRow
        ? `<div class="ek-row-wrap ek-mt-xs"><span class="workshop-info-badge"><strong>${isEn ? "Country vs. L1 Bridge" : "Puente País vs. L1"}:</strong> ${t1CountryM.toFixed(1)}M − ${t1L1M.toFixed(1)}M = ${intraGapM.toFixed(1)}M (${isEn ? "intra-country minority L1 gap" : "brecha L1 intra-país"})</span></div>`
        : "";
      const regRows = (Array.isArray(countriesDoc.macro_regions) ? countriesDoc.macro_regions : [])
        .map((r) => {
          const rName = isEn ? r.region_name_en : r.region_name_es;
          const popM = (Number(r.population || 0) / 1e6).toFixed(1);
          const pctMaj = Number(r.pct_region_t1_majority_population || 0).toFixed(1);
          const openGapM = (Number(r.structural_open_gap_population || 0) / 1e6).toFixed(1);
          return `<tr><td><code>R${String(r.macro_region_id).padStart(2, "0")}</code></td><td>${esc(rName)}</td><td>${Number(r.country_count)}</td><td>${popM}M</td><td>${Number(r.t1_majority_countries)} (${pctMaj}%)</td><td>${Number(r.structural_open_gap_countries)} (${openGapM}M)</td></tr>`;
        })
        .join("");
      const regTableHtml = regRows
        ? `<table class="ek-table ek-mt-xs"><thead><tr><th>ID</th><th>${isEn ? "Macro-Region (12)" : "Macrorregión (12)"}</th><th>${isEn ? "Countries" : "Países"}</th><th>${isEn ? "Pop." : "Pob."}</th><th>T1Majority</th><th>${isEn ? "Open Gap (H1)" : "Brecha Abierta (H1)"}</th></tr></thead><tbody>${regRows}</tbody></table>`
        : "";
      const causeLabel = (gc) => {
        if (gc === "covered_t1_majority") return isEn ? "Closed T1 L1 #1" : "Cerrado T1 L1 #1";
        if (gc === "diglossia_literary_bridge") return isEn ? "Diglossia literary bridge" : "Puente literario diglósico";
        if (gc === "legal_nd_wall") return isEn ? "Legal -ND / © wall" : "Muro legal -ND / ©";
        if (gc === "reserved_synthetic_pipeline") return isEn ? "Reserved synthetic pipeline" : "Ruta sintética reservada";
        return isEn ? "Structural open gap (H1/pull)" : "Brecha estructural abierta";
      };
      const gcBar = (Array.isArray(countriesDoc.gap_cause_buckets) ? countriesDoc.gap_cause_buckets : [])
        .map((gb) => `<span class="workshop-info-badge"><strong>${esc(causeLabel(gb.gap_cause))}:</strong> ${Number(gb.country_count)} (${Number(gb.pct_population || 0).toFixed(1)}%)</span>`)
        .join(" ");
      const gapRows = shownGapRows
        .slice(0, 15)
        .map((c) => {
          const cName = isEn ? c.name_en : c.name_es;
          const popM = (Number(c.population || 0) / 1e6).toFixed(2);
          const stLabel = c.status === "uncovered_zero"
            ? (isEn ? "No open pack or bridge" : "Sin pack abierto ni puente")
            : c.status === "vehicular_only"
              ? (isEn ? "Vehicular Only" : "Solo Puente")
              : c.status === "t1_co_national"
                ? (isEn ? "Co-National T1 (L1 #1 missing)" : "T1 Co-Nac (falta L1 #1)")
                : "T2/T3";
          const bridgeNote = c.matched_bridge_iso3 ? ` (${c.matched_bridge_iso3})` : "";
          const isActionable = c.gap_cause === "structural_open_gap" || c.gap_cause === "reserved_synthetic_pipeline";
          const causeCell = isActionable
            ? `${esc(causeLabel(c.gap_cause))} · <a href="#datosDraftFileInput">${isEn ? "Open Workshop" : "Abrir Taller"}</a>`
            : esc(causeLabel(c.gap_cause));
          return `<tr><td><code>${esc(c.iso2)}</code></td><td>${esc(cName)}</td><td>${popM}M</td><td>${esc(stLabel + bridgeNote)}</td><td>${causeCell}</td><td><code>${esc((c.primary_l1_iso3 || []).join(", "))}</code></td></tr>`;
        })
        .join("");
      countryBlockHtml = `<section class="ek-mt-md"><h3 class="ek-h3">${esc(cTitle)}</h3><p class="ek-meta ek-m-0">${esc(cSummary)} · <a href="../data/country_noahs_ark.json" download>${isEn ? "Country coverage data (JSON)" : "Datos de cobertura por país (JSON)"}</a></p>${ctxFilterBanner}${bridgeBadgeHtml}${gcBar ? `<div class="ek-row-wrap ek-mt-xs">${gcBar}</div>` : ""}${regTableHtml}<table class="ek-table"><thead><tr><th>ISO2</th><th>${isEn ? "Country" : "País"}</th><th>${isEn ? "Pop." : "Pob."}</th><th>${isEn ? "Status" : "Estado"}</th><th>${isEn ? "HRV Root Cause" : "Causa Raíz (HRV)"}</th><th>L1</th></tr></thead><tbody>${gapRows}</tbody></table></section>`;
    }
    ndSlot.innerHTML = `<p class="ek-meta ek-m-0">${esc(headLabel)}</p><table class="ek-table"><thead><tr><th>#</th><th>ISO</th><th>L1</th><th>Puente T1</th></tr></thead><tbody>${rows}</tbody></table>${countryBlockHtml}`;
  };
  if (tallerSel && tallerSel.options.length === 0) {
    tallerSel.innerHTML =
      `<option value="">— ${activeDatosUiLocale === "en" ? "Select workshop pack" : "Elegir paquete de taller"} (${TALLER_PACK_ZST_32_LANGS.length}) —</option>` +
      TALLER_PACK_ZST_32_LANGS.map((lc) => `<option value="${lc}">${lc.toUpperCase()} · ${activeDatosUiLocale === "en" ? "Workshop pack" : "Paquete de taller"}</option>`).join("");
    if (initialCtx.lang && TALLER_PACK_ZST_32_LANGS.includes(initialCtx.lang)) {
      tallerSel.value = initialCtx.lang;
    }
  }

  const syncDatosAccordionsByHash = (hashVal = "") => {
    const cleanHash = String(hashVal || globalThis.location?.hash || "").toLowerCase();
    const targetDetailByHash = {
      "#validador": "datosValidatorDetails",
      "#cascada": "datosCascadeLadderDetails",
      "#calibracion": "datosBerneDisclosure",
      "#autenticidad": "datosBerneDisclosure",
      "#berneverifyhost": "datosBerneDisclosure",
      "#censo": "datosCensusGeoDetails",
      "#cobertura": "datosCensusGeoDetails",
    };
    const activeDetId = targetDetailByHash[cleanHash] || "";
    for (const det of Array.from(document.querySelectorAll("details.r9-stratum-accordion") || [])) {
      if (activeDetId) {
        det.open = det.id === activeDetId;
      }
      for (const sec of Array.from(det.children || [])) {
        if (sec.tagName === "SECTION") {
          sec.hidden = !det.open;
        }
      }
      if (!det._datosToggleBound) {
        det._datosToggleBound = true;
        det.addEventListener("toggle", () => {
          for (const sec of Array.from(det.children || [])) {
            if (sec.tagName === "SECTION") sec.hidden = !det.open;
          }
        });
      }
    }
  };
  syncDatosAccordionsByHash();

  const renderAllLocalizedSections = () => {
    applyDatosPortalLocaleChrome(activeDatosUiLocale);
    syncBackLinkHref();
    if (censusHost) censusHost.innerHTML = renderCensusCard(censusJson, activeDatosUiLocale);
    renderCc0Links(langInput?.value || "es", activeDatosUiLocale);
    renderRelatedLanguages(activeDatosUiLocale);
    const berneSlot = document.getElementById("datosBerneCardSlot");
    if (berneSlot) {
      import("./authenticity_lab.js")
        .then((provMod) => {
          const cardHtml = provMod.renderEditorialProvenanceCardHtml(provJson, activeDatosUiLocale, {
            masterCensus: censusJson,
            includeBerneForm: true,
          });
          const attestationHtml = provMod.renderEditorialAuditAttestationHtml({
            masterCensus: censusJson,
            uiLocale: activeDatosUiLocale,
            surfacePlane: "technical",
            idSuffix: "DatosLab",
          });
          berneSlot.innerHTML = `${cardHtml}${attestationHtml}`;
          berneSlot._berneVerifierBound = false;
          provMod.bindProvenanceVerifierEvents(berneSlot, provJson, activeDatosUiLocale, { doc: document });
          syncDatosAccordionsByHash();
        })
        .catch(() => {
          berneSlot.textContent = L2_LAB_ROUTES.authenticity;
        });
    }
    renderOpenLicensingRadarSection();
  };

  renderAllLocalizedSections();

  const toggleBtn = document.getElementById("datosUiToggleBtn");
  toggleBtn?.addEventListener("click", () => {
    activeDatosUiLocale = activeDatosUiLocale === "en" ? "es" : "en";
    try { globalThis.localStorage?.setItem("ekovoz_ui_locale", activeDatosUiLocale); } catch { }
    renderAllLocalizedSections();
  });

  tallerSel?.addEventListener("change", () => {
    if (tallerSel.value && langInput) {
      langInput.value = tallerSel.value;
      renderCc0Links(langInput.value, activeDatosUiLocale);
      syncBackLinkHref();
    }
  });
  langInput?.addEventListener("input", () => {
    renderCc0Links(langInput.value, activeDatosUiLocale);
    syncBackLinkHref();
  });

  let labPromise = null;
  const loadLabModule = () => {
    if (!labPromise) labPromise = import("./validator_and_census_lab.js");
    return labPromise;
  };
  let geoExplorerCtrl = null;
  const ensureGeoExplorerMounted = () => {
    if (geoExplorerCtrl) return geoExplorerCtrl;
    const readJsonRel = async (rel) => {
      const r = await fetch(`../${String(rel || "").replace(/^\/+/, "")}`, { cache: "no-store" });
      return r?.ok ? r.json() : null;
    };
    geoExplorerCtrl = mountCensusGeoExplorer({
      state: { uiLocale: activeDatosUiLocale },
      targetDoc: document,
      getEl: (id) => document.getElementById(id),
      dataLayer: {
        loadJson: (rel) => readJsonRel(rel),
        loadCatalog: () => readJsonRel("data/catalog.json"),
        loadAllRegionShards: () =>
          Promise.all(
            Array.from({ length: 12 }, (_, idx) =>
              readJsonRel(`shards/region_${String(idx + 1).padStart(2, "0")}.json`).catch(() => null),
            ),
          ).then((list) => list.filter(Boolean)),
        loadOpenLicensingTargets: () => readJsonRel("data/open_licensing_targets.json"),
        loadCountryNoahsArk: () => readJsonRel("data/country_noahs_ark.json"),
        loadOoniReachability: () => readJsonRel("data/ooni_reachability_snapshot.json"),
      },
    });
    return geoExplorerCtrl;
  };
  document.getElementById("datosCensusGeoDetails")?.addEventListener("toggle", (ev) => {
    if (ev?.target?.open) void ensureGeoExplorerMounted()?.hydrate?.();
  });
  const syncLabByHash = async () => {
    const hash = String(globalThis.location?.hash || "").toLowerCase();
    syncDatosAccordionsByHash(hash);
    if (hash === "#censo") void ensureGeoExplorerMounted()?.hydrate?.();
    const labMod = await loadLabModule();
    labMod.mountValidatorAndCensusLab({
      doc: document,
      getUiLocale: () => activeDatosUiLocale,
      esc,
    });
    const proBovedaSlot = document.getElementById("datosProBovedaCalibSlot");
    if (proBovedaSlot && (!hash || hash === "#calibracion" || hash === "#censo" || hash === "#validador")) {
      await labMod.hydrateCalibrationLabSlot({
        slotEl: proBovedaSlot,
        lang: langInput?.value || "es",
        uiLocale: activeDatosUiLocale,
      });
    }
  };
  globalThis.addEventListener?.("hashchange", () => { void syncLabByHash(); });
  void syncLabByHash();
  void Object.keys(CLI_BRIDGE_SURFACE_MAP).length;

  const ndRadarSlot = document.getElementById("datosOpenLicensingRadarSlot");
  if (ndRadarSlot) {
    try {
      const [resp, bridgesResp, countriesResp] = await Promise.all([
        fetch("../data/open_licensing_targets.json", { cache: "no-store" }),
        fetch("../data/vehicular_bridges.json", { cache: "no-store" }).catch(() => null),
        fetch("../data/country_noahs_ark.json", { cache: "no-store" }).catch(() => null),
      ]);
      if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
      const doc = await resp.json();
      const bridgesDoc = bridgesResp?.ok ? await bridgesResp.json() : null;
      const countriesDoc = countriesResp?.ok ? await countriesResp.json() : null;
      radarDocsCache = { doc, bridgesDoc, countriesDoc };
      renderOpenLicensingRadarSection();
    } catch {
      ndRadarSlot.textContent = activeDatosUiLocale === "en"
        ? "Open licensing radar available at /data/open_licensing_targets.json."
        : "Radar de licenciamiento abierto disponible en /data/open_licensing_targets.json.";
    }
  }
}

if (typeof document !== "undefined") {
  bootDatosPortal().catch(() => { });
}
