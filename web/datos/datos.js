// ============================================================================
// web/datos/datos.js — Portal Dedicado de Datos Abiertos, Censo 7,164 y Validador USFM/DOCX
// Decisión D7-WSH1 · SLICE-EKO-HIG16B-08 (Bilingüe ES/EN, 32 paquetes de taller Zstd, Berna 15.3)
// ============================================================================

import { auditExternalFileClient } from "../mostrador/concordance_search.js";
import { formatIsoLangPillBadge } from "../mostrador/human_labels.js";
import {
  MASTER_CENSUS_SUMMARY,
  TALLER_CC0_ARTIFACTS,
  TIER3A_CONTINUUMS,
  validateAllEightLocksPda,
} from "../mostrador/mejorar_locks_pda.js";
import {
  bindProvenanceVerifierEvents,
  renderEditorialProvenanceCardHtml,
} from "../mostrador/provenance_and_support_panel.js";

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
        { label: "Tier 0 · Original Sources (HE/GRC)", count: tierMap.get("T0") ?? 2 },
        { label: "Tier 1 · Complete Human Bible (66/66)", count: tierMap.get("T1") ?? 0 },
        { label: "Tier 2 · Complete NT (27 books)", count: tierMap.get("T2") ?? 0 },
        { label: "Tier 3 · Verified Portions", count: tierMap.get("T3") ?? 0 },
        { label: "Tier 4 · Oral Workshop Ready", count: tierMap.get("T4") ?? 0 },
      ]
      : [
        { label: "Tier 0 · Fuentes Originales (HE/GRC)", count: tierMap.get("T0") ?? 2 },
        { label: "Tier 1 · Biblia Humana Completa (66/66)", count: tierMap.get("T1") ?? 0 },
        { label: "Tier 2 · Nuevo Testamento Completo (27)", count: tierMap.get("T2") ?? 0 },
        { label: "Tier 3 · Porciones Verificadas", count: tierMap.get("T3") ?? 0 },
        { label: "Tier 4 · Taller Oral Listo", count: tierMap.get("T4") ?? 0 },
      ])
    : [
      {
        label: isEn
          ? "Catalog status · Syncing live Tier counts from master_census_summary.json"
          : "Estado del catálogo · Sincroniza conteos vivos desde master_census_summary.json",
        count: totalLangs,
      },
    ];

  const tiersHtml = tiers
    .map((t) => `<span class="workshop-info-badge"><strong>${esc(t.label)}:</strong> ${Number(t.count).toLocaleString("en-US")}</span>`)
    .join(" ");

  const regionsHtml = regions
    .slice(0, 12)
    .map((r, idx) => {
      const id = r.id || `R${String(r.macro_region_id ?? idx + 1).padStart(2, "0")}`;
      const name = isEn ? (r.region_name_en || r.region_name_es || r.name || id) : (r.region_name_es || r.name || id);
      const langs = Number(r.total_languages ?? r.languages ?? 0);
      return `<span class="workshop-info-badge"><strong>${esc(id)}:</strong> ${esc(name)} (${langs})</span>`;
    })
    .join(" ");

  const title = isEn
    ? `🌍 Universal Master Census (${totalLangs.toLocaleString("en-US")} Languages · 12 Regions)`
    : `🌍 Relación Maestra Universal (${totalLangs.toLocaleString("en-US")} Lenguas · 12 Regiones)`;
  const cladesLabel = isEn ? `${totalSubclades} Glottolog subclades` : `${totalSubclades} subclados Glottolog`;

  return (
    `<div class="ek-row-between"><strong>${title}</strong>` +
    `<span class="workshop-info-badge">${cladesLabel}</span></div>` +
    `<div class="ek-row-wrap">${tiersHtml}</div>` +
    (regionsHtml ? `<div class="ek-row-wrap">${regionsHtml}</div>` : "")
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
      `<a class="uls-chip workshop-chip-btn" href="../packs/taller/${esc(cleanLang)}.json.zst" download="${esc(cleanLang)}.json.zst">📦 ${isEn ? `Workshop pack (${cleanLang.toUpperCase()} · Zstd)` : `Paquete de taller (${cleanLang.toUpperCase()} · Zstd)`}</a>`,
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
      `<span class="workshop-info-badge">${formatIsoLangPillBadge(p.donor_lang, `→ ${p.target_lang}`)} (${esc(p.sample_projected_cognates)})</span>`,
  ).join(" ");
  host.innerHTML = `<strong class="ek-title-sm">🌐 ${isEn ? "Related languages & shared cognates" : "Lenguas cercanas y cognados compartidos"}</strong><div class="ek-row-wrap">${rows}</div>`;
}

function applyDatosPortalLocaleChrome(uiLocale) {
  const isEn = String(uiLocale || "es").toLowerCase().startsWith("en");
  document.documentElement.lang = isEn ? "en" : "es";
  const mapText = {
    datosTitle: isEn ? "🌍 Open Data & Linguistic Research (CC0)" : "🌍 Datos Abiertos e Investigación Lingüística (CC0)",
    datosSubtitle: isEn ? "Public-domain field resources for linguists, translators, and researchers." : "Recursos de campo libres para lingüistas, traductores e investigadores.",
    datosUiToggleBtn: isEn ? "Español" : "English",
    datosBackLink: isEn ? "← Back to reader" : "← Volver al lector",
    datosCc0Title: isEn ? "📦 Open translation artifacts (CC0-1.0) · 32 community packages" : "📦 Artefactos abiertos de traducción (CC0-1.0) · 32 paquetes comunitarios",
    datosLangInputLabel: isEn ? "ISO 639 code:" : "Idioma ISO 639:",
    datosTallerSelectLabel: isEn ? "Workshop packs (32):" : "Paquetes de taller (32):",
    datosValidatorTitle: isEn ? "🛡️ Local draft validator (.usfm / .txt / .docx · 8 checks)" : "🛡️ Validador local de borradores (.usfm / .txt / .docx · 8 controles)",
    datosValidatorDesc: isEn ? "Run all 8 editorial integrity checks locally in your browser with zero uploads." : "Ejecuta los 8 controles editoriales localmente en tu navegador sin subir archivos a internet.",
    btnRunDatosAudit: isEn ? "🔍 Check 8 editorial gates" : "🔍 Verificar 8 controles",
    datosProBovedaTitle: isEn ? "🔬 Pro Vault · Linguistic Calibration & Annotation Matrix" : "🔬 Bóveda Pro · Calibración Lingüística y Matriz de Anotación",
    datosProBovedaDesc: isEn ? "Reference metrics (chrF++, AoA, MDD, mass conservation) for researchers." : "Métrica de referencia (chrF++, AoA, MDD, conservación de masa) para investigadores.",
    datosBerneTitle: isEn ? "🔐 Authenticity & Authorship Commitment (Berne Art. 15.3)" : "🔐 Verificación de Autenticidad y Autoría (Berna Art. 15.3)",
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
  if (tallerSel && tallerSel.options.length === 0) {
    tallerSel.innerHTML =
      `<option value="">— ${activeDatosUiLocale === "en" ? "Select workshop pack (32)" : "Elegir paquete de taller (32)"} —</option>` +
      TALLER_PACK_ZST_32_LANGS.map((lc) => `<option value="${lc}">${lc.toUpperCase()} (packs/taller/${lc}.json.zst)</option>`).join("");
  }

  const renderAllLocalizedSections = () => {
    applyDatosPortalLocaleChrome(activeDatosUiLocale);
    if (censusHost) censusHost.innerHTML = renderCensusCard(censusJson, activeDatosUiLocale);
    renderCc0Links(langInput?.value || "es", activeDatosUiLocale);
    renderRelatedLanguages(activeDatosUiLocale);
    const berneSlot = document.getElementById("datosBerneCardSlot");
    if (berneSlot) {
      berneSlot.innerHTML = renderEditorialProvenanceCardHtml(provJson, activeDatosUiLocale, {
        masterCensus: censusJson,
        includeBerneForm: true,
      });
      berneSlot._berneVerifierBound = false;
      bindProvenanceVerifierEvents(berneSlot, provJson, activeDatosUiLocale, { doc: document });
    }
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
    }
  });
  langInput?.addEventListener("input", () => renderCc0Links(langInput.value, activeDatosUiLocale));

  const fileInput = document.getElementById("datosDraftFileInput");
  const draftInput = document.getElementById("datosDraftInput");
  const runBtn = document.getElementById("btnRunDatosAudit");
  const outEl = document.getElementById("datosAuditResult");

  fileInput?.addEventListener("change", async () => {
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
        outEl.textContent = `⛔ Error reading/lectura: ${err?.message || "unknown"}`;
      }
    }
  });

  runBtn?.addEventListener("click", () => {
    const isEn = activeDatosUiLocale === "en";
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
      .map((lk) => `<span class="workshop-info-badge">${lk.passed ? "✅" : "⛔"} ${esc(lk.label)}</span>`)
      .join(" ");
    const heading = isEn
      ? `Result: ${passedCount}/${res.locks.length} editorial checks passed`
      : `Resultado: ${passedCount}/${res.locks.length} controles aprobados`;
    outEl.innerHTML = `<strong>${heading}</strong><div class="ek-row-wrap ek-mt-xs">${badges}</div>`;
  });

  const proBovedaSlot = document.getElementById("datosProBovedaCalibSlot");
  if (proBovedaSlot) {
    try {
      const [{ hydrateProBovedaStudyCalibration }, annResp, blindResp] = await Promise.all([
        import("../mostrador/drawer_pro_boveda.js"),
        fetch("../data/annotation_index_report.json", { cache: "no-store" }),
        fetch("../data/blind_calibration_report.json", { cache: "no-store" }),
      ]);
      const annData = annResp?.ok ? await annResp.json() : null;
      const blindData = blindResp?.ok ? await blindResp.json() : null;
      await hydrateProBovedaStudyCalibration({
        slotEl: proBovedaSlot,
        state: { book: "GEN", chapter: 1, verse: 1, lang: langInput?.value || "es", uiLocale: activeDatosUiLocale },
        dataLayer: {
          loadAnnotationIndexReport: async () => annData,
          loadBlindCalibrationReport: async () => blindData,
        },
      });
    } catch {
      proBovedaSlot.textContent = activeDatosUiLocale === "en"
        ? "Calibration metrics available via /data/*.json."
        : "Métricas de calibración disponibles al consultar /data/*.json.";
    }
  }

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
        const gapRows = (Array.isArray(countriesDoc.top_priority_gaps) ? countriesDoc.top_priority_gaps : [])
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
        countryBlockHtml = `<section class="ek-mt-md"><h3 class="ek-h3">${esc(cTitle)}</h3><p class="ek-meta ek-m-0">${esc(cSummary)} · <a href="../data/country_noahs_ark.json" download>country_noahs_ark.json</a></p>${bridgeBadgeHtml}${gcBar ? `<div class="ek-row-wrap ek-mt-xs">${gcBar}</div>` : ""}${regTableHtml}<table class="ek-table"><thead><tr><th>ISO2</th><th>${isEn ? "Country" : "País"}</th><th>${isEn ? "Pop." : "Pob."}</th><th>${isEn ? "Status" : "Estado"}</th><th>${isEn ? "HRV Root Cause" : "Causa Raíz (HRV)"}</th><th>L1</th></tr></thead><tbody>${gapRows}</tbody></table></section>`;
      }
      ndRadarSlot.innerHTML = `<p class="ek-meta ek-m-0">${esc(headLabel)}</p><table class="ek-table"><thead><tr><th>#</th><th>ISO</th><th>L1</th><th>Puente T1</th></tr></thead><tbody>${rows}</tbody></table>${countryBlockHtml}`;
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
