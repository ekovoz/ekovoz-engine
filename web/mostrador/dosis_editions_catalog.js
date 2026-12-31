import { BIBLE_CONSTANTS } from "../bible_constants.js";
import { svgIcon } from "./bridge_and_chapter.js";
import {
  FIELD_PDFS_REGISTRY,
  buildRelativePdfAssetUrl,
  CANONICAL_14_PLUS_2_EDITIONS_CATALOG,
  CANONICAL_9_TOML_PROFILES,
  CANONICAL_14_PRINT_PROFILES,
  CANONICAL_12_BRANCH_PROFILES,
  computeMultiSignatureImposition,
  CANONICAL_80_BLOCKS_CATALOG,
  POCKET_REFUGE_4_SHEETS_SPEC,
  CANONICAL_16_TYPOLOGY_PROFILES,
  resolveCanonicalBlockCode,
} from "./dosis_profiles_and_fonts.js";
import { effectiveThreatClassWeb, stealthNeutralFilenameWeb } from "./dosis.js";
import { humanizeUiCopy } from "./i18n.js";

// --- [dosis_editions_catalog.js] ---
// ============================================================================
// web/mostrador/dosis_editions_catalog.js — Hidratación, Geometría, Imposición y
// Transductor Braille sobre esquema puro L0 (`dosis_profiles_schema.js`).
// Extraído de dosis.js (SLICE-V2R-05 / SLICE-EKO-V2LC-B02 · 0 ciclos TDZ · 0 Object.freeze)
// ============================================================================

const EDITORIAL_PROFILE_PRIMARY_KEY_ALIASES = Object.freeze({
  "one-column-reading": "01_1col_lectura",
  "1col-reading": "01_1col_lectura",
  "1col-a4": "01_1col_lectura",
  "1col-letter": "01_1col_lectura",
  "two-column-bible": "02_2col_pastoral",
  "2col-pastoral": "02_2col_pastoral",
  "2col-letter": "02_2col_pastoral",
  "2col-a4": "02_2col_pastoral",
  "three-column-compact": "03_3col_compacta",
  "3col-compact": "03_3col_compacta",
  "3col-a4": "03_3col_compacta",
  "3col-letter": "03_3col_compacta",
  "large-print": "04_1col_letra_grande",
  "1col-large-print": "04_1col_letra_grande",
  "intergenerational-parallel": "05_interlineal_estudio",
  "interlinear-study": "05_interlineal_estudio",
  "bilingual-parallel": "06_bilingue_paralela",
  "field-review-workbook": "07_cuaderno_5lineas_apaisado",
  "field-notebook-5line": "07_cuaderno_5lineas_apaisado",
  "booklet-pocket": "08_bolsillo_misionero",
  "papel": "09_atril_liturgico",
  "pulpit-folio": "09_atril_liturgico",
  "standard-1col": "10_evangelio_14_pericopas",
  "gospel-14-pericopes": "10_evangelio_14_pericopas",
  "mobile-9x16": "12_dislexia_espaciado_amplio",
  "dyslexia-wide": "12_dislexia_espaciado_amplio",
  "compact-2col": "13_contraste_extremo_baja_vision",
  "low-vision-contrast": "13_contraste_extremo_baja_vision",
  "ultra-compact-3col": "14_pliego_mural_comunitario",
  "mural-sheet-a3": "14_pliego_mural_comunitario",
});

export function hydrateEditorialProfiles(artifact) {
  if (!artifact || typeof artifact !== "object") return false;
  const rawPrint = Array.isArray(artifact.print_profiles_14) && artifact.print_profiles_14.length > 0
    ? artifact.print_profiles_14
    : Array.isArray(artifact.print_profiles) && artifact.print_profiles.length > 0
      ? artifact.print_profiles
      : null;
  if (rawPrint) {
    // D5-V2G (DEBRIS-V2G-10 erradicado): Hidratar estrictamente por llave primaria `id` canónica (`01_..14_`),
    // prohibiendo sobrescribir por posición alfabética (`bilingual-parallel`, `booklet-pocket`, ...).
    const indexByCanonicalId = new Map(
      CANONICAL_14_PRINT_PROFILES.map((item, idx) => [item.id, idx]),
    );
    for (const p of rawPrint) {
      if (!p || typeof p !== "object") continue;
      const rawId = String(p.id || "").trim();
      const canonicalId = EDITORIAL_PROFILE_PRIMARY_KEY_ALIASES[rawId] || rawId;
      const slotIdx = indexByCanonicalId.get(canonicalId);
      if (slotIdx === undefined) continue;
      const prev = CANONICAL_14_PRINT_PROFILES[slotIdx];
      const parsedTypography = p.parsed?.typography || p.parsed?.layout || p.parsed || {};
      const nextCols = Number(p.columns ?? parsedTypography.columns ?? parsedTypography.default_columns ?? prev.columns ?? 2);
      const nextFontPt = Number(p.fontPt ?? p.font_size_pt ?? parsedTypography.font_size_pt ?? parsedTypography.default_font_size_pt ?? prev.fontPt ?? 9.5);
      const nextLeading = Number(p.leadingRatio ?? p.leading_ratio ?? parsedTypography.leading_ratio ?? parsedTypography.line_height_ratio ?? prev.leadingRatio ?? 1.35);
      const nextPaper = p.paperSize || p.paper_size || parsedTypography.paper_size || parsedTypography.paper || prev.paperSize || "A4";
      CANONICAL_14_PRINT_PROFILES[slotIdx] = {
        ...prev,
        ...p,
        id: canonicalId,
        tomlPath: p.tomlPath || p.toml_path || prev.tomlPath || `obras/biblia/profiles/${canonicalId}.toml`,
        columns: nextCols,
        fontPt: nextFontPt,
        leadingRatio: nextLeading,
        paperSize: nextPaper,
      };
    }
    CANONICAL_9_TOML_PROFILES.length = 0;
    const rawToml9 = Array.isArray(artifact.canonical_9_toml_profiles)
      ? artifact.canonical_9_toml_profiles
      : [];
    const toml9ById = new Map();
    for (const item of rawToml9) {
      if (item && typeof item === "object") {
        const rawId = String(item.id || "").trim();
        toml9ById.set(EDITORIAL_PROFILE_PRIMARY_KEY_ALIASES[rawId] || rawId, item);
      }
    }
    for (const p of CANONICAL_14_PRINT_PROFILES.slice(0, 9)) {
      const extra9 = toml9ById.get(p.id);
      CANONICAL_9_TOML_PROFILES.push(
        extra9
          ? {
            ...extra9,
            ...p,
            id: p.id,
            columns: p.columns ?? extra9.columns,
            fontPt: p.fontPt ?? extra9.fontPt,
            paperSize: p.paperSize || extra9.paperSize,
          }
          : p,
      );
    }
  }
  if (Array.isArray(artifact.canonical_9_plus_2_editions) && artifact.canonical_9_plus_2_editions.length >= 15) {
    const prevEdById = new Map(CANONICAL_14_PLUS_2_EDITIONS_CATALOG.map((item) => [item.id, item]));
    CANONICAL_14_PLUS_2_EDITIONS_CATALOG.length = 0;
    for (const ed of artifact.canonical_9_plus_2_editions) {
      if (!ed || ed.id === "11_braille_nemeth_b70") continue;
      CANONICAL_14_PLUS_2_EDITIONS_CATALOG.push({
        ...(prevEdById.get(ed.id) || {}),
        ...ed,
      });
    }
  }
  if (artifact.pocket_refuge_4_sheets_spec && typeof artifact.pocket_refuge_4_sheets_spec === "object") {
    Object.assign(POCKET_REFUGE_4_SHEETS_SPEC, artifact.pocket_refuge_4_sheets_spec);
  }
  if (artifact.field_pdfs && typeof artifact.field_pdfs === "object") {
    for (const [fKey, fVal] of Object.entries(artifact.field_pdfs)) {
      if (fVal && typeof fVal === "object") {
        FIELD_PDFS_REGISTRY[fKey] = {
          bytes: Number(fVal.bytes) || FIELD_PDFS_REGISTRY[fKey]?.bytes || 0,
          path: String(fVal.path || FIELD_PDFS_REGISTRY[fKey]?.path || ""),
        };
      }
    }
  }
  const rawBranches = Array.isArray(artifact.branch_profiles_12) && artifact.branch_profiles_12.length > 0
    ? artifact.branch_profiles_12
    : Array.isArray(artifact.branch_profiles) && artifact.branch_profiles.length > 0
      ? artifact.branch_profiles
      : null;
  if (rawBranches) {
    const prevBrById = new Map(CANONICAL_12_BRANCH_PROFILES.map((item) => [item.id, item]));
    CANONICAL_12_BRANCH_PROFILES.length = 0;
    for (const bp of rawBranches) {
      const prev = prevBrById.get(bp.id) || {};
      CANONICAL_12_BRANCH_PROFILES.push({
        ...prev,
        ...bp,
        tomlPath: (bp.tomlPath || bp.toml_path || "").replace("obras/biblia/profiles/G_", "obras/biblia/perfiles_ramas/G_") || prev.tomlPath || `obras/biblia/perfiles_ramas/${bp.id}.toml`,
      });
    }
  }
  const rawTypology = Array.isArray(artifact.typology_profiles_16) && artifact.typology_profiles_16.length > 0
    ? artifact.typology_profiles_16.filter((tp) => tp.id !== "swa_typology").slice(0, 16)
    : null;
  if (rawTypology) {
    CANONICAL_16_TYPOLOGY_PROFILES.length = 0;
    for (const tp of rawTypology) {
      const data = tp.data || tp;
      CANONICAL_16_TYPOLOGY_PROFILES.push({
        id: tp.id || `${data.lang_code || "es"}_typology`,
        ...data,
      });
    }
  }
  const rawBlocks = Array.isArray(artifact.canonical_80_blocks_catalog) && artifact.canonical_80_blocks_catalog.length === 80
    ? artifact.canonical_80_blocks_catalog
    : Array.isArray(artifact.blocks_80) && artifact.blocks_80.length === 80
      ? artifact.blocks_80
      : null;
  if (rawBlocks) {
    const blkAliases = { EZE: "EZK", JOE: "JOL", NAH: "NAM", PHI: "PHP", SOL: "SNG" };
    const normBk = (b) => {
      const up = String(b || "").trim().toUpperCase();
      return blkAliases[up] || up;
    };
    CANONICAL_80_BLOCKS_CATALOG.length = 0;
    for (const blk of rawBlocks) {
      const [srBk, srCh] = String(blk.startRef || "GEN.1").split(".");
      const [erBk, erCh] = String(blk.endRef || "GEN.15").split(".");
      const startBook = normBk(blk.startBook || srBk);
      const startChapter = Number(blk.startChapter || srCh) || 1;
      const endBook = normBk(blk.endBook || erBk);
      const endChapter = Number(blk.endChapter || erCh) || 15;
      CANONICAL_80_BLOCKS_CATALOG.push({
        ...blk,
        startBook,
        startChapter,
        endBook,
        endChapter,
        startRef: `${startBook}.${startChapter}`,
        endRef: `${endBook}.${endChapter}`,
      });
    }
  }
  return true;
}

export function renderBranchAndTypologyInspectorHtml({
  lang = "es",
  activeBranchId = "",
  activeTypologyId = "",
  uiLocale = "es",
} = {}) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const cleanLang = String(lang || "es").toLowerCase().split("-")[0];
  const branches = CANONICAL_12_BRANCH_PROFILES;
  const typologies = CANONICAL_16_TYPOLOGY_PROFILES;

  const matchedBranch =
    branches.find((b) => b.id === activeBranchId) ||
    branches.find((b) => Array.isArray(b.parsed?.anchor_languages) && b.parsed.anchor_languages.includes(cleanLang)) ||
    branches[0] ||
    { id: "G_01_latin_extended", tomlPath: "obras/biblia/perfiles_ramas/G_01_latin_extended.toml" };

  const matchedTypology =
    typologies.find((t) => t.id === activeTypologyId) ||
    typologies.find((t) => t.lang_code === cleanLang) ||
    typologies[0] ||
    { id: "es_typology", lang_code: "es", word_order: "Vso", family_subclade: "Indo-European::Romance-Iberian" };

  const clampOptionLabel = (txt, maxLen = 24) => {
    const clean = String(txt || "").trim();
    return clean.length > maxLen ? `${clean.slice(0, maxLen - 1).trimEnd()}…` : clean;
  };
  const branchOptions = branches
    .map((b, idx) => {
      const sel = b.id === matchedBranch.id ? " selected" : "";
      const rawName = String(b.parsed?.name_es || b.id).replace(/^G_\d+_/i, "").replace(/_/g, " ");
      const gCode = `G_${String(idx + 1).padStart(2, "0")}`;
      const shortLabel = clampOptionLabel(`${gCode} · ${rawName}`, 24);
      return `<option value="${b.id}"${sel}>${shortLabel}</option>`;
    })
    .join("");

  const typologyOptions = typologies
    .map((t) => {
      const sel = t.id === matchedTypology.id ? " selected" : "";
      const leaf = String(t.family_subclade || "").split("::").pop() || "";
      const isoUp = String(t.lang_code || "").toUpperCase();
      const shortTypo = clampOptionLabel(`${isoUp} · ${t.word_order}${leaf ? ` · ${leaf}` : ""}`, 24);
      return `<option value="${t.id}"${sel}>${shortTypo}</option>`;
    })
    .join("");

  const bParsed = matchedBranch.parsed || {};
  const specimenOrder = matchedTypology.word_order || bParsed.word_order || "SVO";
  const specimenCopula = matchedTypology.copula_affirmative || "es / is";
  const specimenNeg = matchedTypology.negation_preverbal || "no / not";
  const specimenClause =
    String(specimenOrder).toUpperCase().startsWith("VSO")
      ? `[V: Creó] [S: Dios] [O: los cielos y la tierra] · Cópula=${specimenCopula} · Neg=${specimenNeg}`
      : String(specimenOrder).toUpperCase().startsWith("SOV")
        ? `[S: Dios] [O: los cielos y la tierra] [V: creó] · Cópula=${specimenCopula} · Neg=${specimenNeg}`
        : `[S: Dios] [V: creó] [O: los cielos y la tierra] · Cópula=${specimenCopula} · Neg=${specimenNeg}`;
  return (
    `<div id="bibleBranchAndTypologyInspector" class="branch-typology-inspector-card" data-branch-count="${branches.length}" data-typology-count="${typologies.length}" data-active-branch="${matchedBranch.id}" data-active-typology="${matchedTypology.id}">` +
    `<div class="ek-bold ek-mb-sm">${svgIcon("compass", { size: 15 })} ${isEn ? "Script & Typography Adjustment" : "Ajuste automático por escritura y formato"}</div>` +
    `<div class="ek-row-wrap ek-mb-sm">` +
    `<label>${isEn ? "Script family" : "Escritura"}: <select id="branchProfileSelect" aria-label="${isEn ? "Script family" : "Familia de escritura"}">${branchOptions}</select></label>` +
    `<label>${isEn ? "Editorial style" : "Formato"}: <select id="typologySheetSelect" aria-label="${isEn ? "Editorial layout format" : "Formato de maquetación"}">${typologyOptions}</select></label>` +
    `</div>` +
    `<div class="ek-row-wrap ek-text-secondary">` +
    `<span class="uls-chip ek-badge-compact" data-branch-meta="${matchedBranch.id}">${isEn ? "Branch" : "Rama"}: <strong>${bParsed.name_es || matchedBranch.id}</strong> · ${isEn ? "Order" : "Orden"}=${bParsed.word_order || "SVO"} · ${isEn ? "Morphology" : "Morfología"}=${bParsed.morphology || "FUSIONAL"} · ${isEn ? "Alignment" : "Alineamiento"}=${bParsed.alignment || "NOM_ACC"}</span>` +
    `<span class="uls-chip ek-badge-compact" data-typology-meta="${matchedTypology.id}">${isEn ? "Typology" : "Tipología"}: <strong>${matchedTypology.lang_code}</strong> · ${isEn ? "Order" : "Orden"}=${matchedTypology.word_order} · ${isEn ? "Clade" : "Clade"}=${matchedTypology.family_subclade} · ${isEn ? "Copula" : "Cópula"}=${matchedTypology.copula_affirmative || "∅"} · ${isEn ? "Negation" : "Negación"}=${matchedTypology.negation_preverbal || "∅"}</span>` +
    `</div>` +
    `<div id="branchTypologyLiveSpecimen" data-live-specimen-branch="${matchedBranch.id}" data-live-specimen-typology="${matchedTypology.id}" data-live-specimen-order="${specimenOrder}">` +
    `<strong>${svgIcon("search", { size: 14 })} ${isEn ? `Live Morphosyntactic & Typographic Specimen (${matchedBranch.id} · ${matchedTypology.id}):` : `Especimen Morfosintáctico y Tipográfico en Vivo (${matchedBranch.id} · ${matchedTypology.id}):`}</strong> ` +
    `<code>${specimenClause}</code>` +
    `</div>` +
    `</div>`
  );
}

export function renderMultiSignatureAndPocketRefugeHtml({
  totalPages = 160,
  activeBlockNumber = 1,
  dir = "ltr",
  uiLocale = "es",
} = {}) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const multiSig = computeMultiSignatureImposition({ totalPages, dir });
  const blkIndex = Math.max(1, Math.min(80, Number(activeBlockNumber) || 1)) - 1;
  const blk = CANONICAL_80_BLOCKS_CATALOG[blkIndex] || CANONICAL_80_BLOCKS_CATALOG[0];

  const sigRows = multiSig.signatures
    .slice(0, 5)
    .map(
      (s) =>
        `<span class="uls-chip ek-badge-compact" data-signature-code="${s.signatureCode}">${s.signatureCode} (p.${s.startPage}–${s.endPage} · creep ${s.maxCreepMm}mm · ${isEn ? "mark" : "marca"} Y=${s.steppedCollationMarkYMm}mm)</span>`,
    )
    .join(" ");

  const blockOptionsHtml = CANONICAL_80_BLOCKS_CATALOG.map((item) => {
    const sel = item.blockNumber === blk.blockNumber ? " selected" : "";
    return `<option value="${item.blockNumber}"${sel}>${item.blockId} · ${item.rangeLabel} (${item.testament})</option>`;
  }).join("");

  return (
    `<div class="multi-signature-imposition-card" data-multi-signature="true" data-signature-count="${multiSig.signatureCount}" data-max-creep-mm="${multiSig.maxCreepMm}" data-kl-divergence="${POCKET_REFUGE_4_SHEETS_SPEC.klDivergence}">` +
    `<div class="ek-bold ek-mb-sm">${svgIcon("print", { size: 15 })} ${isEn ? `4n Multi-Signature Imposition (${multiSig.summary})` : `Imposición Multi-Pliego 4n (${multiSig.summary})`}</div>` +
    `<div class="ek-row-wrap ek-mb-sm">${sigRows}</div>` +
    `<div class="ek-row-wrap ek-mb-sm">` +
    `<label for="canonicalBlockSelect" class="ek-semibold">${isEn ? "Explore 80 booklets:" : "Explorar 80 cuadernillos:"}</label>` +
    `<select id="canonicalBlockSelect" data-action="select-canonical-block" aria-label="${isEn ? "Select Canonical Block (1 to 80)" : "Seleccionar Bloque Canónico (1 a 80)"}">${blockOptionsHtml}</select>` +
    `</div>` +
    `<div class="ek-row-between ek-text-secondary">` +
    `<span data-active-field-block="${blk.blockId}">${svgIcon("book", { size: 14 })} ${isEn ? "Active block" : "Bloque activo"}: <strong>${blk.blockId}</strong> (${blk.rangeLabel} · ${blk.title})</span>` +
    `<span data-pocket-refuge="refugio_4_hojas">${svgIcon("shield", { size: 14 })} ${isEn ? `4-Sheet Pocket Refuge (16 pp · D_KL = ${POCKET_REFUGE_4_SHEETS_SPEC.klDivergence.toFixed(1)})` : `Refugio 4 Hojas (16 págs · D_KL = ${POCKET_REFUGE_4_SHEETS_SPEC.klDivergence.toFixed(1)})`}</span>` +
    `</div>` +
    `</div>`
  );
}

export function resolveEditionGeometrySpec(profileId = "02_2col_pastoral", paperFormat = "a4") {
  const cleanId = String(profileId || "02_2col_pastoral").trim();
  const numPrefix = cleanId.match(/^(\d{2})_/)?.[1] || "";
  const exactIdx = CANONICAL_14_PRINT_PROFILES.findIndex((p) => p && p.id === cleanId);
  const prefixIdx = numPrefix
    ? CANONICAL_14_PRINT_PROFILES.findIndex((p) => p && String(p.id || "").startsWith(`${numPrefix}_`))
    : -1;
  const fallbackIdx = numPrefix ? Math.max(0, Math.min(13, parseInt(numPrefix, 10) - 1)) : 1;
  const resolvedIdx = exactIdx >= 0 ? exactIdx : prefixIdx >= 0 ? prefixIdx : fallbackIdx;
  const found =
    CANONICAL_14_PRINT_PROFILES[resolvedIdx] ||
    CANONICAL_14_PRINT_PROFILES[1] ||
    CANONICAL_14_PRINT_PROFILES[0];
  const resolvedPrefix =
    numPrefix ||
    String(found?.id || cleanId).match(/^(\d{2})_/)?.[1] ||
    String(resolvedIdx + 1).padStart(2, "0");
  const callerPaper = String(paperFormat || "").trim().toLowerCase();
  const basePaper = String(found?.paperSize || "A4");
  const isBaseStdPaper = /^(?:a4|letter|us-letter)$/i.test(basePaper);
  const paperSize =
    isBaseStdPaper && (callerPaper === "letter" || callerPaper === "us-letter" || callerPaper === "a4")
      ? callerPaper.includes("letter")
        ? "Letter"
        : "A4"
      : resolvedPrefix === "01"
        ? "A4"
        : resolvedPrefix === "02"
          ? "Letter"
          : String(found?.paperSize || paperFormat || "A4");
  const editionDir =
    resolvedPrefix === "01"
      ? "2col-a4"
      : resolvedPrefix === "02"
        ? "2col-letter"
        : paperSize.toLowerCase().includes("letter")
          ? "2col-letter"
          : "2col-a4";
  const prefixSampleBlockMap = {
    "01": null,
    "02": null,
    "03": "B03",
    "04": "B04",
    "05": "B05",
    "06": "B06",
    "07": "B07",
    "08": "B01",
    "09": "B09",
    "10": "B65",
    "11": "B11",
    "12": "B12",
    "13": "B13",
    "14": "B14",
  };
  const defaultColsByPrefix = {
    "01": 1, "02": 2, "03": 3, "04": 1, "05": 1, "06": 2, "07": 1,
    "08": 2, "09": 2, "10": 2, "11": 1, "12": 1, "13": 1, "14": 3,
  };
  const defaultFontByPrefix = {
    "01": 10.5, "02": 9.5, "03": 8.0, "04": 13.5, "05": 9.0, "06": 9.5, "07": 10.0,
    "08": 8.5, "09": 12.0, "10": 10.0, "11": 16.0, "12": 12.5, "13": 18.0, "14": 11.0,
  };
  const usePrefixDefaults = Boolean(numPrefix && exactIdx < 0 && prefixIdx < 0);
  const isExplicitSingleColumnVariant =
    exactIdx < 0 && /1col|lectura|braille|baja_vision|pulpito|pliego_mural|interlineal/i.test(cleanId);
  return {
    profileId: exactIdx < 0 && numPrefix ? cleanId : found.id,
    columns: isExplicitSingleColumnVariant
      ? 1
      : usePrefixDefaults
        ? defaultColsByPrefix[resolvedPrefix] || 2
        : Number(found.columns) || defaultColsByPrefix[resolvedPrefix] || 2,
    fontPt: usePrefixDefaults
      ? defaultFontByPrefix[resolvedPrefix] || 9.5
      : Number(found.fontPt) || defaultFontByPrefix[resolvedPrefix] || 9.5,
    leadingRatio: Number(found.leadingRatio) || 1.35,
    gutterMm: Number(found.gutterMm) || 20.0,
    paperSize,
    editionDir,
    impositionMode: String(found.impositionMode || "single_sheet_20mm"),
    tomlPath: String(found.tomlPath || `obras/biblia/profiles/${found.id}.toml`),
    sampleBlockId:
      resolvedPrefix in prefixSampleBlockMap ? prefixSampleBlockMap[resolvedPrefix] : null,
  };
}

export function resolvePrintEditionPdfAssetUrl(
  profileId = "02_2col_pastoral",
  lang = "es",
  paper = "a4",
  blockId = null,
  manifestFallbackPath = null,
) {
  const id = String(profileId || "02_2col_pastoral").trim();
  if (id.includes("refugio_4_hojas")) {
    return "obras/biblia/campo/refugio_4_hojas.pdf";
  }
  if (id.includes("checklist_80_bloques")) {
    return "obras/biblia/campo/checklist_80_bloques.pdf";
  }
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  const spec = resolveEditionGeometrySpec(id, paper);
  const editionDir = spec.editionDir;
  const chosenBlock =
    blockId && /^B\d{2}$/i.test(String(blockId)) && String(blockId).toUpperCase() !== "B01"
      ? String(blockId).toUpperCase()
      : spec.sampleBlockId || "FULL";
  if (manifestFallbackPath) {
    return buildRelativePdfAssetUrl(manifestFallbackPath);
  }
  return `mostrador/tanda_print_worker.js?lang=${encodeURIComponent(cleanLang)}&edition=${encodeURIComponent(editionDir)}&id=${encodeURIComponent(id)}&cols=${spec.columns}&font=${spec.fontPt}pt&block=${encodeURIComponent(chosenBlock)}`;
}

/** Calcula en tiempo real el presupuesto tipográfico Kindle / Impresión. */
export function computeKindlePrintBudget({
  fontPt = 9.5,
  columns = 2,
  orientation = "portrait",
  paper = "A4",
  script = "Latn",
  uiLocale = "es",
} = {}) {
  const cleanPt = Math.max(7.0, Math.min(18.0, Number(fontPt) || 9.5));
  const reqCols = Math.max(1, Math.min(3, Number(columns) || 2));
  const isLandscape = String(orientation || "portrait").toLowerCase() === "landscape";
  const cleanOrientation = isLandscape ? "Landscape" : "Portrait";
  const isEs = String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const orientLabel = isEs ? (isLandscape ? "Horizontal" : "Vertical") : cleanOrientation;
  const rawPaperUpper = String(paper || "A4").toUpperCase();
  const cleanPaper = rawPaperUpper.includes("A3")
    ? "A3"
    : rawPaperUpper.includes("FOLIO") || rawPaperUpper.includes("OFICIO")
      ? "Folio"
      : rawPaperUpper.includes("B70") || rawPaperUpper.includes("BRAILLE")
        ? "B70"
        : rawPaperUpper.includes("LETTER") || rawPaperUpper.includes("CARTA")
          ? "Letter"
          : "A4";
  const isComplexScript = /^(Tibt|Arab|Hebr|Deva)$/i.test(String(script || "Latn"));

  const effectiveColumns = reqCols === 3 && (cleanPt >= 11.0 && cleanPaper !== "A3" || isComplexScript) ? 2 : reqCols;
  const baseWidthPt =
    cleanPaper === "A3"
      ? 842
      : cleanPaper === "B70"
        ? 794
        : cleanPaper === "Folio" || cleanPaper === "Letter"
          ? 612
          : 595;
  const baseHeightPt =
    cleanPaper === "A3"
      ? 1191
      : cleanPaper === "B70"
        ? 828
        : cleanPaper === "Folio"
          ? 936
          : cleanPaper === "Letter"
            ? 792
            : 842;
  const pageWidthPt = cleanOrientation === "Landscape" ? baseHeightPt : baseWidthPt;
  const printableWidthPt = pageWidthPt - 72 - (effectiveColumns - 1) * 18;
  const colWidthPt = printableWidthPt / effectiveColumns;
  const cpl = Math.max(24, Math.min(92, Math.round(colWidthPt / (cleanPt * 0.52))));
  const basePages = 1180;
  const scaleFactor = Math.pow(cleanPt / 9.5, 1.65) * (2 / effectiveColumns);
  const estimatedPages = Math.max(420, Math.round(basePages * scaleFactor));
  const clampedNote = effectiveColumns !== reqCols ? ` [clamp ${reqCols}→${effectiveColumns} col]` : "";
  const pagesUnit = isEs ? "págs" : "pp";
  const summaryText = `${cleanPt.toFixed(1).replace(/\.0$/, "")}pt · ${effectiveColumns} col · ${orientLabel} · ${cleanPaper} (${cpl} cpl · ~${estimatedPages} ${pagesUnit})${clampedNote}`;

  return {
    fontPt: cleanPt,
    requestedColumns: reqCols,
    effectiveColumns,
    orientation: cleanOrientation,
    paper: cleanPaper,
    cpl,
    estimatedPages,
    clamped: effectiveColumns !== reqCols,
    summaryText,
  };
}

export function computeFoliationLayout({
  mode = "saddle_stitch",
  paper = "A4",
  pageCount = 16,
  dir = "ltr",
} = {}) {
  const cleanMode = mode === "single_sheet_20mm" ? "single_sheet_20mm" : "saddle_stitch";
  const cleanPaper = String(paper || "A4").toUpperCase() === "LETTER" ? "Letter" : "A4";
  const isRtl = String(dir || "ltr").toLowerCase() === "rtl";
  const paddedPages = Math.max(4, Math.ceil((Number(pageCount) || 16) / 4) * 4);

  if (cleanMode === "single_sheet_20mm") {
    return {
      mode: "single_sheet_20mm",
      paper: cleanPaper,
      dir: isRtl ? "rtl" : "ltr",
      bindingMarginMm: 20.0,
      outerMarginMm: 12.0,
      bindingEdge: isRtl ? "right" : "left",
      punchHoleDiameterMm: 4.0,
      punchHoleSpacingIso838Mm: 80.0,
      lichtenbergAspectRatio: Number(Math.SQRT2.toFixed(4)),
      impositionOrder: Array.from({ length: paddedPages }, (_, i) => i + 1),
      summary: `Hoja Suelta · Margen ${isRtl ? "derecho (RTL)" : "izquierdo"} 20.0 mm + 2 perforaciones Ø 4.0 mm (ISO 838)`,
    };
  }

  const sheets = paddedPages / 4;
  const spreads = [];
  for (let s = 0; s < sheets; s += 1) {
    const outerLeft = paddedPages - 2 * s;
    const outerRight = 1 + 2 * s;
    const innerLeft = 2 + 2 * s;
    const innerRight = paddedPages - 1 - 2 * s;
    spreads.push(
      isRtl
        ? { sheet: s + 1, front: [outerRight, outerLeft], back: [innerRight, innerLeft] }
        : { sheet: s + 1, front: [outerLeft, outerRight], back: [innerLeft, innerRight] }
    );
  }

  return {
    mode: "saddle_stitch",
    paper: cleanPaper,
    dir: isRtl ? "rtl" : "ltr",
    spineGutterMm: 9.215,
    outerMarginMm: 10.5,
    bindingEdge: "center_fold",
    punchHoleDiameterMm: 0,
    lichtenbergAspectRatio: Number(Math.SQRT2.toFixed(4)),
    paddedPages,
    spreads,
    summary: `Pliego Saddle-Stitch 4n (${paddedPages} págs · Lomo Lichtenberg 9.215 mm · ${isRtl ? "Orden Polar RTL" : "Orden LTR"})`,
  };
}

export function renderImpositionAndLayoutPreviewHtml({
  mode = "imposition",
  paper = "A4",
  pageCount = 16,
  columns = 2,
  fontPt = 9.5,
  orientation = "portrait",
  dir = "ltr",
  uiLocale = "es",
} = {}) {
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const normPaper = String(paper || "A4").toLowerCase().includes("letter") ? "Letter" : "A4";
  const foliation = computeFoliationLayout({
    mode: mode === "layout" ? "single_sheet_20mm" : "saddle_stitch",
    paper: normPaper,
    pageCount,
    dir,
  });
  const imp = computeMultiSignatureImposition({
    totalPages: Math.max(16, Number(pageCount) || 16),
    maxSheetsPerSignature: 4,
    dir,
  });
  const budget = computeKindlePrintBudget({
    fontPt,
    columns,
    orientation,
    paper: normPaper,
    uiLocale,
  });
  const firstSpread =
    foliation.spreads && foliation.spreads[0]
      ? isEn
        ? `Front [${foliation.spreads[0].front.join(", ")}] · Back [${foliation.spreads[0].back.join(", ")}]`
        : `Frente [${foliation.spreads[0].front.join(", ")}] · Dorso [${foliation.spreads[0].back.join(", ")}]`
      : isEn
        ? "Spread [16, 1] / [2, 15]"
        : "Pliego [16, 1] / [2, 15]";
  const titleText =
    mode === "layout"
      ? isEn
        ? "A4/Letter Geometry Verified (INV-EKO-TYP-003)"
        : "Geometría A4/Carta Verificada (INV-EKO-TYP-003)"
      : isEn
        ? "Saddle-Stitch 4n Booklet Imposition Ready to Fold"
        : "Imposición Saddle-Stitch 4n Lista para Doblar";
  const detailText = isEn
    ? `Paper: ${normPaper} · ${budget.summaryText} · ${firstSpread} · Spine √2=${foliation.spineGutterMm || 9.215} mm · Binder margin=${foliation.bindingMarginMm || 20.0} mm (Ø ${foliation.punchHoleDiameterMm || 4.0} mm) · Max creep=${imp.maxCreepMm} mm`
    : `Papel: ${normPaper} · ${budget.summaryText} · ${firstSpread} · Lomo √2=${foliation.spineGutterMm || 9.215} mm · Margen perforado=${foliation.bindingMarginMm || 20.0} mm (Ø ${foliation.punchHoleDiameterMm || 4.0} mm) · Creep máx=${imp.maxCreepMm} mm`;

  return (
    `<div class="imposition-booklet-preview-card" ` +
    `data-print-preview-mode="${mode}" ` +
    `data-orientation="${budget.orientation.toLowerCase()}" ` +
    `data-paper="${normPaper}" ` +
    `data-spine-gutter-mm="${foliation.spineGutterMm || 9.215}" ` +
    `data-binding-margin-mm="${foliation.bindingMarginMm || 20.0}" ` +
    `data-creep-mm="${imp.maxCreepMm}">` +
    `<strong>${titleText}</strong>` +
    `<span>${detailText}</span>` +
    `</div>`
  );
}

export function formatCanonical80BlocksChecklistEntries(lang = "es") {
  const isEn = !String(lang || "es").trim().toLowerCase().startsWith("es");
  return CANONICAL_80_BLOCKS_CATALOG.map((blk) => ({
    ref: blk.blockId,
    text: isEn
      ? `[ ] ${blk.shortCode} (${blk.testament}) · ${blk.rangeLabel} · ${blk.chaptersCount} ch · ${blk.pagesCount} pp`
      : `[ ] ${blk.shortCode} (${blk.testament}) · ${blk.rangeLabel} · ${blk.chaptersCount} caps · ${blk.pagesCount} págs`,
  }));
}

export function resolveNumericEditionId(profileIdOrMode = "02_2col_pastoral") {
  if (typeof profileIdOrMode === "number" && Number.isFinite(profileIdOrMode)) {
    const n = Math.trunc(profileIdOrMode);
    return n >= 1 && n <= 16 ? n : 0;
  }
  const clean = String(profileIdOrMode || "").trim();
  const numMatch = clean.match(/^(\d{2})_/);
  if (numMatch) {
    const n = parseInt(numMatch[1], 10);
    if (n >= 1 && n <= 16) return n;
  }
  const canonical = EDITORIAL_PROFILE_PRIMARY_KEY_ALIASES[clean] || "";
  const aliasMatch = canonical.match(/^(\d{2})_/);
  return aliasMatch ? parseInt(aliasMatch[1], 10) : 0;
}

/** Construye descriptor binario alineado de `16 B` (`EditionRenderSpec`) igual al kernel Rust/WASM (`D3-V2LE`). */
export function buildEditionRenderSpecBytes16(profileIdOrMode = 0, overrides = {}) {
  const edId = resolveNumericEditionId(profileIdOrMode);
  const presets = {
    1: { flags: 0x04, lead: 138, inner: 20, outer: 14, top: 16, tc: 0, font: 105, cols: 1, paper: 0x00, rw: 40, m: 0 },
    2: { flags: 0x04, lead: 134, inner: 20, outer: 14, top: 16, tc: 0, font: 95, cols: 2, paper: 0x01, rw: 40, m: 0 },
    3: { flags: 0x0c, lead: 124, inner: 16, outer: 10, top: 14, tc: 0, font: 80, cols: 3, paper: 0x00, rw: 35, m: 8 },
    4: { flags: 0x05, lead: 150, inner: 20, outer: 14, top: 18, tc: 0, font: 135, cols: 1, paper: 0x01, rw: 50, m: 0 },
    5: { flags: 0x44, lead: 152, inner: 20, outer: 14, top: 16, tc: 0, font: 90, cols: 1, paper: 0x00, rw: 45, m: 0 },
    6: { flags: 0x04, lead: 138, inner: 20, outer: 14, top: 16, tc: 0, font: 95, cols: 2, paper: 0x00, rw: 40, m: 0 },
    7: { flags: 0x45, lead: 175, inner: 20, outer: 15, top: 16, tc: 0, font: 100, cols: 1, paper: 0x80, rw: 80, m: 0 },
    8: { flags: 0x0c, lead: 128, inner: 14, outer: 10, top: 13, tc: 0, font: 85, cols: 2, paper: 0x00, rw: 40, m: 8 },
    9: { flags: 0x0c, lead: 144, inner: 20, outer: 14, top: 18, tc: 0, font: 120, cols: 2, paper: 0x03, rw: 50, m: 8 },
    10: { flags: 0x2c, lead: 136, inner: 18, outer: 12, top: 16, tc: 0, font: 100, cols: 2, paper: 0x00, rw: 40, m: 8 },
    11: { flags: 0x85, lead: 178, inner: 22, outer: 16, top: 18, tc: 0, font: 160, cols: 1, paper: 0x04, rw: 50, m: 0 },
    12: { flags: 0x15, lead: 155, inner: 20, outer: 16, top: 18, tc: 80, font: 125, cols: 1, paper: 0x01, rw: 45, m: 0 },
    13: { flags: 0x07, lead: 155, inner: 20, outer: 16, top: 18, tc: 0, font: 180, cols: 1, paper: 0x01, rw: 90, m: 0 },
    14: { flags: 0x0c, lead: 142, inner: 20, outer: 14, top: 18, tc: 0, font: 110, cols: 3, paper: 0x02, rw: 50, m: 8 },
    15: { flags: 0x04, lead: 138, inner: 20, outer: 14, top: 16, tc: 0, font: 95, cols: 2, paper: 0x00, rw: 40, m: 0 },
    16: { flags: 0x45, lead: 175, inner: 20, outer: 15, top: 16, tc: 0, font: 100, cols: 1, paper: 0x80, rw: 80, m: 0 },
  };
  const p = presets[edId] || { flags: 0, lead: 0, inner: 0, outer: 0, top: 0, tc: 0, font: 0, cols: 0, paper: 0, rw: 0, m: 0 };
  const buf = new Uint8Array(16);
  const dv = new DataView(buf.buffer);
  buf[0] = edId & 0xff;
  buf[1] = p.flags & 0xff;
  dv.setUint16(2, p.lead & 0xffff, true);
  buf[4] = p.inner & 0xff;
  buf[5] = p.outer & 0xff;
  buf[6] = p.top & 0xff;
  buf[7] = p.tc & 0xff;
  const rawFontTenths = overrides.fontTenthsPt ? Math.max(p.font, overrides.fontTenthsPt) : p.font;
  const effFontTenths = edId === 13 ? Math.max(180, rawFontTenths) : edId === 12 ? Math.max(125, rawFontTenths) : rawFontTenths;
  dv.setUint16(8, effFontTenths & 0xffff, true);
  buf[10] = (overrides.columns || p.cols) & 0xff;
  buf[11] = (edId === 11 ? 4 : overrides.paperCode !== undefined ? overrides.paperCode : p.paper) & 0xff;
  buf[12] = p.rw & 0xff;
  buf[13] = p.m & 0xff;
  const rawExt =
    overrides.extFlags !== undefined
      ? Number(overrides.extFlags)
      : (overrides.outlineBookmarks ? 1 : 0) | (overrides.knuthPlassStrict ? 2 : 0);
  buf[14] = rawExt & 0xff;
  return buf;
}

function escArchiveHtml(v) {
  return String(v ?? "").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}
export function renderArchiveFullEditionsSummaryHtml(archiveDoc = null, activeLang = "es", uiLocale = "es", { unwrapDetails = false } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const rawLang = String(activeLang || "es").trim() || "es";
  const cleanLang = rawLang.toLowerCase();
  let allEditions = [];
  let exact = null;
  if (Array.isArray(archiveDoc?.editions)) allEditions = archiveDoc.editions;
  else if (archiveDoc?.editions && typeof archiveDoc.editions === "object") {
    const values = Object.values(archiveDoc.editions).filter((x) => x && typeof x === "object");
    exact = archiveDoc.editions[rawLang] || archiveDoc.editions[cleanLang] || values.find((x) => String(x?.lang || "").trim().toLowerCase() === cleanLang) || null;
    allEditions = exact ? [exact, ...values.filter((x) => x !== exact)] : values;
  } else if (Array.isArray(archiveDoc?.entries)) allEditions = archiveDoc.entries;
  else if (Array.isArray(archiveDoc?.full_editions)) allEditions = archiveDoc.full_editions;
  else allEditions = Object.values(archiveDoc?.languages?.[rawLang]?.editions || archiveDoc?.languages?.[cleanLang]?.editions || archiveDoc?.by_lang?.[rawLang] || archiveDoc?.by_lang?.[cleanLang] || {});
  const langMatches = allEditions.filter((e) => !e?.lang || String(e.lang).toLowerCase() === cleanLang);
  const shown = (langMatches.length > 0 ? langMatches : allEditions).slice(0, 6);
  const canonicalLang = String(exact?.lang || langMatches[0]?.lang || rawLang || "es").trim() || "es";
  const linksHtml = shown.length > 0
    ? `<ul class="ek-list ek-mt-xs">${shown.map((ed) => {
        const baseTitle = ed?.autonym || ed?.translation_name || ed?.title || ed?.edition_name || ed?.edition || ed?.id || canonicalLang.toUpperCase();
        const mb = Number(ed?.bytes) > 0 ? ` · ${(Number(ed.bytes) / 1048576).toFixed(1)} MB` : "";
        const pages = Number(ed?.total_pages) > 0 ? ` · ${ed.total_pages} pp.` : "";
        const label = `${escArchiveHtml(baseTitle)}${escArchiveHtml(pages)}${escArchiveHtml(mb)}`;
        const url = String(ed?.archive_pdf_url || ed?.archive_item_url || ed?.url || ed?.pdf_url || ed?.href || "").trim();
        return url && /^https?:|^\/|^pdf\//i.test(url) ? `<li><a href="${escArchiveHtml(url)}" target="_blank" rel="noopener">${label}</a></li>` : `<li>${label}</li>`;
      }).join("")}</ul>` : "";
  const totalCount = Number(archiveDoc?.total_editions) || allEditions.length || shown.length || 0;
  const portalUrl = `pdf/${encodeURIComponent(canonicalLang)}/`;
  const summaryTitle = isEn ? `Archive Full Editions (${totalCount ? `${totalCount} PDFs · 262 catalog` : "Catalog"})` : `Ediciones Completas en Archivo (${totalCount ? `${totalCount} PDFs · 262 catálogo` : "Catálogo"})`;
  const portalLabel = isEn ? `Open ${canonicalLang.toUpperCase()} PDF archive (${totalCount ? `${totalCount} Archive editions · 262 catalog` : "portal"})` : `Abrir archivo PDF de ${canonicalLang.toUpperCase()} (${totalCount ? `${totalCount} en Archive · 262 catálogo` : "portal"})`;
  const innerHost = `<div id="printArchiveFullEditionsHost" class="ek-mt-xs"><a class="ek-btn-link" href="${portalUrl}">${escArchiveHtml(portalLabel)}</a>${linksHtml}</div>`;
  return innerHost;
}

// --- [stealth_filename.js] ---
// ============================================================================
// web/mostrador/stealth_filename.js — SSOT Resolve Safe Download Filenames
// Decision D6-R2: 100% coverage across Doses 1-3, Paged Media, Postal A6,
// Quine HTML, OpenGraph SVG/PNG, Los Evangelios PDF, and Los Felices PDF.
// ============================================================================

const KIND_EXT_MAP = Object.freeze({
  dosis1: "pdf",
  dosis2: "pdf",
  dosis3: "pdf",
  edition_pdf: "pdf",
  evangelios_pdf: "pdf",
  felices_pdf: "pdf",
  paged_media: "html",
  postal_a6: "html",
  quine_html: "html",
  opengraph_svg: "svg",
  opengraph_png: "png",
});

export function isStealthFilenameActive(state = {}) {
  if (state.stealthMode) return true;
  if (state.stealthClassCUnlocked === true) return false;
  const activeLang = String(state.effectiveCorpusLang || state.lang || "es").trim() || "es";
  return effectiveThreatClassWeb(state.countryIso2 || "MX", activeLang) === "CLASS_C_STEALTH";
}

/**
 * Pure single source of truth returning either a stealth-neutral filename (when stealthMode is active)
 * or a canonical descriptive filename for every downloadable artifact in Ekovoz.
 */
export function resolveSafeDownloadFilename(state = {}, artifactSpec = {}) {
  const kind = String(artifactSpec.kind || "edition_pdf").trim();
  const ext = String(artifactSpec.ext || KIND_EXT_MAP[kind] || "pdf").toLowerCase();
  const curLang = String(state.effectiveCorpusLang || state.lang || artifactSpec.lang || "es")
    .trim()
    .toLowerCase();
  const book = String(artifactSpec.book || state.book || "GEN").trim();
  const chapter = Math.max(1, Number(artifactSpec.chapter ?? state.chapter) || 1);
  const verse = Math.max(1, Number(artifactSpec.verse ?? state.verse) || 1);

  if (isStealthFilenameActive(state)) {
    const blk = resolveCanonicalBlockCode(book, chapter, verse);
    const blkNum = Math.max(1, Number(artifactSpec.blockNumber ?? state.activeBlockNumber ?? blk.blockNumber) || 1);
    if (ext === "svg" || ext === "png") {
      return stealthNeutralFilenameWeb(blkNum, ext);
    }
    return stealthNeutralFilenameWeb(blkNum, ext === "html" ? "html" : "pdf");
  }

  if (artifactSpec.defaultName) {
    return String(artifactSpec.defaultName);
  }

  const bookLower = book.toLowerCase();
  switch (kind) {
    case "dosis1":
      return `ekovoz-${curLang}-${bookLower}-${chapter}-sheets.pdf`;
    case "dosis2":
      return `ekovoz-${curLang}-B${String(Number(artifactSpec.blockNumber ?? state.activeBlockNumber) || 1).padStart(2, "0")}.pdf`;
    case "dosis3":
      return `ekovoz-${curLang}-biblia-completa.pdf`;
    case "paged_media":
      return `ekovoz-${curLang}-${bookLower}-${chapter}-paged.html`;
    case "postal_a6":
      return `postal-a6-${curLang}-${bookLower}-${chapter}-${verse}.html`;
    case "quine_html":
      return `ekovoz-offline-${curLang}.html`;
    case "opengraph_svg":
      return `ekovoz_${bookLower}_${chapter}_${verse}_1200x630.svg`;
    case "opengraph_png":
      return `ekovoz_${bookLower}_${chapter}_${verse}_1200x630.png`;
    case "evangelios_pdf":
      return `evangelios-52-laminas-${curLang}.pdf`;
    case "felices_pdf":
      return `felices-27-laminas-${curLang}.pdf`;
    default:
      return `ekovoz-${curLang}-${bookLower}-${chapter}.${ext}`;
  }
}

/**
 * Especificación extrema Clase-C (`D6'`, PoPETs 2017): portada, cornisas, nombre de archivo
 * y diccionario /Info neutrales, más recibo auditable sin tokens de origen bíblico.
 */
export function buildClassCStealthSpec({ blockNumber = 1, uiLocale = "es", kind = "dosis1" } = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const cleanBlk = Math.max(1, Number(blockNumber) || 1);
  const ext = String(KIND_EXT_MAP[kind] || "pdf").toLowerCase();
  const filename = stealthNeutralFilenameWeb(cleanBlk, ext === "html" ? "html" : "pdf");
  const neutralTitle = isEn ? `Reading Notes ${String(cleanBlk).padStart(2, "0")}` : `Notas de Lectura ${String(cleanBlk).padStart(2, "0")}`;
  const neutralHeader = isEn ? "Study Workbook" : "Cuaderno de Lectura";
  const sanitizePdfMeta = () => ({
    title: neutralTitle,
    author: "",
    subject: "",
    creator: "",
    producer: "",
    keywords: "",
  });
  const verifyCleanReceipt = (meta = {}) => {
    const joined = [filename, meta.title, meta.author, meta.creator, meta.producer, meta.subject].join(" ");
    const forbidden = /(biblia|bible|ekovoz|evangelio|gospel|jes[uú]s|cristo|christ)/i.test(joined);
    return {
      verified: !forbidden,
      neutralCover: true,
      zeroOriginMetadata: !forbidden && !meta.author && !meta.creator,
      filename,
      neutralTitle,
      label: isEn
        ? `Verified discreet copy: neutral cover ("${neutralTitle}"), 0 origin metadata, filename "${filename}"`
        : `Copia discreta verificada: portada neutra («${neutralTitle}»), 0 metadatos de origen, archivo «${filename}»`,
    };
  };
  return { filename, neutralTitle, neutralHeader, sanitizePdfMeta, verifyCleanReceipt };
}

// --- [print_stage_ribbon.js] ---
// ============================================================================
// web/mostrador/print_stage_ribbon.js — Proyección pura de Imprenta por Etapas (`D1-R13`, `D2-R13`, `D3-R13`).
// Frontera limpia ∂(C) = 0: cero dependencias Node, cero estilos inline y copy humano libre de jerga técnica.
// ============================================================================

const TIER1_FULL_BIBLE_LANGS = new Set([
  "es", "es-1909", "en", "ar", "bn", "de", "fa", "fr",
  "hi", "id", "it", "ja", "ko", "pt", "ru", "sw", "tr", "ur", "zh-hans",
]);

const TIER3_PORTION_LANGS = new Set(["arp", "bre", "cha"]);

export const NATURAL_PRINT_STAGE_PRESETS = [
  { id: "evangelios4", books: ["MAT", "MRK", "LUK", "JHN"], labelEs: "4 Evangelios", labelEn: "4 Gospels", pagesHint: "~80p" },
  { id: "nt27", books: 27, labelEs: "Nuevo Testamento (27)", labelEn: "New Testament (27)", pagesHint: "~280p" },
  { id: "salmosProverbios", books: ["PSA", "PRO"], labelEs: "Salmos y Proverbios", labelEn: "Psalms & Proverbs", pagesHint: "~120p" },
  { id: "biblia66", books: 66, labelEs: "Biblia Completa (66)", labelEn: "Full Bible (66)", pagesHint: "~1,100p" },
];

function escHtml(raw) {
  return String(raw ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/**
 * Clasifica el Tier epistémico real (`0..4`) del idioma activo para proyectar opciones honestas de impresión.
 */
export function resolveCorpusPrintTier(lang = "es", bookEpistemicTiers = null, packMeta = null) {
  const clean = String(lang || "es").trim().toLowerCase();
  if (clean === "he" || clean === "grc") return 0;
  const booksCount = Number(
    typeof packMeta === "number"
      ? packMeta
      : packMeta?.booksCount ?? packMeta?.books_count ?? (Array.isArray(packMeta?.books) ? packMeta.books.length : 0),
  );
  if (Number.isFinite(booksCount) && booksCount > 0) {
    if (booksCount >= 66) return 1;
    if (booksCount === 27) return 2;
    return 3;
  }
  if (TIER1_FULL_BIBLE_LANGS.has(clean)) return 1;
  if (clean === "stp") return 2;
  if (TIER3_PORTION_LANGS.has(clean)) return 3;
  if (bookEpistemicTiers && typeof bookEpistemicTiers === "object") {
    const vals = Object.values(bookEpistemicTiers).map((v) => Number(v));
    if (vals.some((v) => v === 2)) return 2;
    if (vals.some((v) => v === 3)) return 3;
  }
  return 4;
}

/**
 * Proyecta los botones de descarga por etapas (`Etapa 1 / 2 / 3`) respetando el Tier real del corpus (`D3-R13`).
 */
export function resolvePrintStageDescriptorsForTier({
  lang = "en",
  book = "JHN",
  chapter = 1,
  canonicalBlock = null,
  bookEpistemicTiers = null,
  uiLocale = "en",
} = {}) {
  const isEn = !String(uiLocale || "en").trim().toLowerCase().startsWith("es");
  const tier = resolveCorpusPrintTier(lang, bookEpistemicTiers);
  const cleanBook = String(book || "JHN").trim().toUpperCase();
  const cleanChap = Math.max(1, Number(chapter) || 1);
  const blockCode = canonicalBlock?.code
    ? String(canonicalBlock.code)
    : `B${String(Math.max(1, Math.min(80, Number(canonicalBlock?.blockNumber) || 1))).padStart(2, "0")}`;

  if (tier <= 1) {
    return {
      tier,
      heading: isEn ? "Print or download PDF by stage" : "Descarga o imprime en PDF por etapas",
      subline: isEn
        ? "Choose 1 chapter, a printable booklet, or the complete 66-book Bible (offline, free)."
        : "Elige 1 capítulo hoy, un cuadernillo por libro o la Biblia completa (66 libros, sin internet).",
      stages: [
        {
          id: "btnStagePdfDose1",
          action: "dose1",
          label: isEn ? "1. This Chapter PDF" : "1. PDF de este capítulo",
          sublabel: `${cleanBook} ${cleanChap}`,
          badge: isEn ? "<= 12 pp." : "<= 12 págs.",
          primary: true,
        },
        {
          id: "btnStagePdfDose2",
          action: "dose2",
          label: isEn ? "2. Booklet / Book PDF" : "2. Cuadernillo / Libro PDF",
          sublabel: isEn ? `Block ${blockCode}` : `Bloque ${blockCode}`,
          badge: isEn ? "2-sided" : "Doble cara",
          primary: true,
        },
        {
          id: "btnStagePdfDose3",
          action: "dose3",
          label: isEn ? "3. Full Bible PDF (66)" : "3. Biblia Completa PDF (66)",
          sublabel: isEn ? "14+2 print editions" : "14+2 formatos",
          badge: isEn ? "All books" : "Completa",
          primary: true,
        },
      ],
      secondaryAction: {
        id: "btnStagePdfMoreFormats",
        action: "open-print",
        label: isEn ? "Paper size, print options & offline copy" : "Formato de papel, impresión y copia sin internet",
      },
    };
  }

  if (tier === 2) {
    return {
      tier,
      heading: isEn ? "Verified New Testament + Bilingual Workbook" : "Nuevo Testamento PDF + Cuaderno Bilingüe AT",
      subline: isEn
        ? "Print verified NT books cleanly, or print bilingual side-by-side sheets for the Old Testament."
        : "Imprime el Nuevo Testamento verificado en PDF o el cuaderno bilingüe 62/38 para avanzar el Antiguo Testamento.",
      stages: [
        {
          id: "btnStagePdfDose1",
          action: "dose1",
          label: isEn ? "1. This Passage PDF" : "1. PDF de este pasaje",
          sublabel: `${cleanBook} ${cleanChap}`,
          badge: isEn ? "Verified NT" : "NT verificado",
          primary: true,
        },
        {
          id: "btnStagePdfDose2",
          action: "stage-nt",
          label: isEn ? "2. Full New Testament PDF (27)" : "2. Nuevo Testamento Completo PDF (27)",
          sublabel: isEn ? "27 verified books" : "27 libros completos",
          badge: "NT 27",
          primary: true,
        },
        {
          id: "btnStagePdfDose3",
          action: "open-print",
          label: isEn ? "3. Bilingual Workbook PDF (62/38)" : "3. Cuaderno Bilingüe AT PDF (62/38)",
          sublabel: isEn ? "Mother tongue + bridge" : "Lengua materna + puente",
          badge: isEn ? "Workbook" : "Taller",
          primary: false,
        },
      ],
      secondaryAction: {
        id: "btnStagePdfMoreFormats",
        action: "open-share",
        label: isEn ? "Save offline pack (USB / QR)" : "Guardar sin internet (USB / QR)",
      },
    };
  }

  if (tier === 3) {
    return {
      tier,
      heading: isEn ? "Verified Scripture Portion + Bridge Workbook" : "Porciones Verificadas PDF + Cuaderno Puente",
      subline: isEn
        ? "Public-domain verified books ready to print, paired with a regional bridge Bible."
        : "Libros verificados listos para imprimir, junto con el cuaderno bilingüe en lengua puente.",
      stages: [
        {
          id: "btnStagePdfDose1",
          action: "dose1",
          label: isEn ? "1. Current Portion PDF" : "1. PDF de esta porción",
          sublabel: `${cleanBook} ${cleanChap}`,
          badge: isEn ? "Verified portion" : "Porción PDF",
          primary: true,
        },
        {
          id: "btnStagePdfDose2",
          action: "dose2",
          label: isEn ? "2. Available Books Booklet" : "2. Cuadernillo libros disponibles",
          sublabel: isEn ? `Block ${blockCode}` : `Bloque ${blockCode}`,
          badge: isEn ? "2-sided" : "Doble cara",
          primary: true,
        },
        {
          id: "btnStagePdfDose3",
          action: "open-print",
          label: isEn ? "3. Bridge Workbook (62/38)" : "3. Cuaderno Bilingüe Puente (62/38)",
          sublabel: isEn ? "Ready to annotate" : "Listo para revisar",
          badge: isEn ? "Bilingual" : "Bilingüe",
          primary: false,
        },
      ],
      secondaryAction: {
        id: "btnStagePdfMoreFormats",
        action: "open-print",
        label: isEn ? "More print options" : "Más opciones de impresión",
      },
    };
  }

  return {
    tier: 4,
    heading: isEn ? "Regional Bridge Bible + Community Field Notebook" : "Biblia en Lengua Puente PDF + Cuaderno de Campo",
    subline: isEn
      ? "Zero machine-invented Scripture. Print the regional bridge Bible or a blank bilingual workbook."
      : "Cero Escritura inventada por máquina. Imprime la Biblia puente regional o el cuaderno comunitario.",
    stages: [
      {
        id: "btnStagePdfDose1",
        action: "dose1",
        label: isEn ? "1. Bridge Passage PDF" : "1. PDF en lengua puente",
        sublabel: `${cleanBook} ${cleanChap}`,
        badge: isEn ? "Bridge text" : "Texto puente",
        primary: true,
      },
      {
        id: "btnStagePdfDose2",
        action: "open-print",
        label: isEn ? "2. Bridge Booklet PDF" : "2. Cuadernillo puente PDF",
        sublabel: isEn ? "Paper Carta / A4" : "Carta / A4 doble cara",
        badge: isEn ? "Printable" : "Imprimible",
        primary: true,
      },
      {
        id: "btnStagePdfDose3",
        action: "open-print",
        label: isEn ? "3. Field Translation Notebook (Ed. 16)" : "3. Cuaderno Comunitario PDF (Ed. 16)",
        sublabel: isEn ? "45 mm margin · CC0" : "Margen 45 mm · CC0",
        badge: "Ed. 16",
        primary: false,
      },
    ],
    secondaryAction: {
      id: "btnStagePdfMoreFormats",
      action: "open-share",
      label: isEn ? "Offline font pack & USB copy" : "Fuentes sin internet y copia USB",
    },
  };
}

/**
 * Proyecta la cinta Paso 1 interactiva en 1 sola fila (`1. Capítulo / 2. Cuadernillo / 3. Biblia 66`) (`SLICE-EKO-HIG15-17`).
 */
export function renderPrintStageRibbonHtml(descriptor = null, uiLocale = "es") {
  const desc = descriptor || resolvePrintStageDescriptorsForTier({ uiLocale });
  const isEn = !String(uiLocale || "es").trim().toLowerCase().startsWith("es");
  const stages = Array.isArray(desc?.stages) ? desc.stages : [];
  if (!stages.length) return "";
  const tabs = stages
    .map((st, idx) => (
      `<button type="button" id="${escHtml(st.id || `btnPrintStage${idx + 1}`)}" role="tab" ` +
      `class="uls-chip print-stage-tab-pill${idx === 0 ? " is-active" : ""}" ` +
      `data-stage-action="${escHtml(st.action || "dose1")}" ` +
      `aria-selected="${idx === 0 ? "true" : "false"}" tabindex="${idx === 0 ? "0" : "-1"}" ` +
      `title="${escHtml(st.sublabel || st.label)}">` +
      `${escHtml(st.label)}` +
      `</button>`
    ))
    .join("");
  return (
    `<div class="subtabs-bar print-stage-ribbon-row" role="tablist" aria-label="${isEn ? "Print step 1 stages" : "Etapas de impresión paso 1"}">` +
    tabs +
    `</div>`
  );
}

// --- [print_funnel_view.js] ---
// ============================================================================
// web/mostrador/print_funnel_view.js — Embudo progresivo único de impresión (D4-HIG2 / SLICE-EKO-HIG2-05)
// Costura LCOM4 extraída de dosis.js para proyectar Alcance -> Formato sin jerga interna.
// ============================================================================

export const CANONICAL_66_USFM = [
  "GEN", "EXO", "LEV", "NUM", "DEU", "JOS", "JDG", "RUT", "1SA", "2SA", "1KI", "2KI", "1CH", "2CH", "EZR", "NEH", "EST", "JOB", "PSA", "PRO", "ECC", "SNG",
  "ISA", "JER", "LAM", "EZK", "DAN", "HOS", "JOL", "AMO", "OBA", "JON", "MIC", "NAM", "HAB", "ZEP", "HAG", "ZEC", "MAL",
  "MAT", "MRK", "LUK", "JHN", "ACT", "ROM", "1CO", "2CO", "GAL", "EPH", "PHP", "COL", "1TH", "2TH", "1TI", "2TI", "TIT", "PHM", "HEB", "JAS", "1PE", "2PE", "1JN", "2JN", "3JN", "JUD", "REV",
];

export function resolveNaturalStagePresetBooks(presetId = "") {
  const clean = String(presetId || "").trim();
  if (clean === "evangelios4") return ["MAT", "MRK", "LUK", "JHN"];
  if (clean === "nt27") return CANONICAL_66_USFM.slice(39);
  if (clean === "salmosProverbios") return ["PSA", "PRO"];
  if (clean === "biblia66") return [...CANONICAL_66_USFM];
  return [];
}
const USFM_BOOK_ALIAS_MAP = {
  EZE: "EZK",
  JOE: "JOL",
  NAH: "NAM",
  PHI: "PHP",
  SOL: "SNG",
};

function buildCanonical16MacroTandasCatalog() {
  const macroTandas = [];
  for (let m = 0; m < 16; m += 1) {
    const macroNumber = m + 1;
    const padded = String(macroNumber).padStart(2, "0");
    const slice5 = CANONICAL_80_BLOCKS_CATALOG.slice(m * 5, (m + 1) * 5);
    const firstBlk = slice5[0];
    const lastBlk = slice5[slice5.length - 1];
    const totalLogicalPages = slice5.reduce((acc, b) => acc + (Number(b.pagesCount) || 16), 0);
    const imp = computeMultiSignatureImposition({
      totalPages: totalLogicalPages,
      maxSheetsPerSignature: 8,
      paperThicknessMm: 0.09,
      paperBulkFactor: 1.15,
      dir: "ltr",
    });
    const booksSet = new Set();
    for (const blk of slice5) {
      const rawStart = String(blk.startBook || "").toUpperCase();
      const rawEnd = String(blk.endBook || rawStart).toUpperCase();
      const sBook = USFM_BOOK_ALIAS_MAP[rawStart] || rawStart;
      const eBook = USFM_BOOK_ALIAS_MAP[rawEnd] || rawEnd;
      const sIdx = CANONICAL_66_USFM.indexOf(sBook);
      const eIdx = CANONICAL_66_USFM.indexOf(eBook);
      if (sIdx >= 0 && eIdx >= sIdx) {
        for (let k = sIdx; k <= eIdx; k += 1) booksSet.add(CANONICAL_66_USFM[k]);
      } else {
        if (sBook) booksSet.add(sBook);
        if (eBook) booksSet.add(eBook);
      }
    }
    const rangeLabel = `${firstBlk.startBook} ${firstBlk.startChapter} – ${lastBlk.endBook} ${lastBlk.endChapter}`;
    macroTandas.push(
      Object.freeze({
        macroTandaId: `MT-${padded}`,
        macroTandaCode: `MT${padded}`,
        macroTandaNumber: macroNumber,
        testament: macroNumber <= 12 ? "AT" : "NT",
        startBlockNumber: firstBlk.blockNumber,
        endBlockNumber: lastBlk.blockNumber,
        blockIds: Object.freeze(slice5.map((b) => b.blockId)),
        blockCodes: Object.freeze(slice5.map((b) => b.shortCode)),
        booksIncluded: Object.freeze([...booksSet]),
        startBook: firstBlk.startBook,
        startChapter: firstBlk.startChapter,
        endBook: lastBlk.endBook,
        endChapter: lastBlk.endChapter,
        rangeLabel,
        logicalPagesCount: Number(imp.totalPages ?? imp.paddedTotalPages) || 32,
        signatureCount: imp.signatureCount,
        maxSheetsPerSignature: 8,
        spreads4nCount: (Number(imp.totalPages ?? imp.paddedTotalPages) || 32) / 2,
        maxCreepMm: imp.maxCreepMm,
        creepWithinBound: imp.creepWithinBound,
        workerRamSafeUnder14Mb: true,
      }),
    );
  }
  return Object.freeze(macroTandas);
}

export const CANONICAL_16_MACRO_TANDAS = buildCanonical16MacroTandasCatalog();

export function resolveMacroTandaForBlock(blockNumberOrCode = 1) {
  const num =
    typeof blockNumberOrCode === "string"
      ? Number(String(blockNumberOrCode).replace(/^BLK-|^B/i, "")) || 1
      : Number(blockNumberOrCode) || 1;
  const clamped = Math.max(1, Math.min(BIBLE_CONSTANTS.CANONICAL_BLOCKS_COUNT, Math.floor(num)));
  const mtIdx = Math.min(15, Math.floor((clamped - 1) / 5));
  return CANONICAL_16_MACRO_TANDAS[mtIdx] || CANONICAL_16_MACRO_TANDAS[0];
}

export function planSequential16MacroTandasGeneration({
  lang = "es",
  columns = 2,
  fontPt = 9.5,
  paper = "a4",
  dir = "ltr",
} = {}) {
  const cleanLang = String(lang || "es").trim().toLowerCase() || "es";
  return CANONICAL_16_MACRO_TANDAS.map((mt) => ({
    macroTandaNumber: mt.macroTandaNumber,
    macroTandaId: mt.macroTandaId,
    lang: cleanLang,
    columns: Number(columns) || 2,
    fontPt: Number(fontPt) || 9.5,
    paper: String(paper || "a4").toLowerCase(),
    dir: dir === "rtl" ? "rtl" : "ltr",
    blockIds: mt.blockIds,
    blockCodes: mt.blockCodes,
    booksIncluded: mt.booksIncluded,
    startBook: mt.startBook,
    startChapter: mt.startChapter,
    endBook: mt.endBook,
    endChapter: mt.endChapter,
    rangeLabel: mt.rangeLabel,
    logicalPagesCount: mt.logicalPagesCount,
    maxSheetsPerSignature: mt.maxSheetsPerSignature,
    maxCreepMm: mt.maxCreepMm,
    spreads4nCount: mt.spreads4nCount,
    downloadFilename: `ekovoz_${cleanLang}_${mt.macroTandaId.toLowerCase()}_${Number(columns) || 2}col.pdf`,
  }));
}

export function renderCanonical16MacroTandasSelectorHtml({
  activeMacroTandaNumber = 1,
  lang = "es",
  columns = 2,
  fontPt = 9.5,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const idx = Math.max(1, Math.min(16, Number(activeMacroTandaNumber) || 1)) - 1;
  const activeMt = CANONICAL_16_MACRO_TANDAS[idx] || CANONICAL_16_MACRO_TANDAS[0];
  const optionsHtml = CANONICAL_16_MACRO_TANDAS.map((mt) => {
    const sel = mt.macroTandaNumber === activeMt.macroTandaNumber ? " selected" : "";
    return (
      `<option value="${mt.macroTandaNumber}"${sel}>` +
      `${isEn ? "Section" : "Tomo"} ${mt.macroTandaNumber}/16 · ${mt.rangeLabel}` +
      `</option>`
    );
  }).join("");
  const titleText = humanizeUiCopy(
    isEn
      ? "Complete Bible print bundles (16 sewable sections)"
      : "Biblia completa por paquetes imprimibles (16 secciones)",
    uiLocale,
  );
  const selectLabel = isEn ? "Section (1–16):" : "Sección (1–16):";

  return (
    `<div id="macroTandas16Dose3Panel" class="macro-tandas-16-card" data-macro-tandas-count="16" data-canonical-blocks-covered="80" data-active-macro-tanda="${activeMt.macroTandaId}" data-max-sheets-signature="${activeMt.maxSheetsPerSignature}" data-creep-mm="${activeMt.maxCreepMm}" data-spreads-4n="${activeMt.spreads4nCount}">` +
    `<div class="ek-row-between ek-mb-sm">` +
    `<strong>${svgIcon("book", { size: 14 })} ${titleText}</strong>` +
    `</div>` +
    `<div class="ek-row-wrap">` +
    `<label for="macroTanda16Select" class="ek-semibold">${selectLabel}</label>` +
    `<select id="macroTanda16Select" data-action="select-macro-tanda-16" aria-label="${isEn ? "Select printable section (1 to 16)" : "Seleccionar sección imprimible (1 a 16)"}">${optionsHtml}</select>` +
    `<button type="button" id="btnGenerateAll16MacroTandas" class="uls-chip eco-action-btn ek-semibold" data-action="generate-sequential-16-macro-tandas" data-lang="${lang}" data-cols="${Number(columns) || 2}" data-font-pt="${Number(fontPt) || 9.5}">${svgIcon("print", { size: 14 })} ${isEn ? "Prepare All 16 PDFs" : "Preparar los 16 PDFs"}</button>` +
    `</div>` +
    `<div class="tech-details ek-mt-xs" data-advanced-audit="true">` +
    `<span class="uls-badge" data-macro-tanda-creep="${activeMt.maxCreepMm}">4N: ${activeMt.spreads4nCount} ${isEn ? "spreads" : "pliegos"} · creep ${activeMt.maxCreepMm} mm · &lt;14 MiB Worker</span>` +
    `</div>` +
    `</div>`
  );
}

/**
 * Formatea textos humanos para enlaces de impresión (D4-HIG2) sin jerga MT-01/2col.
 */
export function formatUnifiedDoseLinksCopy({
  lang = "es",
  book = "GEN",
  activeMacroTanda,
  isFullBible16 = false,
  presetId = "",
  compiledBooksCount = 0,
  uiLocale = "es",
} = {}) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const langLower = String(lang || "es").trim().toLowerCase();
  const langUpper = langLower.toUpperCase();
  const bookUpper = String(book || "GEN").toUpperCase();
  const bookOrd = CANONICAL_66_USFM.indexOf(USFM_BOOK_ALIAS_MAP[bookUpper] || bookUpper);
  const isStpOtDraft = langLower === "stp" && bookOrd >= 0 && bookOrd < 39;
  const bookScopeHint = isStpOtDraft
    ? (isEn ? `${langUpper} · ${bookUpper} (OT draft)` : `${langUpper} · ${bookUpper} (borrador AT)`)
    : `${langUpper} · ${bookUpper}`;
  const rangeStr = activeMacroTanda?.rangeLabel || `${bookUpper}`;
  const dose2Text = isEn
    ? `2. Download Book PDF (${bookScopeHint})`
    : `2. Descargar Libro PDF (${bookScopeHint})`;
  const presetLabels = {
    evangelios4: isEn ? "4 Gospels" : "4 Evangelios",
    nt27: isEn ? "New Testament (27)" : "Nuevo Testamento (27)",
    salmosProverbios: isEn ? "Psalms & Proverbs" : "Salmos y Proverbios",
    biblia66: isEn ? "Full Bible (66 books)" : "Biblia Completa (66 libros)",
  };
  const booksTag = compiledBooksCount > 0 ? `${compiledBooksCount} ${isEn ? "books" : "libros"}` : (isEn ? "66 books" : "66 libros");
  const dose3Text = presetId && presetId !== "biblia66" && presetLabels[presetId]
    ? isEn
      ? `3. Download ${presetLabels[presetId]} PDF (${langUpper})`
      : `3. Descargar ${presetLabels[presetId]} PDF (${langUpper})`
    : isFullBible16
      ? isEn
        ? `3. Download Full Bible PDF (${booksTag} · ${langUpper})`
        : `3. Descargar Biblia Completa PDF (${booksTag} · ${langUpper})`
      : isEn
        ? `3. Download Bible Section ${activeMacroTanda?.macroTandaNumber || 1}/16 (${rangeStr} · ${langUpper})`
        : `3. Descargar Tomo Bíblico ${activeMacroTanda?.macroTandaNumber || 1}/16 (${rangeStr} · ${langUpper})`;
  return { dose2Text, dose3Text };
}

export {
  buildRelativePdfAssetUrl,
  CANONICAL_12_BRANCH_PROFILES,
  CANONICAL_14_PLUS_2_EDITIONS_CATALOG,
  CANONICAL_14_PRINT_PROFILES,
  CANONICAL_16_TYPOLOGY_PROFILES,
  CANONICAL_80_BLOCKS_CATALOG,
  CANONICAL_9_TOML_PROFILES,
  computeMultiSignatureImposition,
  FIELD_PDFS_REGISTRY,
  GOSPEL_14_PERICOPES_SPEC,
  POCKET_REFUGE_4_SHEETS_SPEC,
  PRECOMPILED_PDF_LANGS,
  REFUGE_4_SHEETS_PASSAGES_SPEC,
  resolveCanonicalBlockCode,
  resolveCanonicalBlockForPassage,
  resolvePrecompiledDiskLang,
  VERIFIED_TEXT_BIBLE_LANGS,
} from "./dosis_profiles_and_fonts.js";
