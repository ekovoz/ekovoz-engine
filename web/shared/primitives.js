// ============================================================================
// web/shared/primitives.js — Primitivas Compartidas Puras L1 ∩ L2 (0 deps DOM/L1)
// Extracción D14 (`SLICE-AHIG26A-07`): iconos SVG, escape HTML, seeds del catálogo
// y frontera declarativa L1/L2/CLI (`25/25` subcomandos de `ekovoz-cli`).
// ============================================================================

const SVG_ICON_PATHS = Object.freeze({
  book: '<path d="M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5a2.5 2.5 0 0 0-2.5 2.5z"/><path d="M8 7h8"/>',
  palette: '<circle cx="12" cy="12" r="9"/><circle cx="9" cy="10" r="1"/><circle cx="14" cy="9" r="1"/><circle cx="15" cy="14" r="1"/>',
  sun: '<path d="M12 4v2m0 12v2m-7-8H3m18 0h-2M6.3 6.3l1.4 1.4m8.6 8.6 1.4 1.4m0-11.4-1.4 1.4m-8.6 8.6-1.4 1.4"/><circle cx="12" cy="12" r="4"/>',
  print: '<path d="M6 9V4h12v5"/><rect x="4" y="9" width="16" height="8" rx="2"/><path d="M7 14h10v6H7z"/>',
  study: '<circle cx="11" cy="11" r="6"/><path d="m20 20-4.2-4.2"/><path d="M9 11h4"/>',
  share: '<path d="M12 15V4m0 0-4 4m4-4 4 4"/><path d="M5 14v5a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-5"/>',
  offline: '<path d="M12 4v10m0 0-4-4m4 4 4-4"/><path d="M4 18h16"/>',
  workshop: '<path d="M4 20h4L19 9a2 2 0 0 0-4-4L4 16v4z"/>',
  data: '<ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6"/><path d="M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>',
  compass: '<circle cx="12" cy="12" r="9"/><polygon points="15 9 13 13 9 15 11 11 15 9"/>',
  search: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  check: '<path d="M20 6 9 17l-5-5"/>',
  link: '<path d="M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1.5 1.5"/><path d="M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1.5-1.5"/>',
  shield: '<path d="M12 3 5 6v6c0 5 3.4 8.2 7 9 3.6-.8 7-4 7-9V6l-7-3z"/>',
  layers: '<path d="m12 3 9 5-9 5-9-5 9-5z"/><path d="m3 13 9 5 9-5"/><path d="m3 17 9 5 9-5"/>',
  sliders: '<path d="M4 7h16M4 12h16M4 17h16"/><circle cx="9" cy="7" r="2"/><circle cx="15" cy="12" r="2"/><circle cx="10" cy="17" r="2"/>',
  download: '<path d="M12 3v12m0 0-4-4m4 4 4-4"/><rect x="4" y="18" width="16" height="3" rx="1"/>',
});

export function escapeHtml(value) {
  return String(value ?? "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

/**
 * Emite un SVG lineal limpio (`currentColor`, `stroke-width="1.5"`, `aria-hidden="true"`).
 */
export function svgIcon(name = "book", { filled = false, className = "ek-ico", size = 16 } = {}) {
  const inner = SVG_ICON_PATHS[name] || SVG_ICON_PATHS.book;
  const fill = filled ? "currentColor" : "none";
  return `<svg class="${className}" width="${size}" height="${size}" viewBox="0 0 24 24" fill="${fill}" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${inner}</svg>`;
}

export const SEED_PACKS_FALLBACK_COUNT = 262;
export const SEED_ORIGINAL_T0_COUNT = 2;
export const SEED_FULL_BIBLES_COUNT = 82;
export const SEED_NEW_TESTAMENTS_COUNT = 104;
export const SEED_PORTIONS_COUNT = 74;
export const SEED_FONTS_FALLBACK_COUNT = 34;
export const SEED_FONTS_FALLBACK_BYTES = 5716563;

export function formatEditionBreakdownLabel(
  {
    completeBibles = SEED_FULL_BIBLES_COUNT,
    newTestaments = SEED_NEW_TESTAMENTS_COUNT,
    portions = SEED_PORTIONS_COUNT,
    totalPacks = SEED_PACKS_FALLBACK_COUNT,
  } = {},
  uiLocale = "es",
) {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const full = Number(completeBibles) || SEED_FULL_BIBLES_COUNT;
  const nt = Number(newTestaments) || SEED_NEW_TESTAMENTS_COUNT;
  const part = Number(portions) || SEED_PORTIONS_COUNT;
  const total = Number(totalPacks) || full + nt + part;
  return isEn
    ? `${full} Full Bibles · ${nt} NT · ${part} Portions (${total} editions)`
    : `${full} Biblias completas · ${nt} NT · ${part} Porciones (${total} ediciones)`;
}

export function formatIsoLangPillBadge(langCode = "", label = "", { prefix = "" } = {}) {
  const iso = String(langCode || "").trim().toUpperCase();
  const tag = iso ? `<span class="ek-iso-tag">${iso}</span>` : "";
  const pre = prefix ? `${prefix} ` : "";
  return `${pre}${tag}${String(label || "").trim()}`.trim();
}

export const SAUVOLA_STEP_LABELS = Object.freeze({
  "1_GRAYSCALE_LUMINANCE": Object.freeze({ es: "1. Contraste y escala de grises", en: "1. Grayscale contrast balance" }),
  "2_BILATERAL_EDGE_FILTER": Object.freeze({ es: "2. Definición nítida de letras", en: "2. Crisp glyph edge preservation" }),
  "2_INTEGRAL_SAUVOLA_THRESHOLD": Object.freeze({ es: "2. Umbral adaptativo de papel", en: "2. Adaptive paper thresholding" }),
  "3_INTEGRAL_IMAGE_MOMENTS": Object.freeze({ es: "3. Balance local de luz y papel", en: "3. Local light & paper balance" }),
  "3_DESPECKLE_CONTOUR_FILTER": Object.freeze({ es: "3. Limpieza de manchas e impresor", en: "3. Ink speckle cleanup" }),
  "4_SAUVOLA_LOCAL_THRESHOLD": Object.freeze({ es: "4. Separación limpia de tinta y fondo", en: "4. Clean ink-to-paper separation" }),
  "4_BILATERAL_HALO_PRESERVATION": Object.freeze({ es: "4. Definición nítida de letras", en: "4. Crisp glyph edge preservation" }),
  "5_EULER_TOPOLOGY_GUARD": Object.freeze({ es: "5. Verificación de trazos cerrados", en: "5. Closed-stroke legibility guard" }),
});

export function formatSauvolaStepLabel(stepCode = "", uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const key = String(stepCode || "").trim().toUpperCase();
  const hit = SAUVOLA_STEP_LABELS[key];
  if (hit) return isEn ? hit.en : hit.es;
  return key.replace(/^\d+_/, "").replace(/_/g, " ").toLowerCase();
}

export function formatSourceCorpusLabel(rawSourceId = "", uiLocale = "es") {
  const clean = String(rawSourceId || "").trim();
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  if (!clean) return isEn ? "Original Biblical Corpus" : "Corpus Bíblico Original";
  const lower = clean.toLowerCase();
  if (lower === "macula_hebrew_tsv") return isEn ? "Annotated Biblical Hebrew (MACULA)" : "Hebreo Bíblico Anotado (MACULA)";
  if (lower === "macula_greek_sblgnt_tsv") return isEn ? "Annotated Greek SBLGNT (MACULA)" : "Griego SBLGNT Anotado (MACULA)";
  if (lower.startsWith("tahot_")) return isEn ? "Annotated Hebrew Lexicon (TAHOT)" : "Léxico Hebreo Anotado (TAHOT)";
  if (lower.startsWith("tagnt_")) return isEn ? "Annotated Greek Lexicon (TAGNT)" : "Léxico Griego Anotado (TAGNT)";
  if (lower === "ubsicap_eng_json") return isEn ? "Versification Rules (UBS)" : "Reglas de Versificación (UBS)";
  if (lower === "heb_delitzsch_base_osis") return isEn ? "Hebrew New Testament (Delitzsch)" : "Nuevo Testamento Hebreo (Delitzsch)";
  if (lower === "delitzsch_index_db_js") return isEn ? "Hebrew↔Greek Cross Index (Delitzsch)" : "Índice Cruzado Hebreo↔Griego (Delitzsch)";
  if (lower.startsWith("lxx_swete_1930")) return isEn ? "Greek Septuagint (Swete 1930)" : "Septuaginta Griega (Swete 1930)";
  return clean.replace(/[_-]+/g, " ").replace(/\s{2,}/g, " ").trim();
}

export const DEEP_PROJECTION_SUBKEYS = Object.freeze({
  "diachronic_register_es.json": Object.freeze([
    "corpus_summary.eight_locks_all_passed",
    "corpus_summary.mean_eipen_l",
    "corpus_summary.mean_mattr_50",
    "corpus_summary.tier1_count",
    "corpus_summary.tier2_count",
    "corpus_summary.tier3_count",
  ]),
  "editorial_profiles.json": Object.freeze([
    "print_profiles_14[].raw_preview",
    "rust_domain_engines_telemetry.font_pool_bytes",
    "rust_domain_engines_telemetry.fountain_lt_probe_packets",
    "rust_domain_engines_telemetry.dropcap_typst_len",
    "rust_domain_engines_telemetry.layflat_typst_len",
  ]),
  "formulaic_index.json": Object.freeze(["templates[].parameterized_skeleton"]),
  "offline_packs_catalog.json": Object.freeze([
    "packs[].lang",
    "packs[].tier",
    "packs[].script",
    "packs[].bytes",
    "packs[].sha256",
    "packs[].mount_base",
  ]),
  "pericopes_and_glosses.json": Object.freeze([
    "life_trails[].anchor_refs",
    "life_trails[].icon_svg_id",
  ]),
  "static_assets": Object.freeze([
    "preview/0001.png",
    "preview/0006.png",
    "preview/0007.png",
    "preview/0008.png",
    "preview/0016.png",
    "preview/0018.png",
    "obras/biblia/packs/en/lector_offline_en.html",
    "obras/biblia/packs/es/lector_offline_es.html",
    "obras/biblia/packs/grc/lector_offline_grc.html",
    "obras/biblia/packs/he/lector_offline_he.html",
    "obras/biblia/packs/stp/lector_offline_stp.html",
  ]),
});

/**
 * Frontera declarativa de los 25 subcomandos reales de `crates/ekovoz-cli/src/main.rs` (`Commands`):
 * partición explícita entre Portal Técnico L2 (`/datos/`), puente web vivo y CI/escritorio Rust.
 */
export const CLI_BRIDGE_SURFACE_MAP = Object.freeze({
  FetchSources: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  BuildMatrix: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  Compile: Object.freeze({ kind: "web-live", surface: "print:doses", tier: "l1" }),
  VerifyCanon: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  Pack: Object.freeze({ kind: "web-live", surface: "share:offline", tier: "l1" }),
  NewLang: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  NewWork: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  Census: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  ExtractRosetta: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  CompleteBible: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  ModernizeRegister: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  AuditExternal: Object.freeze({ kind: "web-live", surface: "datos:validator", tier: "l2" }),
  ApplyPatch: Object.freeze({ kind: "web-live", surface: "workshop:patch", tier: "l1" }),
  CldfMirror: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  ExportTaller: Object.freeze({ kind: "editor-cli", surface: "ci", tier: "cli" }),
  StealthPack: Object.freeze({ kind: "web-live", surface: "print:doses", tier: "l1" }),
  VerifyPack: Object.freeze({ kind: "web-live", surface: "share:verify", tier: "l1" }),
  ModernizeAudit: Object.freeze({ kind: "web-live", surface: "datos:audit", tier: "l2" }),
  ElicitSession: Object.freeze({ kind: "web-live", surface: "datos:cascade", tier: "l2" }),
  ApplyCascade: Object.freeze({ kind: "l2-only", surface: "datos:cascade", tier: "l2" }),
  SyncJsConstants: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  TriageInbox: Object.freeze({ kind: "cli-ci-only", surface: "datos:inbox-triage", tier: "l2" }),
  ExportArchivePdf: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  ExportEvangeliosV2: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
  CompileFelicesPack: Object.freeze({ kind: "cli-ci-only", surface: "ci", tier: "cli" }),
});

export function resolveCliSurfaceKind(commandName = "") {
  const key = String(commandName || "").trim();
  const hit = CLI_BRIDGE_SURFACE_MAP[key];
  return hit ? { command: key, ...hit } : { command: key, kind: "cli-ci-only", surface: "ci", tier: "cli" };
}

/**
 * Tablas válidas de destino técnico L2 (`/datos/#<hash>`) para enlace PutGet sin bucle.
 */
export const L2_LAB_ROUTES = Object.freeze({
  validator: "datos/#validador",
  census: "datos/#censo",
  authenticity: "datos/#autenticidad",
  exegesis: "datos/#estudio",
  observatory: "datos/#censo",
  workshop: "datos/#validador",
});
