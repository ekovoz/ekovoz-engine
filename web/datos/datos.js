// ============================================================================
// web/datos/datos.js — Portal Dedicado de Datos Abiertos, Censo 7,164 y Validador USFM/DOCX
// Decisión D7-WSH1 · SLICE-EKO-WSH1-10 · 0 KB en carga principal del lector
// ============================================================================

import { auditExternalFileClient } from "../mostrador/concordance_search.js";
import { formatIsoLangPillBadge } from "../mostrador/human_labels.js";
import {
  MASTER_CENSUS_SUMMARY,
  TALLER_CC0_ARTIFACTS,
  TIER3A_CONTINUUMS,
  validateAllEightLocksPda,
} from "../mostrador/mejorar_locks_pda.js";

function esc(val) {
  return String(val ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

const MATERIALIZED_TALLER_LANGS = new Set(["es", "en", "stp", "he", "grc"]);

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

export function renderCensusCard(censusData) {
  const census = censusData || MASTER_CENSUS_SUMMARY || {};
  const totalLangs = Number(census.total_living_languages ?? census.total_world_languages) || 7164;
  const totalSubclades = Number(census.total_phylogenetic_subclades ?? census.glottolog_subclades_total) || 380;
  const regions = Array.isArray(census.macro_regions_12)
    ? census.macro_regions_12
    : Array.isArray(census.regions)
      ? census.regions
      : [];
  const tiers = [
    { label: "Tier 0 · Hebreo / Griego", count: 2 },
    { label: "Tier 1 · Biblia completa (66)", count: 1020 },
    { label: "Tier 2 · NT + AT en revisión", count: 1550 },
    { label: "Tiers 3–4 · Porciones y guía oral", count: 4594 },
  ];

  const tiersHtml = tiers
    .map((t) => `<span class="workshop-info-badge"><strong>${esc(t.label)}:</strong> ${Number(t.count).toLocaleString("en-US")}</span>`)
    .join(" ");

  const regionsHtml = regions
    .slice(0, 12)
    .map((r, idx) => {
      const id = r.id || `R${String(r.macro_region_id ?? idx + 1).padStart(2, "0")}`;
      const name = r.region_name_es || r.name || id;
      const langs = Number(r.total_languages ?? r.languages ?? 0);
      return `<span class="workshop-info-badge"><strong>${esc(id)}:</strong> ${esc(name)} (${langs})</span>`;
    })
    .join(" ");

  return (
    `<div class="ek-row-between"><strong>🌍 Relación Maestra Universal (${totalLangs.toLocaleString("en-US")} Lenguas · 12 Regiones)</strong>` +
    `<span class="workshop-info-badge">${totalSubclades} subclados Glottolog</span></div>` +
    `<div class="ek-row-wrap">${tiersHtml}</div>` +
    (regionsHtml ? `<div class="ek-row-wrap">${regionsHtml}</div>` : "")
  );
}

function renderCc0Links(langCode) {
  const host = document.getElementById("datosCc0LinksList");
  if (!host) return;
  host.innerHTML = TALLER_CC0_ARTIFACTS.map((art) => {
    const spec = buildArtifactDownloadSpec(langCode, art);
    return `<a class="uls-chip workshop-chip-btn" href="${esc(spec.href)}" download="${esc(spec.downloadName)}">${esc(art.label)}</a>`;
  }).join(" ");
}

function renderRelatedLanguages() {
  const host = document.getElementById("datosRelatedLangsHost");
  if (!host) return;
  const rows = TIER3A_CONTINUUMS.map(
    (p) =>
      `<span class="workshop-info-badge">${formatIsoLangPillBadge(p.donor_lang, `→ ${p.target_lang}`)} (${esc(p.sample_projected_cognates)})</span>`,
  ).join(" ");
  host.innerHTML = `<strong class="ek-title-sm">🌐 Lenguas cercanas y cognados compartidos</strong><div class="ek-row-wrap">${rows}</div>`;
}

async function bootDatosPortal() {
  const censusHost = document.getElementById("datosCensusHost");
  let censusJson = null;
  try {
    const resp = await fetch("../data/master_census_summary.json", { cache: "no-store" });
    if (resp.ok) censusJson = await resp.json();
  } catch {
    censusJson = null;
  }
  if (censusHost) censusHost.innerHTML = renderCensusCard(censusJson);

  const langInput = document.getElementById("datosLangInput");
  renderCc0Links(langInput?.value || "es");
  langInput?.addEventListener("input", () => renderCc0Links(langInput.value));

  renderRelatedLanguages();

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
        outEl.textContent = `⛔ Error leyendo archivo: ${err?.message || "desconocido"}`;
      }
    }
  });

  runBtn?.addEventListener("click", () => {
    const text = String(draftInput?.value || "").trim();
    if (!outEl) return;
    outEl.hidden = false;
    if (!text) {
      outEl.textContent = "Escribe o carga un borrador .usfm/.txt/.docx primero.";
      return;
    }
    const res = validateAllEightLocksPda({ oldSurface: text, newSurface: text });
    const passedCount = res.locks.filter((l) => l.passed).length;
    const badges = res.locks
      .map((lk) => `<span class="workshop-info-badge">${lk.passed ? "✅" : "⛔"} ${esc(lk.label)}</span>`)
      .join(" ");
    outEl.innerHTML = `<strong>Resultado: ${passedCount}/${res.locks.length} controles aprobados</strong><div class="ek-row-wrap ek-mt-xs">${badges}</div>`;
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
        state: { book: "GEN", chapter: 1, verse: 1, lang: langInput?.value || "es", uiLocale: "es" },
        dataLayer: {
          loadAnnotationIndexReport: async () => annData,
          loadBlindCalibrationReport: async () => blindData,
        },
      });
    } catch {
      proBovedaSlot.textContent = "Métricas de calibración disponibles al consultar /data/*.json.";
    }
  }
}

if (typeof document !== "undefined") {
  bootDatosPortal().catch(() => {});
}
