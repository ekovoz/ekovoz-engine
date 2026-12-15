import { resolveEvangeliosRehydrateTarget } from "./evangelios.js";

// --- [human_labels.js] ---
// ============================================================================
// web/mostrador/human_labels.js — Capa L0 Pura de Humanización Filológica
// Decisión D9-R5 (9A) · SLICE-R5-10: Diccionario puro sin dependencias DOM/Store
// (LCOM4 = 1, out_deg = 0). Erradica fugas INV-ERG-20 en nodos primarios.
// ============================================================================

const HUMAN_PHILOLOGY_LABELS = Object.freeze({
  LXX_VG_MT: Object.freeze({
    es: "Comparación de manuscritos antiguos (Hebreo, Griego y Vulgata)",
    en: "Ancient manuscript comparison (Hebrew, Greek & Vulgate)",
  }),
  KETIV_QERE: Object.freeze({
    es: "Nota de lectura tradicional",
    en: "Traditional reading note",
  }),
  VERSIFICATION: Object.freeze({
    es: "Diferencia de numeración entre biblias",
    en: "Verse numbering difference",
  }),
  TR_SUPPLEMENT: Object.freeze({
    es: "Frase conservada en tradición bizantina",
    en: "Phrase preserved in Byzantine tradition",
  }),
  SURFACE_VARIANT: Object.freeze({
    es: "Variante de redacción superficial",
    en: "Surface wording variant",
  }),
  UNMATCHED: Object.freeze({
    es: "Expresión pendiente de enlace directo",
    en: "Phrase awaiting direct link",
  }),
  SRGNT: Object.freeze({
    es: "Texto griego fuente",
    en: "Greek source text",
  }),
  TAGNT: Object.freeze({
    es: "Texto griego anotado",
    en: "Annotated Greek text",
  }),
  WLC: Object.freeze({
    es: "Texto hebreo fuente",
    en: "Hebrew source text",
  }),
  TAHOT: Object.freeze({
    es: "Texto hebreo anotado",
    en: "Annotated Hebrew text",
  }),
  "NSM-65": Object.freeze({
    es: "Sentido básico universal",
    en: "Universal core meaning",
  }),
  ECO1: Object.freeze({
    es: "Transferencia óptica compacta",
    en: "Compact optical transfer",
  }),
  ECOM: Object.freeze({
    es: "Enlace óptico multiparte",
    en: "Multi-part optical link",
  }),
  "TRILITERAL-SEMITIC": Object.freeze({
    es: "Raíz consonántica semítica",
    en: "Semitic consonantal root",
  }),
  "0 BYTES AUDIO": Object.freeze({
    es: "Lectura ligera sin audio",
    en: "Lightweight text-only guide",
  }),
  PASS: Object.freeze({
    es: "Verificado",
    en: "Verified",
  }),
  "OFFLINE FONT PACK": Object.freeze({
    es: "Fuentes para lectura sin conexión",
    en: "Offline reading fonts",
  }),
  SUBCLADES: Object.freeze({
    es: "Subfamilias lingüísticas",
    en: "Language subfamilies",
  }),
  CC0: Object.freeze({
    es: "Dominio público abierto",
    en: "Open public domain",
  }),
  TOKEN: Object.freeze({
    es: "Palabra",
    en: "Word",
  }),
  "CRDT WAL": Object.freeze({
    es: "Registro de revisiones",
    en: "Revision history log",
  }),
  "MACRO-TANDA": Object.freeze({
    es: "Bloque completo de impresión",
    en: "Full print bundle",
  }),
  "SAUVOLA K=0.25": Object.freeze({
    es: "Nitidez para fotocopias",
    en: "Photocopy legibility boost",
  }),
  SAUVOLA: Object.freeze({
    es: "Nitidez de fotocopia",
    en: "Photocopy clarity",
  }),
  CPL: Object.freeze({
    es: "Caracteres por línea",
    en: "Characters per line",
  }),
  "8/8 PASS": Object.freeze({
    es: "8 controles de calidad aprobados",
    en: "8 quality checks passed",
  }),
  "BERNA 15.3": Object.freeze({
    es: "Sello público de autoría abierta",
    en: "Public open-authorship seal",
  }),
  "14+2": Object.freeze({
    es: "16 ediciones listas para imprimir",
    en: "16 print-ready editions",
  }),
  RUNG1SWADESHANDNSM65: Object.freeze({
    es: "Nivel 1 · Vocabulario básico",
    en: "Stage 1 · Core words",
  }),
  "CELF-250": Object.freeze({
    es: "Revisión comunitaria (250 versículos)",
    en: "Community review (250 verses)",
  }),
  "CHRF++": Object.freeze({
    es: "Calibración de fidelidad textual",
    en: "Text fidelity calibration",
  }),
  "CRC-16": Object.freeze({
    es: "Verificación de integridad de audio",
    en: "Audio integrity check",
  }),
  "MATRIX_TIER0.EKPACK": Object.freeze({
    es: "Texto fuente original (15 columnas)",
    en: "Original study text (15 columns)",
  }),
  "BRIDGE: AUTO": Object.freeze({
    es: "Puente: Automático",
    en: "Bridge: Auto",
  }),
  "BÓVEDA PRO": Object.freeze({
    es: "Bóveda y verificación",
    en: "Vault & verification",
  }),
  UBS: Object.freeze({
    es: "Ediciones textuales internacionales",
    en: "International textual editions",
  }),
  QRSTREAMSESION: Object.freeze({
    es: "Receptor óptico por cámara",
    en: "Optical camera receiver",
  }),
  QRSTREAMSESSION: Object.freeze({
    es: "Receptor óptico por cámara",
    en: "Optical camera receiver",
  }),
  SAUVOLA_KANUNGO: Object.freeze({
    es: "Calibración de nitidez en copias",
    en: "Photocopy legibility check",
  }),
  OPENTIMESTAMPS: Object.freeze({
    es: "Sello público de fecha e integridad",
    en: "Public date & integrity seal",
  }),
  SBLGNT: Object.freeze({
    es: "Texto griego fuente",
    en: "Greek source text",
  }),
  "01_UTO_AZTECAN": Object.freeze({
    es: "Familia lingüística Uto-Azteca",
    en: "Uto-Aztecan language family",
  }),
});

export function isExpertVocabularyEnabled(searchStr = "") {
  return /(?:^|[?&])expert=1(?:&|$)/i.test(String(searchStr || ""));
}

/**
 * Política de copy consciente del plano (`SLICE-EKO-HIG13-19..20`): cero jerga dev en Lectura, trazabilidad completa en Estudio Pro.
 */
export function formatCopyForSurfacePlane(editorialCopy = "", technicalCopy = "", stateOrSearch = null) {
  const isTech = typeof stateOrSearch === "string"
    ? /(?:^|[?&])(?:mode=studio|expert=1)(?:&|$)/i.test(stateOrSearch)
    : Boolean(stateOrSearch?.surfacePlane === "technical" || stateOrSearch?.workspaceMode === "studio");
  return isTech ? String(technicalCopy ?? editorialCopy ?? "") : String(editorialCopy ?? technicalCopy ?? "");
}

export function humanizeTechnicalCode(rawCode, uiLocale = "es", { register = "human" } = {}) {
  const clean = String(rawCode || "").trim();
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  if (!clean) return isEn ? "Manuscript note" : "Nota textual";
  const upper = clean.toUpperCase();
  const direct = HUMAN_PHILOLOGY_LABELS[upper] || HUMAN_PHILOLOGY_LABELS[clean];
  const humanText = direct ? (isEn ? direct.en : direct.es) : (isEn ? "Manuscript variant note" : "Nota de tradición textual");
  if (String(register || "human").toLowerCase() === "scientific") {
    return direct ? `${clean} — ${humanText}` : clean;
  }
  return humanText;
}

/**
 * Normaliza etiquetas visibles en DOM para erradicar fugas técnicas INV-ERG-20 en los renderizadores
 * y respeta registro dual (`human` en L1 vs `scientific` en Estudio L2).
 */
export function humanizeUiCopy(rawText, uiLocale = "es", { allowExpert = false, register = "human" } = {}) {
  const src = String(rawText ?? "");
  if (!src || allowExpert || String(register || "human").toLowerCase() === "scientific") return src;
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const replacements = [
    [/\b(?:Estrato|Stratum)\s+[123]\s*·\s*/gi, ""],
    [/\bPrimitivos Semánticos Universales NSM-65\b/gi, isEn ? "Universal Core Meanings" : "Sentido básico universal"],
    [/\bUniversal Semantic Primitives NSM-65\b/gi, "Universal Core Meanings"],
    [/\bNSM-65\b/gi, isEn ? "Core meaning" : "Sentido básico"],
    [/\bZero-Truncation(?:=OK)?\b/gi, isEn ? "Complete text verified" : "Texto completo verificado"],
    [/\bP1\.\.P8\b/g, isEn ? "8 quality checks" : "8 controles de calidad"],
    [/\bMATTR(?:50)?\b/g, isEn ? "Vocabulary richness" : "Riqueza de vocabulario"],
    [/\bchrF\+\+/gi, isEn ? "Translation fidelity" : "Fidelidad textual"],
    [/\bCRDT\s+WAL\b/gi, isEn ? "Revision log" : "Registro de revisiones"],
    [/\bSRGNT\b/gi, isEn ? "Greek source text" : "Texto griego fuente"],
    [/\b4N\b/g, isEn ? "Folded booklet" : "Cuadernillo doblado"],
    [/\bE2E\b/g, isEn ? "Verified flow" : "Flujo verificado"],
    [/\bext=0\b/gi, isEn ? "Offline ready" : "Listo sin red"],
    [/\b12\s*[×x]\s*16\b/g, isEn ? "Script layouts" : "Estilos de página"],
    [/\bCELF-250\b/gi, isEn ? "250-step community guide" : "Guía comunitaria (250 pasos)"],
    [/\bQrStreamSession\b/gi, isEn ? "Optical camera link" : "Enlace óptico por cámara"],
    [/\bBerna 15\.3\b/gi, isEn ? "open-authorship verification" : "verificación abierta de autoría"],
    [/\bBerne 15\.3\b/gi, "open-authorship verification"],
    [/\bMacro-Tanda\s*(?:MT-\d+)?\b/gi, isEn ? "Print bundle" : "Paquete de impresión"],
    [/\((?:6\s+Tradiciones Textuales\s*)?UBS\)/gi, isEn ? "(Historical Manuscript Traditions)" : "(Tradiciones Textuales Históricas)"],
    [/\bUBS\b/g, isEn ? "Historical Editions" : "Ediciones Históricas"],
    [/\bOpenTimestamps\b/gi, isEn ? "public integrity records" : "sellos públicos de fecha"],
    [/\b01_UTO_AZTECAN\b/gi, isEn ? "Uto-Aztecan language family" : "Familia lingüística Uto-Azteca"],
    [/\bSauvola \+ Kanungo\b/gi, isEn ? "photocopy clarity model" : "simulación de fotocopia rural"],
    [/\bNT\+Taller OT\b/gi, isEn ? "NT verified + OT workbook" : "NT verificado + taller AT"],
    [/\bWLC\b/g, isEn ? "Hebrew source" : "Hebreo fuente"],
    [/\bSBLGNT\b/g, isEn ? "Greek source" : "Griego fuente"],
    [/\bTaller comunitario OT\b/gi, isEn ? "OT community workshop" : "Taller comunitario AT"],
    [/\b8\/8 PASS\b/g, isEn ? "8/8 checks verified" : "8/8 controles verificados"],
    [/\bPASS\b/g, isEn ? "Verified" : "Verificado"],
    [/Sistemático\s*1\/16\s*·\s*Paridad\s*0/gi, isEn ? "Safe optical transfer · block 1/16" : "Transferencia óptica segura · bloque 1/16"],
    [/(\d+)\s*WPM\b/gi, isEn ? "$1 WPM" : "$1 ppm"],
    [/\bBridge\s*\(([a-zA-Z-]+)\)/g, (_, code) => (isEn ? `Bridge (${String(code).toUpperCase()})` : `Lengua puente (${String(code).toLowerCase()})`)],
    [/\bJSONL\s*\/\s*SHA-256\b/gi, isEn ? "Signed audit log" : "Bitácora verificada"],
    [/\bL2 Glosa lingüística:\s*HR\/Ncfsa\b/gi, isEn ? "Grammatical detail in Study" : "Detalle gramatical en Estudiar"],
    [/\bPRIM:\s*/gi, isEn ? "Core meaning: " : "Sentido básico: "],
    [/\s*\(?0 Bytes Audio\)?/gi, ""],
    [/\bB01\s*[·:]\s*/g, ""],
    [/\bEipen\s*L\s*=\s*[\d.,]+/gi, isEn ? "Contemporary flow" : "Fluidez actual"],
    [/\bAoA\s*=\s*[\d.,]+/gi, isEn ? "Everyday vocabulary" : "Vocabulario cotidiano"],
    [/\bMDD\s*=\s*[\d.,]+/gi, isEn ? "Clear sentence structure" : "Oración directa"],
    [/\bPrev\s*=\s*[\d.,]+/gi, isEn ? "Common usage" : "Uso frecuente"],
    [/\bProtestantKjv\b/gi, isEn ? "Standard 66-book edition" : "Edición clásica (66 libros)"],
    [/\bASJP\s*LDND\b/gi, isEn ? "Shared lexical roots" : "Raíces compartidas"],
    [/\bCLDF\b/g, isEn ? "Open word-list package" : "Glosario abierto"],
    [/\bmacula_hebrew_tsv\b/gi, isEn ? "Annotated Biblical Hebrew (MACULA)" : "Hebreo Bíblico Anotado (MACULA)"],
    [/\bmacula_greek_sblgnt_tsv\b/gi, isEn ? "Annotated Greek SBLGNT (MACULA)" : "Griego SBLGNT Anotado (MACULA)"],
    [/\btahot_[a-z0-9_]+\b/gi, isEn ? "Annotated Hebrew Lexicon (TAHOT)" : "Léxico Hebreo Anotado (TAHOT)"],
    [/\btagnt_[a-z0-9_]+\b/gi, isEn ? "Annotated Greek Lexicon (TAGNT)" : "Léxico Griego Anotado (TAGNT)"],
    [/\bubsicap_eng_json\b/gi, isEn ? "Versification Rules (UBS)" : "Reglas de Versificación (UBS)"],
    [/\bheb_delitzsch_base_osis\b/gi, isEn ? "Hebrew New Testament (Delitzsch)" : "Nuevo Testamento Hebreo (Delitzsch)"],
    [/\bdelitzsch_index_db_js\b/gi, isEn ? "Hebrew↔Greek Cross Index (Delitzsch)" : "Índice Cruzado Hebreo↔Griego (Delitzsch)"],
    [/\blxx_swete_1930_[a-z0-9_]+\b/gi, isEn ? "Greek Septuagint (Swete 1930)" : "Septuaginta Griega (Swete 1930)"],
    [/\bapuntes_lectura_(\d+)(?:\.pdf)?\b/gi, (_, ch) => (isEn ? `Reading notes (ch. ${ch})` : `Apuntes de lectura (cap. ${ch})`)],
    [/\bcountry_noahs_ark(?:\.json)?\b/gi, isEn ? "Country coverage data" : "Datos de cobertura por país"],
    [/\.json\.zst\b/gi, isEn ? " (compressed pack)" : " (paquete comprimido)"],
    [/\bchrF\+\+/gi, isEn ? "textual fidelity" : "fidelidad textual"],
  ];
  let out = src;
  for (const [rx, sub] of replacements) {
    out = out.replace(rx, sub);
  }
  return out.replace(/\s{2,}/g, " ").trim();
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
  return humanizeUiCopy(clean, uiLocale);
}

const HUMAN_METRIC_LABELS = Object.freeze({
  eipen: Object.freeze({ es: "Fluidez contemporánea", en: "Contemporary reading flow" }),
  eipen_l: Object.freeze({ es: "Fluidez contemporánea", en: "Contemporary reading flow" }),
  aoa: Object.freeze({ es: "Edad natural de vocabulario", en: "Natural word age" }),
  mdd: Object.freeze({ es: "Cercanía gramatical", en: "Sentence directness" }),
  prev: Object.freeze({ es: "Uso cotidiano", en: "Everyday usage" }),
  prevalence: Object.freeze({ es: "Uso cotidiano", en: "Everyday usage" }),
  cldf: Object.freeze({ es: "Glosario abierto", en: "Open word-list package" }),
  asjp: Object.freeze({ es: "Raíces compartidas", en: "Shared lexical roots" }),
  b01: Object.freeze({ es: "Edición principal", en: "Standard edition" }),
});

export function formatHumanMetricLabel(metricKey = "", rawValue = "", uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const key = String(metricKey || "").trim().toLowerCase();
  const entry = HUMAN_METRIC_LABELS[key] || { es: "Indicador editorial", en: "Editorial indicator" };
  const title = isEn ? entry.en : entry.es;
  const valStr = String(rawValue ?? "").trim();
  return valStr ? `${title}: ${valStr}` : title;
}

export function formatEditorialTraditionLabel(traditionKey = "", uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const clean = String(traditionKey || "").trim();
  const norm = clean.toLowerCase();
  if (norm === "protestantkjv" || norm === "protestant" || norm === "protestant-66") {
    return isEn ? "Standard 66-book edition" : "Edición clásica (66 libros)";
  }
  if (norm === "catholic" || norm === "lxx") {
    return isEn ? "Greek heritage canon" : "Canon griego histórico";
  }
  if (norm === "orthodox") {
    return isEn ? "Eastern historical canon" : "Canon histórico oriental";
  }
  return clean || (isEn ? "Complete Biblical canon" : "Canon bíblico completo");
}

export function formatIsoLangPillBadge(langCode = "", label = "", { prefix = "" } = {}) {
  const iso = String(langCode || "").trim().toUpperCase();
  const tag = iso ? `<span class="ek-iso-tag">${iso}</span>` : "";
  const pre = prefix ? `${prefix} ` : "";
  return `${pre}${tag}${String(label || "").trim()}`.trim();
}

const SAUVOLA_STEP_LABELS = Object.freeze({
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

export function formatVaultEditionMetadata(pack = {}, uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const lang = String(pack?.lang || pack?.code || "es").trim();
  const defaultBooks = lang.toLowerCase() === "stp" ? 27 : 66;
  const booksCount = Number(pack?.booksCount || pack?.books || defaultBooks);
  const labelMap = { es: "Español", "es-1909": "Español (1909)", en: "English", pt: "Português", fr: "Français", de: "Deutsch", it: "Italiano", he: "עברית", grc: "Ελληνικά", stp: "O'dam (Tepehuano)" };
  const langName = labelMap[lang.toLowerCase()] || lang.toUpperCase();
  const scope = (lang.toLowerCase() === "stp" && booksCount <= 27)
    ? (isEn ? `${booksCount} books (NT)` : `${booksCount} libros (NT)`)
    : (booksCount >= 66 ? (isEn ? "66 books" : "66 libros") : `${booksCount} ${isEn ? "books" : "libros"}`);
  const note = pack?.subsettedBiblical
    ? (isEn ? "embedded script fonts" : "fuentes incluidas")
    : pack?.installed
      ? (isEn ? "on this device" : "en este dispositivo")
      : (isEn ? "available in catalog" : "disponible en catálogo");
  return `${langName} · ${scope} · ${note}`;
}

export function formatFormulaicTemplateCopy(template = {}, uiLocale = "es") {
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const rawCategory = String(template?.category || template?.template_id || "").trim();
  const cleanCategory = humanizeUiCopy(rawCategory.replace(/_/g, " "), uiLocale) || (isEn ? "Canonical pattern" : "Patrón canónico");
  const rawSkeleton = String(template?.parameterized_skeleton || "").trim();
  const slotMap = isEn
    ? {
        ACT_OF_GOD_CLAUSE: "an act of God",
        ANCESTOR: "a patriarch",
        CAPITAL_CITY: "a capital city",
        CLAN_OR_FAMILY: "a clan or family",
        DESCENDANT: "a descendant",
        CITY_NAME: "a city",
        DURATION: "a length of time",
        KING: "a king",
        KING_NAME: "a king",
        LEADER_NAME: "a leader's name",
        NUMBER_COUNT: "a counted number",
        ORDINAL_DAY: "an ordinal day (e.g. third day)",
        PREDECESSOR: "a predecessor",
        MOTHER: "a mother",
        QUEEN_MOTHER: "the queen mother",
        SYNC_KING: "a contemporary king",
        TRIBE: "a tribe",
        NATION: "a people",
        OFFERING: "an offering",
        DAY: "a day",
        YEAR_SYNC: "a synchronism year",
      }
    : {
        ACT_OF_GOD_CLAUSE: "un hecho obrado por Dios",
        ANCESTOR: "un patriarca",
        CAPITAL_CITY: "la ciudad principal",
        CLAN_OR_FAMILY: "un clan o familia",
        DESCENDANT: "su descendiente",
        CITY_NAME: "una ciudad",
        DURATION: "un tiempo determinado",
        KING: "un rey",
        KING_NAME: "un rey",
        LEADER_NAME: "nombre del dirigente",
        NUMBER_COUNT: "una cantidad contada",
        ORDINAL_DAY: "día ordinal (ej. tercer día)",
        PREDECESSOR: "su antecesor",
        MOTHER: "su madre",
        QUEEN_MOTHER: "la reina madre",
        SYNC_KING: "un rey contemporáneo",
        TRIBE: "una tribu",
        NATION: "un pueblo",
        OFFERING: "una ofrenda",
        DAY: "un día",
        YEAR_SYNC: "un año de referencia",
      };
  const cleanSkeleton = rawSkeleton
    .replace(/\{YEARS(?:_\d+)?\}/gi, isEn ? "several years" : "ciertos años")
    .replace(/\{([A-Z0-9_]+)\}/g, (_, tok) => {
      const upper = String(tok || "").toUpperCase();
      return slotMap[upper] || upper.replace(/_/g, " ").toLowerCase();
    })
    .replace(/\s{2,}/g, " ")
    .trim();
  return { categoryLabel: cleanCategory, skeletonText: cleanSkeleton };
}

// --- [chrome_static_i18n.js] ---
// ============================================================================
// web/mostrador/chrome_static_i18n.js — Costura C3 (`D9-V2LAP`, LCOM4 ∂(C)=0)
// Traducción determinista de rótulos estáticos del cromo bilingüe y obras hermanas.
// ============================================================================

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
  const diaSummary = getEl("diachronicSubstitutionsSummary");
  if (diaSummary) {
    diaSummary.textContent = pick("study.diachronic_summary", "Ver sustituciones 1909 → Siglo XXI en este capítulo", "View 1909 → 21st Century substitutions in this chapter");
  }
  if (state && !state._evangeliosBootDefer && typeof state.hydrateEvangeliosSection === "function" && state.activeWork === "evangelios") {
    state.hydrateEvangeliosSection(...resolveEvangeliosRehydrateTarget(state));
  }
}

// --- [i18n.js] ---
// web/mostrador/i18n.js — Motor de internacionalización de la interfaz (Ronda 20, S07, Decisión D11).
//
// Principios:
//   - Idioma de la interfaz (UI) ≠ idioma de lectura (contenido). Este módulo solo gobierna la UI.
//   - Inglés por defecto: el HTML se entrega en inglés; los demás catálogos se cargan bajo demanda.
//   - Negociación RFC 4647 (lookup) con guardas de escritura y padres CLDR; nunca se sirve una
//     escritura que el lector no pidió (zh-TW no recibe zh-Hans).
//   - Plurales con Intl.PluralRules y números con Intl.NumberFormat (0 KB de librería).
//   - Los mensajes nunca contienen HTML: se aplican con textContent.
//
// Sin dependencias de Node: funciona igual en el navegador y en `node --test`.

export const DEFAULT_LOCALE = "en";

/** Alias ISO 639-1 (navegador) -> catálogo ISO 639-3 (o viceversa) en web/i18n/. */
export const UI_CATALOG_LANGUAGE_ALIASES = Object.freeze({
  vi: "vie",
  my: "mya",
  ne: "npi",
  lo: "lao",
  ha: "hau",
  swh: "sw",
});

/** Subetiquetas probables (CLDR likelySubtags) para idiomas cuya escritura decide el texto. */
const LIKELY_SCRIPT_BY_LANGUAGE = {
  zh: "Hans",
  sr: "Cyrl",
  pa: "Guru",
  uz: "Latn",
  az: "Latn",
  ha: "Latn",
  hau: "Latn",
  mn: "Cyrl",
};

/** Escritura implícita por región (CLDR likelySubtags) para los idiomas con más de una escritura. */
const SCRIPT_BY_LANGUAGE_REGION = {
  zh: { TW: "Hant", HK: "Hant", MO: "Hant", CN: "Hans", SG: "Hans", MY: "Hans" },
  pa: { PK: "Arab", IN: "Guru" },
  sr: { ME: "Latn", RS: "Cyrl", BA: "Cyrl" },
  uz: { AF: "Arab", UZ: "Latn" },
  az: { IR: "Arab", AZ: "Latn" },
  ha: { SD: "Arab", NG: "Latn", NE: "Latn" },
};

/** Padres explícitos de CLDR (parentLocales) que no se obtienen truncando la etiqueta. */
const CLDR_PARENT_LOCALES = {
  "es-MX": "es-419",
  "es-AR": "es-419",
  "es-CO": "es-419",
  "es-CL": "es-419",
  "es-PE": "es-419",
  "es-US": "es-419",
  "es-419": "es",
  "pt-AO": "pt-PT",
  "pt-MZ": "pt-PT",
  "pt-PT": "pt",
  "en-IN": "en-001",
  "en-GB": "en-001",
  "en-AU": "en-001",
  "en-001": "en",
};

/** Descompone una etiqueta BCP 47 en idioma, escritura y región (sin validar el registro IANA). */
function parseTag(tag) {
  const parts = String(tag || "")
    .trim()
    .replace(/_/g, "-")
    .split("-")
    .filter(Boolean);
  const language = (parts.shift() || "").toLowerCase();
  let script = null;
  let region = null;
  for (const part of parts) {
    if (!script && /^[A-Za-z]{4}$/.test(part)) {
      script = part[0].toUpperCase() + part.slice(1).toLowerCase();
    } else if (!region && /^([A-Za-z]{2}|\d{3})$/.test(part)) {
      region = part.toUpperCase();
    }
  }
  return { language, script, region };
}

/** Normaliza una etiqueta a la forma canónica `idioma[-Escritura][-REGIÓN]`. */
function canonicalTag(tag) {
  const { language, script, region } = parseTag(tag);
  return [language, script, region].filter(Boolean).join("-");
}

/** Escritura efectiva de una etiqueta: explícita, implícita por región o probable por idioma. */
export function effectiveScript(tag) {
  const { language, script, region } = parseTag(tag);
  if (script) return script;
  if (region && SCRIPT_BY_LANGUAGE_REGION[language] && SCRIPT_BY_LANGUAGE_REGION[language][region]) {
    return SCRIPT_BY_LANGUAGE_REGION[language][region];
  }
  return LIKELY_SCRIPT_BY_LANGUAGE[language] || null;
}

/** Cadena de búsqueda de una etiqueta: padres CLDR, escritura probable y truncamiento, sin cruzar de escritura. */
export function lookupChain(tag) {
  const chain = [];
  const { language, script } = parseTag(tag);
  const effScript = effectiveScript(tag);
  let current = canonicalTag(tag);
  while (current) {
    if (!chain.includes(current)) chain.push(current);
    if (CLDR_PARENT_LOCALES[current]) {
      current = CLDR_PARENT_LOCALES[current];
      continue;
    }
    const cut = current.lastIndexOf("-");
    if (cut > 0) {
      const next = current.slice(0, cut);
      if (next === language && !script && effScript) {
        const withScript = `${language}-${effScript}`;
        if (!chain.includes(withScript)) chain.push(withScript);
      }
      current = next;
    } else {
      if (current === language && !script && effScript) {
        const withScript = `${language}-${effScript}`;
        if (!chain.includes(withScript)) chain.push(withScript);
      }
      current = "";
    }
  }
  return chain;
}

/**
 * Elige el mejor locale disponible para la lista de preferencias del usuario (RFC 4647 lookup).
 * Un candidato solo es válido si su escritura efectiva coincide con la del pedido.
 */
export function negotiate(requested, available, fallback = DEFAULT_LOCALE) {
  const wanted = (Array.isArray(requested) ? requested : [requested]).filter(Boolean);
  const byCanonical = new Map(available.map((code) => [canonicalTag(code).toLowerCase(), code]));
  for (const tag of wanted) {
    const wantedScript = effectiveScript(tag);
    for (const candidate of lookupChain(tag)) {
      const key = candidate.toLowerCase();
      const aliased = UI_CATALOG_LANGUAGE_ALIASES[key];
      const hit = byCanonical.get(key) || (aliased ? byCanonical.get(aliased) : undefined);
      if (!hit) continue;
      const candidateScript = effectiveScript(hit);
      if (wantedScript && candidateScript && wantedScript !== candidateScript) continue;
      return hit;
    }
  }
  return available.includes(fallback) ? fallback : available[0];
}

function findClosingBrace(text, openIndex) {
  let depth = 0;
  for (let i = openIndex; i < text.length; i++) {
    if (text[i] === "{") depth += 1;
    else if (text[i] === "}") {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  return -1;
}

function parsePluralOptions(body) {
  const options = {};
  let i = 0;
  while (i < body.length) {
    while (i < body.length && /\s/.test(body[i])) i += 1;
    const start = i;
    while (i < body.length && !/[\s{]/.test(body[i])) i += 1;
    const selector = body.slice(start, i);
    while (i < body.length && /\s/.test(body[i])) i += 1;
    if (body[i] !== "{" || !selector) break;
    const end = findClosingBrace(body, i);
    if (end < 0) break;
    options[selector] = body.slice(i + 1, end);
    i = end + 1;
  }
  return options;
}

/**
 * Formatea un mensaje con el subconjunto de ICU MessageFormat admitido:
 * `{nombre}` y `{n, plural, =0 {…} one {…} other {…}}` (con `#` = número formateado).
 */
export function formatMessage(message, params = {}, locale = DEFAULT_LOCALE) {
  let out = "";
  let i = 0;
  const text = String(message);
  while (i < text.length) {
    const ch = text[i];
    if (ch !== "{") {
      out += ch;
      i += 1;
      continue;
    }
    const end = findClosingBrace(text, i);
    if (end < 0) {
      out += text.slice(i);
      break;
    }
    const inner = text.slice(i + 1, end);
    const pluralMatch = /^\s*(\w+)\s*,\s*plural\s*,([\s\S]*)$/.exec(inner);
    if (pluralMatch) {
      const value = Number(params[pluralMatch[1]]);
      const options = parsePluralOptions(pluralMatch[2]);
      const category = new Intl.PluralRules(locale).select(value);
      const chosen = options[`=${value}`] ?? options[category] ?? options.other ?? "";
      const formattedNumber = new Intl.NumberFormat(locale).format(value);
      out += formatMessage(chosen.replace(/#/g, formattedNumber), params, locale);
    } else {
      const name = inner.trim();
      const value = params[name];
      if (typeof value === "number") out += new Intl.NumberFormat(locale).format(value);
      else if (value !== undefined && value !== null) out += String(value);
      else out += `{${name}}`;
    }
    i = end + 1;
  }
  return out;
}

function extractMessagesDict(catalog) {
  if (!catalog || typeof catalog !== "object") return null;
  if (catalog.messages && typeof catalog.messages === "object") return catalog.messages;
  return catalog;
}

/**
 * Crea un motor de i18n. Soporta tanto `loadCatalog(locale)` asíncrono como catálogos precargados
 * (`{ locale, catalog, fallbackCatalog }` o `{ locale, catalogs }`).
 */
export function createI18n(opts = {}) {
  const {
    loadCatalog: userLoadCatalog,
    available: userAvailable,
    defaultLocale = DEFAULT_LOCALE,
    locale: initialLocale,
    catalog: singleCatalog,
    fallbackCatalog,
    catalogs: preloadedCatalogs,
  } = opts;

  const preloaded = new Map();
  if (preloadedCatalogs && typeof preloadedCatalogs === "object") {
    for (const [k, v] of Object.entries(preloadedCatalogs)) {
      if (v) preloaded.set(k, v);
    }
  }
  if (fallbackCatalog) preloaded.set(defaultLocale, fallbackCatalog);
  if (singleCatalog) preloaded.set(initialLocale || defaultLocale, singleCatalog);

  const loadCatalog =
    typeof userLoadCatalog === "function"
      ? userLoadCatalog
      : async (code) => preloaded.get(code) || null;

  const available = Array.isArray(userAvailable) && userAvailable.length > 0
    ? userAvailable
    : [...new Set([defaultLocale, ...(initialLocale ? [initialLocale] : []), ...preloaded.keys()])];

  const cache = new Map(preloaded);
  const missing = new Set();
  const initialCandidates = requestedUiLocales({
    search: opts.search || "",
    savedPreference: initialLocale || null,
    navigatorLanguages: Array.isArray(opts.navigatorLanguages) ? opts.navigatorLanguages : [],
  });
  let locale = initialCandidates[0] || initialLocale || defaultLocale;
  let chain = [...new Set([locale, defaultLocale])];

  async function catalogFor(code) {
    if (!cache.has(code)) {
      let loaded = (await loadCatalog(code)) || null;
      if (!loaded && (code === "en-XA" || code === "ar-XB")) {
        const baseCat = (await loadCatalog(defaultLocale)) || cache.get(defaultLocale);
        if (baseCat) loaded = pseudoLocalizeCatalog(baseCat, code);
      }
      cache.set(code, loaded);
    }
    return cache.get(code);
  }

  async function setLocale(requested) {
    const chosen = negotiate(requested, available, defaultLocale);
    const nextChain = [];
    for (const candidate of [...lookupChain(chosen), defaultLocale]) {
      const hit = available.find((code) => canonicalTag(code).toLowerCase() === candidate.toLowerCase());
      if (hit && !nextChain.includes(hit) && (await catalogFor(hit))) nextChain.push(hit);
    }
    if (!nextChain.includes(defaultLocale) && (await catalogFor(defaultLocale))) nextChain.push(defaultLocale);
    locale = nextChain[0] || defaultLocale;
    chain = nextChain;
    return locale;
  }

  function resolve(key) {
    for (const code of chain) {
      const dict = extractMessagesDict(cache.get(code));
      if (dict && typeof dict[key] === "string") {
        return { message: dict[key], from: code };
      }
    }
    return null;
  }

  function t(key, params = {}) {
    const hit = resolve(key);
    if (!hit) {
      missing.add(key);
      return key;
    }
    return formatMessage(hit.message, params, hit.from);
  }

  function meta() {
    const catalog = cache.get(locale);
    return (catalog && (catalog.meta || catalog._meta)) || { locale, dir: isRtlLocale(locale) ? "rtl" : "ltr" };
  }

  function coverage() {
    const base = extractMessagesDict(cache.get(defaultLocale)) || {};
    const own = extractMessagesDict(cache.get(locale)) || {};
    const keys = Object.keys(base).filter((k) => !k.startsWith("_"));
    if (keys.length === 0) return 0;
    const present = keys.filter((k) => typeof own[k] === "string").length;
    return present / keys.length;
  }

  function formatNumber(value, options = {}) {
    return new Intl.NumberFormat(locale, options).format(value);
  }

  function applyToDom(root, params = {}) {
    const doc = root && root.ownerDocument ? root.ownerDocument : root;
    const effectiveParams = {
      book: params.book || "JHN",
      chapter: params.chapter ?? 1,
      verse: params.verse ?? 1,
      lang: params.lang || locale,
      uiLocale: params.uiLocale || locale,
      ...params,
    };
    for (const el of root.querySelectorAll("[data-i18n]")) {
      const key = el.getAttribute("data-i18n");
      const hit = resolve(key);
      if (!hit) {
        missing.add(key);
        continue;
      }
      el.textContent = formatMessage(hit.message, effectiveParams, hit.from);
    }
    for (const el of root.querySelectorAll("[data-i18n-attr]")) {
      for (const pair of el.getAttribute("data-i18n-attr").split(";")) {
        const [attr, key] = pair.split(":").map((s) => s && s.trim());
        if (attr && key) {
          const hit = resolve(key);
          if (hit) {
            el.setAttribute(attr, formatMessage(hit.message, effectiveParams, hit.from));
          } else {
            missing.add(key);
          }
        }
      }
    }
    if (doc && doc.documentElement) {
      doc.documentElement.setAttribute("lang", locale);
      doc.documentElement.setAttribute("dir", meta().dir === "rtl" ? "rtl" : "ltr");
      if (typeof doc.documentElement.innerHTML === "string" && cache.size > 0) {
        const bij = verifyDataI18nCatalogBijection(
          doc.documentElement.innerHTML,
          Object.fromEntries(cache),
        );
        for (const key of bij.keys) {
          if (!resolve(key)) missing.add(key);
        }
      }
    }
  }

  return {
    setLocale,
    t,
    meta,
    coverage,
    formatNumber,
    applyToDom,
    get locale() {
      return locale;
    },
    get chain() {
      return [...chain];
    },
    get missingKeys() {
      return [...missing];
    },
  };
}

/**
 * Preferencias de UI en orden: `?ui=` en la URL, preferencia guardada solo si el usuario la activó,
 * y `navigator.languages`.
 */
export function requestedUiLocales({ search = "", savedPreference = null, navigatorLanguages = [] } = {}) {
  const params = new URLSearchParams(search);
  const fromUrl = params.get("ui");
  return [fromUrl, savedPreference, ...navigatorLanguages].filter((v) => typeof v === "string" && v.trim());
}

const PSEUDO_ACCENTS = {
  a: "á", b: "ƀ", c: "ç", d: "ð", e: "é", f: "ƒ", g: "ĝ", h: "ĥ", i: "í", j: "ĵ", k: "ķ", l: "ļ", m: "ɱ",
  n: "ñ", o: "ó", p: "þ", q: "ǫ", r: "ŕ", s: "š", t: "ţ", u: "ú", v: "ṽ", w: "ŵ", x: "ẋ", y: "ý", z: "ž",
  A: "Á", B: "Ɓ", C: "Ç", D: "Ð", E: "É", F: "Ƒ", G: "Ĝ", H: "Ĥ", I: "Í", J: "Ĵ", K: "Ķ", L: "Ļ", M: "Ṁ",
  N: "Ñ", O: "Ó", P: "Þ", Q: "Ǫ", R: "Ŕ", S: "Š", T: "Ţ", U: "Ú", V: "Ṽ", W: "Ŵ", X: "Ẋ", Y: "Ý", Z: "Ž",
};

function pseudoText(text, mode) {
  let out = "";
  let i = 0;
  while (i < text.length) {
    if (text[i] === "{") {
      const end = findClosingBrace(text, i);
      if (end > 0) {
        const inner = text.slice(i + 1, end);
        const plural = /^(\s*\w+\s*,\s*plural\s*,)([\s\S]*)$/.exec(inner);
        if (plural) {
          const options = parsePluralOptions(plural[2]);
          const rebuilt = Object.entries(options)
            .map(([sel, body]) => `${sel} {${pseudoText(body, mode)}}`)
            .join(" ");
          out += `{${plural[1]} ${rebuilt}}`;
        } else {
          out += text.slice(i, end + 1);
        }
        i = end + 1;
        continue;
      }
    }
    out += mode === "accented" ? PSEUDO_ACCENTS[text[i]] || text[i] : text[i];
    i += 1;
  }
  return out;
}

export function applyToDom(root, i18nInstance, params = {}) {
  if (i18nInstance && typeof i18nInstance.applyToDom === "function" && root && typeof root.querySelectorAll === "function") {
    i18nInstance.applyToDom(root, params);
    return;
  }
  if (!root || !i18nInstance) return;
  const docEl = root.documentElement;
  if (docEl && typeof docEl.setAttribute === "function") {
    const loc = i18nInstance.locale || "en";
    docEl.setAttribute("lang", loc);
    docEl.setAttribute("dir", isRtlLocale(loc) ? "rtl" : "ltr");
  }
}

const RTL_LANG_SET = new Set(["ar", "ur", "fa", "he", "ar-xb", "ps", "sd", "ug", "yi", "dv", "ckb"]);

/**
 * Biyección 1:1 `data-i18n` ↔ catálogos (`D1-R44`, `INV-ERG-25`): devuelve, por locale, las claves
 * `data-i18n="…"` del HTML estático que no existen como cadena en `catalog.messages`. Un resultado vacío
 * garantiza que `applyToDom` nunca deje texto obsoleto ni mezcle idiomas en el cromo.
 */
export function verifyDataI18nCatalogBijection(htmlText, catalogsByLocale = {}) {
  const keys = [...new Set([...String(htmlText || "").matchAll(/data-i18n="([^"]+)"/g)].map((m) => m[1].trim()))]
    .filter(Boolean)
    .sort();
  const missingByLocale = {};
  for (const [locale, catalog] of Object.entries(catalogsByLocale || {})) {
    const messages = extractMessagesDict(catalog);
    const missing = keys.filter((k) => typeof messages[k] !== "string" || messages[k].trim() === "");
    if (missing.length > 0) missingByLocale[locale] = missing;
  }
  return { keys, missingByLocale, ok: Object.keys(missingByLocale).length === 0 };
}

export function isRtlLocale(tag) {
  const clean = String(tag || "").trim().toLowerCase();
  if (RTL_LANG_SET.has(clean)) return true;
  const { language, script } = parseTag(tag);
  return RTL_LANG_SET.has(language) || script === "Arab" || script === "Hebr" || script === "Aran";
}

const NUMERAL_SCRIPT_LOCALES = {
  ar: "ar-EG",
  arb: "ar-EG",
  ckb: "ar-EG",
  fa: "fa-IR",
  pes: "fa-IR",
  prs: "fa-IR",
  ur: "fa-IR",
  hi: "hi-IN-u-nu-deva",
  mar: "hi-IN-u-nu-deva",
  mag: "hi-IN-u-nu-deva",
  mai: "hi-IN-u-nu-deva",
  npi: "hi-IN-u-nu-deva",
  asm: "bn-BD-u-nu-beng",
  beng: "bn-BD-u-nu-beng",
  mya: "my-MM-u-nu-mymr",
  tha: "th-TH-u-nu-thai",
  lao: "lo-LA-u-nu-laoo",
  guj: "gu-IN-u-nu-gujr",
  tam: "ta-IN-u-nu-tamldec",
  tel: "te-IN-u-nu-telu",
  kan: "kn-IN-u-nu-knda",
  knda: "kn-IN-u-nu-knda",
  mal: "ml-IN-u-nu-mlym",
  mlym: "ml-IN-u-nu-mlym",
};

export function formatLocalizedNumeralWeb(n, lang = "en") {
  const num = Number(n);
  if (!Number.isFinite(num)) return String(n ?? "");
  const clean = String(lang || "en").trim().toLowerCase().split("-")[0];
  try {
    const numLoc = clean === "bn" ? "bn-BD-u-nu-beng" : NUMERAL_SCRIPT_LOCALES[clean];
    if (numLoc) return new Intl.NumberFormat(numLoc, { useGrouping: false }).format(num);
  } catch {
    // fallback ASCII
  }
  return String(num);
}

/**
 * Pseudo-localización determinista de un catálogo (práctica estándar de QA de i18n):
 * `en-XA` acentúa cada letra y alarga el texto ~40 % (detecta textos fijos y desbordes a 360 px);
 * `ar-XB` envuelve cada mensaje en marcas RLM y declara `dir: rtl` (detecta roturas en derecha a izquierda).
 * Los marcadores `{nombre}` y las estructuras plurales se conservan intactos.
 */
export function pseudoLocalizeCatalog(catalog, locale) {
  const accented = locale === "en-XA";
  const messages = {};
  for (const [key, value] of Object.entries(catalog.messages || {})) {
    if (accented) {
      const body = pseudoText(value, "accented");
      const padding = "~".repeat(Math.max(1, Math.ceil(value.length * 0.4)));
      messages[key] = `[${body} ${padding}]`;
    } else {
      messages[key] = `\u200F${pseudoText(value, "plain")}\u200F`;
    }
  }
  return {
    meta: {
      ...(catalog.meta || {}),
      locale,
      autonym: locale,
      dir: accented ? "ltr" : "rtl",
      status: "pseudo",
    },
    messages,
  };
}

/**
 * Localiza de forma coherente el cromo primario de obras, el selector unificado
 * de idioma/corpus y los selectores de Felices / Evangelios (Apple HIG R36 — Decisiones 1A y 2A).
 */
export function localizeWorkChromeLabels(locale = DEFAULT_LOCALE) {
  const clean = String(locale || DEFAULT_LOCALE).trim().toLowerCase();
  const isEs = clean.startsWith("es");
  const isPt = clean.startsWith("pt");
  const isFr = clean.startsWith("fr");

  if (isEs) {
    return {
      bibliaTab: "Biblia (66)",
      felicesTab: "Dichas (8)",
      corpusPrefix: "Biblia",
      uiLabel: "Interfaz",
      compassBtn: "Brújula",
      dichaLabels: [
        "1 · Pobres en espíritu (Mt 5:3)",
        "2 · Los que lloran (Mt 5:4)",
        "3 · Mansos y humildes (Mt 5:5)",
        "4 · Hambre y sed de justicia (Mt 5:6)",
        "5 · Misericordiosos (Mt 5:7)",
        "6 · Limpios de corazón (Mt 5:8)",
        "7 · Pacificadores (Mt 5:9)",
        "8 · Perseguidos por la justicia (Mt 5:10)",
      ],
      plateLabels: [
        "Lámina 1 · El Umbral",
        "Lámina 2 · La Semilla",
        "Lámina 3 · El Renuevo",
        "Lámina 4 · El Fruto",
        "Lámina 5 · La Cosecha",
        "Lámina 6 · La Plenitud",
      ],
      openInBible: "Abrir Mateo 5 en Biblia",
      registerPulse: {
        siglo21: "Contemporáneo · Lectura clara",
        clasico: "Clásico · Tradición histórica",
        ninos: "Niños · Lectura guiada",
        facil: "Lectura fácil · Claridad máxima",
        original: "Texto original · Hebreo y Griego",
      },
    };
  }

  if (isPt) {
    return {
      bibliaTab: "Bíblia (66)",
      felicesTab: "Bem-aventuranças (8)",
      corpusPrefix: "Bíblia",
      uiLabel: "Interface",
      compassBtn: "Bússola",
      dichaLabels: [
        "1 · Humildes de espírito (Mt 5:3)",
        "2 · Os que choram (Mt 5:4)",
        "3 · Mansos (Mt 5:5)",
        "4 · Fome e sede de justiça (Mt 5:6)",
        "5 · Misericordiosos (Mt 5:7)",
        "6 · Limpos de coração (Mt 5:8)",
        "7 · Pacificadores (Mt 5:9)",
        "8 · Perseguidos pela justiça (Mt 5:10)",
      ],
      plateLabels: [
        "Lâmina 1 · O Limiar",
        "Lâmina 2 · A Semente",
        "Lâmina 3 · O Rebento",
        "Lâmina 4 · O Fruto",
        "Lâmina 5 · A Colheita",
        "Lâmina 6 · A Plenitude",
      ],
      openInBible: "Abrir Mateus 5 na Bíblia",
      registerPulse: {
        siglo21: "Contemporâneo · Leitura clara",
        clasico: "Clássico · Base histórica",
        ninos: "Crianças · Leitura guiada",
        facil: "Leitura fácil · Clareza máxima",
        original: "Texto original · Hebraico e Grego",
      },
    };
  }

  if (isFr) {
    return {
      bibliaTab: "Bible (66)",
      felicesTab: "Béatitudes (8)",
      corpusPrefix: "Bible",
      uiLabel: "Interface",
      compassBtn: "Boussole",
      dichaLabels: [
        "1 · Pauvres en esprit (Mt 5:3)",
        "2 · Ceux qui pleurent (Mt 5:4)",
        "3 · Doux (Mt 5:5)",
        "4 · Faim et soif de justice (Mt 5:6)",
        "5 · Miséricordieux (Mt 5:7)",
        "6 · Cœurs purs (Mt 5:8)",
        "7 · Artisans de paix (Mt 5:9)",
        "8 · Persécutés pour la justice (Mt 5:10)",
      ],
      plateLabels: [
        "Planche 1 · Le Seuil",
        "Planche 2 · La Semence",
        "Planche 3 · Le Bourgeon",
        "Planche 4 · Le Fruit",
        "Planche 5 · La Moisson",
        "Planche 6 · La Plénitude",
      ],
      openInBible: "Ouvrir Matthieu 5 dans la Bible",
      registerPulse: {
        siglo21: "Contemporain · Lecture claire",
        clasico: "Classique · Base historique",
        ninos: "Enfants · Lecture guidée",
        facil: "Lecture facile · Clarté maximale",
        original: "Texte original · Hébreu et Grec",
      },
    };
  }

  return {
    bibliaTab: "Bible (66)",
    felicesTab: "Beatitudes (8)",
    corpusPrefix: "Bible",
    uiLabel: "UI",
    compassBtn: "Compass",
    dichaLabels: [
      "1 · Poor in spirit (Matt 5:3)",
      "2 · Those who mourn (Matt 5:4)",
      "3 · The meek (Matt 5:5)",
      "4 · Hunger for righteousness (Matt 5:6)",
      "5 · The merciful (Matt 5:7)",
      "6 · Pure in heart (Matt 5:8)",
      "7 · The peacemakers (Matt 5:9)",
      "8 · Persecuted for righteousness (Matt 5:10)",
    ],
    plateLabels: [
      "Plate 1 · The Threshold",
      "Plate 2 · The Seed",
      "Plate 3 · The Shoot",
      "Plate 4 · The Fruit",
      "Plate 5 · The Harvest",
      "Plate 6 · The Fullness",
    ],
    openInBible: "Open Matthew 5 in Bible",
    registerPulse: {
      siglo21: "Contemporary · Clear reading",
      clasico: "Classic · Historical baseline",
      ninos: "Children · Guided reading",
      facil: "Easy read · Maximum clarity",
      original: "Original text · Hebrew & Greek",
    },
  };
}
