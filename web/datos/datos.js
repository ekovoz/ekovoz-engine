import {
  CLI_BRIDGE_SURFACE_MAP,
  L2_LAB_ROUTES,
  SEED_FULL_BIBLES_COUNT,
  SEED_NEW_TESTAMENTS_COUNT,
  SEED_ORIGINAL_T0_COUNT,
  SEED_PACKS_FALLBACK_COUNT,
  SEED_PORTIONS_COUNT,
  escapeHtml as esc,
  formatEditionBreakdownLabel,
  formatIsoLangPillBadge,
  svgIcon,
} from "../shared/primitives.js";
import {
  MASTER_CENSUS_SUMMARY,
  TALLER_CC0_ARTIFACTS,
  TIER3A_CONTINUUMS,
} from "../shared/editorial_locks.js";
import { mountCensusGeoExplorer } from "./census_geo_explorer.js";

// ============================================================================
// web/datos/datos.js — Portal Dedicado de Datos Abiertos, Censo 7,164 y Validador USFM/DOCX
// Decisión D7-WSH1 · SLICE-EKO-HIG16B-08 (Bilingüe ES/EN, 32 paquetes de taller Zstd, Berna 15.3)
// ============================================================================

const MATERIALIZED_TALLER_LANGS = new Set(["es", "en", "stp", "he", "grc"]);
const TALLER_PACK_ZST_32_LANGS = Object.freeze([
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

function buildDatosTargetHref(rawHref = "../", uiLocale = "es", langCode = "", workCode = "") {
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
      materialized: true,
      href: `../obras/biblia/taller/${cleanLang}/${art.file}`,
      downloadName: art.file,
    };
  }
  return {
    materialized: false,
    cliCommand: `ekovoz-cli export-taller --lang ${cleanLang}`,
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
        { label: "Level 0: Source Hebrew and Greek texts.", count: tierMap.get("T0") ?? 2 },
        { label: "Level 1: Full Bible ready.", count: tierMap.get("T1") ?? 0 },
        { label: "Level 2: New Testament ready.", count: tierMap.get("T2") ?? 0 },
        { label: "Level 3: Verified portions.", count: tierMap.get("T3") ?? 0 },
        { label: "Level 4: Open community workshop.", count: tierMap.get("T4") ?? 0 },
      ]
      : [
        { label: "Textos base en hebreo y griego.", count: tierMap.get("T0") ?? 2 },
        { label: "Biblias completas listas.", count: tierMap.get("T1") ?? 0 },
        { label: "Nuevo Testamento listo.", count: tierMap.get("T2") ?? 0 },
        { label: "Porciones y libros verificados.", count: tierMap.get("T3") ?? 0 },
        { label: "Idiomas en taller local.", count: tierMap.get("T4") ?? 0 },
      ])
    : [
      {
        label: isEn
          ? "Catalog status synced with census."
          : "Datos al día del censo mundial.",
        count: totalLangs,
      },
    ];

  const tiersSummaryText = tiers
    .map((t) => `${t.label.replace(/\.$/, "")}: ${Number(t.count).toLocaleString("en-US")}.`)
    .join(" ");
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
    ? `${svgIcon("data", { size: 15 })} Open Languages: ${totalLangs.toLocaleString("en-US")} across 12 regions. ${t1} full Bibles, ${t2} NTs, and ${t3} portions.`
    : `${svgIcon("data", { size: 15 })} Mapa de ${totalLangs.toLocaleString("en-US")} idiomas en 12 zonas. Hay ${t1} Biblias completas, ${t2} NT y ${t3} libros.`;
  const cladesLabel = isEn ? `${totalSubclades} language groups.` : `${totalSubclades} grupos de habla.`;
  const breakdownSummary = isEn
    ? `View levels (${tiers.length}) & 12 regions (${editionBreakdown})`
    : `Ver niveles (${tiers.length}) y 12 regiones (${editionBreakdown})`;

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
  if (MATERIALIZED_TALLER_LANGS.has(cleanLang)) {
    const baseLinks = TALLER_CC0_ARTIFACTS.map((art) => {
      const spec = buildArtifactDownloadSpec(cleanLang, art);
      return `<a class="uls-chip workshop-chip-btn" href="${esc(spec.href)}" download="${esc(spec.downloadName)}">${esc(art.label)}</a>`;
    });
    host.innerHTML = baseLinks.join(" ");
  } else {
    const cmd = `ekovoz-cli export-taller --lang ${cleanLang}`;
    host.innerHTML =
      `<p class="ek-meta ek-m-0" data-cc0-cli-only="true">` +
      `${isEn ? `Prebuilt files are hosted for es, en, stp, he, grc. Generate locally for ${esc(cleanLang)}:` : `Los archivos precompilados están listos para es, en, stp, he y grc. Genera localmente ${esc(cleanLang)} con:`} ` +
      `<code>${esc(cmd)}</code></p>`;
  }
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
    datosTitle: isEn ? "Open Data & Languages" : "Datos Libres e Idiomas",
    datosSubtitle: isEn ? "Free resources, map of 7,164 languages, and print guides." : "Archivos gratis, mapa de 7,164 idiomas y guías de papel.",
    datosUiToggleBtn: isEn ? "Español" : "English",
    datosBackLink: isEn ? "← Back to reader" : "← Volver al lector",
    datosCc0Title: isEn ? "Free files to download and translate (CC0)" : "Archivos libres para descargar y traducir (CC0)",
    datosLangInputLabel: isEn ? "Language code:" : "Código de idioma:",
    datosTallerSelectLabel: isEn ? "Ready language packs:" : "Paquetes listos por idioma:",
    datosEstudioTitle: isEn ? "Philology & Canon Lab (Onomasticon 3,657, 6 UBS Traditions & Diachronic)" : "Laboratorio de Filología y Cánones (Onomasticon 3,657, UBS, Rosetta y Diacrónico)",
    datosValidatorTitle: isEn ? "Local draft checker (.usfm, .txt, .docx)" : "Revisor de borradores locales (.usfm, .txt, .docx)",
    datosValidatorDesc: isEn ? "Check your texts right on your device. Nothing leaves your browser." : "Revisa tus textos aquí mismo en tu dispositivo. Nada sale a internet.",
    btnRunDatosAudit: isEn ? "Check draft" : "Revisar borrador",
    datosTypographyTitle: isEn ? "Paper, type, and photocopy tests" : "Pruebas de papel, letra y fotocopias",
    datosTypographyDesc: isEn ? "Verify every page stays easy to read even after several photocopies." : "Comprueba que cada página se lea bien incluso tras varias fotocopias en papel sencillo.",
    datosProBovedaTitle: isEn ? "Language quality checks" : "Pruebas de calidad por idioma",
    datosProBovedaDesc: isEn ? "Clarity benchmarks, verification hashes, and cross-language comparisons." : "Resultados de claridad, huellas de verificación y comparativa entre lenguas.",
    datosBerneTitle: isEn ? "Authenticity, digital signatures, and advanced data" : "Autenticidad, firmas digitales y datos avanzados",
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
      ? `Restricted license / no free text: ${(Number(doc.total_legal_nd_l1_speakers || 0) / 1e6).toFixed(1)}M people (${Number(doc.pct_world_legal_nd || 0).toFixed(2)}%).`
      : `Sin texto libre por derechos cerrados: ${(Number(doc.total_legal_nd_l1_speakers || 0) / 1e6).toFixed(1)}M de personas (${Number(doc.pct_world_legal_nd || 0).toFixed(2)}%).`;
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
        ? `Global Coverage by Country (${Number(countriesDoc.total_countries)} countries)`
        : `Cobertura por País (${Number(countriesDoc.total_countries)} países)`;
      const cSummary = isEn
        ? `Majority language with full Bible: ${Number(countriesDoc.t1_majority_countries)}/${Number(countriesDoc.total_countries)} (${Number(countriesDoc.pct_t1_majority_countries).toFixed(2)}% · ${(Number(countriesDoc.t1_majority_population || 0) / 1e6).toFixed(1)}M). Shared national Bible: ${Number(countriesDoc.t1_co_national_countries)}/${Number(countriesDoc.total_countries)}. Partial text: ${Number(countriesDoc.active_native_countries - countriesDoc.t1_native_countries)}. Bridge language only: ${Number(countriesDoc.vehicular_only_countries)}. Still uncovered: ${Number(countriesDoc.uncovered_zero_countries)} (${(Number(countriesDoc.uncovered_zero_population || 0) / 1e6).toFixed(1)}M).`
        : `Idioma principal con Biblia completa: ${Number(countriesDoc.t1_majority_countries)}/${Number(countriesDoc.total_countries)} (${Number(countriesDoc.pct_t1_majority_countries).toFixed(2)}% · ${(Number(countriesDoc.t1_majority_population || 0) / 1e6).toFixed(1)}M). Biblia nacional compartida: ${Number(countriesDoc.t1_co_national_countries)}/${Number(countriesDoc.total_countries)}. Texto parcial: ${Number(countriesDoc.active_native_countries - countriesDoc.t1_native_countries)}. Solo idioma puente: ${Number(countriesDoc.vehicular_only_countries)}. Sin cobertura libre: ${Number(countriesDoc.uncovered_zero_countries)} (${(Number(countriesDoc.uncovered_zero_population || 0) / 1e6).toFixed(1)}M).`;
      const t1TierRow = Array.isArray(censusJson?.tier_completeness?.tiers)
        ? censusJson.tier_completeness.tiers.find((t) => String(t.tier || "") === "T1" || Number(t.tier_num) === 1)
        : null;
      const t1L1M = Number(t1TierRow?.l1_speakers || 0) / 1e6;
      const t1CountryM = Number(countriesDoc.t1_majority_population || 0) / 1e6;
      const intraGapM = Math.max(0, t1CountryM - t1L1M);
      const bridgeBadgeHtml = t1TierRow
        ? `<div class="ek-row-wrap ek-mt-xs"><span class="workshop-info-badge"><strong>${isEn ? "National vs. first-language reach" : "Alcance nacional vs. lengua materna"}:</strong> ${t1CountryM.toFixed(1)}M − ${t1L1M.toFixed(1)}M = ${intraGapM.toFixed(1)}M (${isEn ? "local minority languages still needed" : "faltan lenguas locales"})</span></div>`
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
        ? `<table class="ek-table ek-mt-xs"><thead><tr><th>ID</th><th>${isEn ? "Region (12)" : "Región (12)"}</th><th>${isEn ? "Countries" : "Países"}</th><th>${isEn ? "Pop." : "Pob."}</th><th>${isEn ? "Covered" : "Con Biblia"}</th><th>${isEn ? "Need work" : "Faltan"}</th></tr></thead><tbody>${regRows}</tbody></table>`
        : "";
      const causeLabel = (gc) => {
        if (gc === "covered_t1_majority") return isEn ? "Full majority text" : "Texto principal completo";
        if (gc === "diglossia_literary_bridge") return isEn ? "Literary bridge" : "Puente literario";
        if (gc === "legal_nd_wall") return isEn ? "Closed copyright" : "Derechos cerrados";
        if (gc === "reserved_synthetic_pipeline") return isEn ? "Pending local workshop" : "Pendiente de taller local";
        return isEn ? "Needs open translation" : "Falta traducción libre";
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
            ? (isEn ? "No free text or bridge" : "Sin texto libre ni puente")
            : c.status === "vehicular_only"
              ? (isEn ? "Bridge only" : "Solo puente")
              : c.status === "t1_co_national"
                ? (isEn ? "Shared language (needs main tongue)" : "Idioma compartido (falta lengua principal)")
                : (isEn ? "Partial edition" : "Edición parcial");
          const bridgeNote = c.matched_bridge_iso3 ? ` (${c.matched_bridge_iso3})` : "";
          const isActionable = c.gap_cause === "structural_open_gap" || c.gap_cause === "reserved_synthetic_pipeline";
          const causeCell = isActionable
            ? `${esc(causeLabel(c.gap_cause))} · <a href="#datosDraftFileInput">${isEn ? "Open Workshop" : "Abrir Taller"}</a>`
            : esc(causeLabel(c.gap_cause));
          return `<tr><td><code>${esc(c.iso2)}</code></td><td>${esc(cName)}</td><td>${popM}M</td><td>${esc(stLabel + bridgeNote)}</td><td>${causeCell}</td><td><code>${esc((c.primary_l1_iso3 || []).join(", "))}</code></td></tr>`;
        })
        .join("");
      countryBlockHtml = `<section class="ek-mt-md"><h3 class="ek-h3">${esc(cTitle)}</h3><p class="ek-meta ek-m-0">${esc(cSummary)} <a href="../data/country_noahs_ark.json" download>${isEn ? "Country coverage data (JSON)" : "Datos por país (JSON)"}</a></p>${ctxFilterBanner}${bridgeBadgeHtml}${gcBar ? `<div class="ek-row-wrap ek-mt-xs">${gcBar}</div>` : ""}${regTableHtml}<table class="ek-table"><thead><tr><th>ISO2</th><th>${isEn ? "Country" : "País"}</th><th>${isEn ? "Pop." : "Pob."}</th><th>${isEn ? "Status" : "Estado"}</th><th>${isEn ? "Reason" : "Motivo"}</th><th>${isEn ? "Main lang" : "Lengua"}</th></tr></thead><tbody>${gapRows}</tbody></table></section>`;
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
      "#estudio": "datosEstudioDetails",
      "#validador": "datosValidatorDetails",
      "#cascada": "datosCascadeLadderDetails",
      "#tipografia": "datosTypographyLabDetails",
      "#fotocopia": "datosTypographyLabDetails",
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
  let typographyLoaded = false;
  const ensureTypographyLabMounted = () => {
    if (typographyLoaded) return;
    typographyLoaded = true;
    import("./typography_lab.js").then((m) => m.mountDatosTypographyLab({
      doc: document,
      getUiLocale: () => activeDatosUiLocale,
      lang: langInput?.value || "es",
      renderContourSection: m.renderPrintContourPreviewSectionHtml,
      createContourBridge: m.createLazyPrintContourWorkerBridge,
      renderPhotocopyCard: m.renderPhotocopyResilienceAndSocialCardHtml,
    })).catch(() => { typographyLoaded = false; });
  };
  const typoDetailsEl = document.getElementById("datosTypographyLabDetails");
  typoDetailsEl?.addEventListener("toggle", (ev) => {
    if (ev?.target?.open) ensureTypographyLabMounted();
  });
  if (typoDetailsEl?.open) ensureTypographyLabMounted();
  let stpFieldLoaded = false;
  const ensureFieldWorkshopStpLoaded = async () => {
    if (stpFieldLoaded) return;
    const slot = document.getElementById("datosCascadeLadderSlot");
    if (!slot) return;
    stpFieldLoaded = true;
    try {
      const resp = await fetch("../data/field_workshop_stp.json", { cache: "no-store" });
      if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
      const stpDoc = await resp.json();
      const terms = Array.isArray(stpDoc?.key_terms_glossary) ? stpDoc.key_terms_glossary.length : 0;
      const note = document.createElement("p");
      note.id = "datosFieldWorkshopStpNote";
      note.className = "ek-meta ek-m-0";
      note.innerHTML = activeDatosUiLocale === "en"
        ? `O'dam (stp) glossary ready: ${terms} key terms. <a href="../data/field_workshop_stp.json" download>Download JSON (CC0)</a>`
        : `Glosario O'dam listo: ${terms} términos clave. <a href="../data/field_workshop_stp.json" download>Descargar JSON (CC0)</a>`;
      slot.appendChild(note);
      const labMod = await loadLabModule();
      if (typeof labMod.renderCascadeAndLadderHtml === "function") {
        const queueDetails = document.createElement("details");
        queueDetails.id = "datosCascadeInteractiveQueue";
        queueDetails.className = "ek-mt-xs";
        const queueSummary = activeDatosUiLocale === "en"
          ? "Preview priority passages queue"
          : "Ver cola de pasajes prioritarios";
        const queueHtml = labMod.renderCascadeAndLadderHtml({
          ladderItems: stpDoc?.elicitation_ladder_250 || [],
          lang: langInput?.value || "es",
          uiLocale: activeDatosUiLocale,
        });
        queueDetails.innerHTML = `<summary class="uls-chip">${queueSummary}</summary>${queueHtml}`;
        queueDetails.addEventListener("click", (ev) => {
          const btn = ev?.target?.closest?.("[data-ladder-ref]");
          if (!btn) return;
          const ref = String(btn.getAttribute("data-ladder-ref") || "").trim();
          const targetHref = buildDatosTargetHref("../", activeDatosUiLocale, langInput?.value || "es", "biblia");
          const sep = targetHref.includes("?") ? "&" : "?";
          globalThis.location.href = ref ? `${targetHref}${sep}ref=${encodeURIComponent(ref)}` : targetHref;
        });
        slot.appendChild(queueDetails);
      }
    } catch { stpFieldLoaded = false; }
  };
  const cascadeDetailsEl = document.getElementById("datosCascadeLadderDetails");
  cascadeDetailsEl?.addEventListener("toggle", (ev) => {
    if (ev?.target?.open) void ensureFieldWorkshopStpLoaded();
  });
  if (cascadeDetailsEl?.open) void ensureFieldWorkshopStpLoaded();
  const geoDetailsEl = document.getElementById("datosCensusGeoDetails");
  geoDetailsEl?.addEventListener("toggle", (ev) => {
    if (ev?.target?.open) void ensureGeoExplorerMounted()?.hydrate?.();
  });
  if (geoDetailsEl?.open) void ensureGeoExplorerMounted()?.hydrate?.();
  let estudioLoaded = false;
  const ensureEstudioLabMounted = async () => {
    const slot = document.getElementById("datosEstudioLabSlot");
    if (!slot || estudioLoaded) return;
    estudioLoaded = true;
    const labMod = await loadLabModule();
    if (typeof labMod.hydrateEstudioLabSlot === "function") {
      await labMod.hydrateEstudioLabSlot({
        slotEl: slot,
        lang: langInput?.value || "es",
        uiLocale: activeDatosUiLocale,
      }).catch(() => { estudioLoaded = false; });
    }
  };
  const estudioDetailsEl = document.getElementById("datosEstudioDetails");
  estudioDetailsEl?.addEventListener("toggle", (ev) => {
    if (ev?.target?.open) void ensureEstudioLabMounted();
  });
  if (estudioDetailsEl?.open) void ensureEstudioLabMounted();
  const syncLabByHash = async () => {
    const hash = String(globalThis.location?.hash || "").toLowerCase();
    syncDatosAccordionsByHash(hash);
    if (hash === "#estudio") void ensureEstudioLabMounted();
    if (hash === "#censo") void ensureGeoExplorerMounted()?.hydrate?.();
    if (hash === "#tipografia" || hash === "#fotocopia") ensureTypographyLabMounted();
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
