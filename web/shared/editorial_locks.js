// ============================================================================
// web/shared/editorial_locks.js — Auditor 8 Candados PDA y Lector DOCX L0 (0 deps DOM/L1)
// Compartido L1 ∩ L2 (`SLICE-AHIG26A-07..11`): PKZIP EOCD+CDH .docx reader,
// parseo USFM, 8 Candados P1..P8 y constantes de Taller/Censo CC0.
// ============================================================================

export const MAX_DOCX_BYTES = 8 * 1024 * 1024;
const MAX_DOCX_XML_OUT_BYTES = 16 * 1024 * 1024;

function decodeXmlEntities(raw = "") {
  return String(raw)
    .replace(/&#(\d+);/g, (_, d) => String.fromCodePoint(Math.min(0x10ffff, Number(d) || 32)))
    .replace(/&#x([0-9a-f]+);/gi, (_, h) => String.fromCodePoint(Math.min(0x10ffff, parseInt(h, 16) || 32)))
    .replace(/&lt;/g, "<")
    .replace(/&gt;/g, ">")
    .replace(/&quot;/g, '"')
    .replace(/&apos;/g, "'")
    .replace(/&amp;/g, "&");
}

function findZipEndOfCentralDirectory(u8) {
  const minOffset = Math.max(0, u8.byteLength - 65557);
  for (let i = u8.byteLength - 22; i >= minOffset; i -= 1) {
    if (u8[i] === 0x50 && u8[i + 1] === 0x4b && u8[i + 2] === 0x05 && u8[i + 3] === 0x06) {
      return i;
    }
  }
  return -1;
}

async function inflateRawBounded(compressedBytes, maxOutBytes = MAX_DOCX_XML_OUT_BYTES) {
  if (typeof DecompressionStream !== "function") {
    throw new Error("DecompressionStream('deflate-raw') unavailable in this environment");
  }
  const ds = new DecompressionStream("deflate-raw");
  const writer = ds.writable.getWriter();
  const reader = ds.readable.getReader();
  const writePromise = writer.write(compressedBytes).then(() => writer.close());
  const chunks = [];
  let total = 0;
  try {
    while (true) {
      const { value, done } = await reader.read();
      if (done) break;
      total += value.byteLength;
      if (total > maxOutBytes) {
        throw new Error(`DOCX uncompressed word/document.xml exceeds ${maxOutBytes} B anti-bomb limit`);
      }
      chunks.push(value);
    }
    await writePromise;
  } finally {
    try { writer.releaseLock(); } catch { }
    try { reader.releaseLock(); } catch { }
  }
  const out = new Uint8Array(total);
  let off = 0;
  for (const c of chunks) {
    out.set(c, off);
    off += c.byteLength;
  }
  return new TextDecoder("utf-8").decode(out);
}

function extractParagraphTextFromWordDocumentXml(xml = "") {
  const src = String(xml || "");
  const paragraphs = src.split(/<\/w:p>/i);
  const lines = [];
  for (const p of paragraphs) {
    const runs = [];
    for (const m of p.matchAll(/<w:t\b[^>]*>([\s\S]*?)<\/w:t>/gi)) {
      runs.push(decodeXmlEntities(m[1]));
    }
    const line = runs.join("").replace(/\s+/g, " ").trim();
    if (line) lines.push(line);
  }
  return lines.join("\n");
}

export async function extractDocxDocumentXmlText(inputBuffer) {
  const u8 = inputBuffer instanceof Uint8Array
    ? inputBuffer
    : inputBuffer instanceof ArrayBuffer
      ? new Uint8Array(inputBuffer)
      : null;
  if (!u8 || u8.byteLength < 22) throw new Error("Archivo .docx vacío o inválido.");
  if (u8.byteLength > MAX_DOCX_BYTES) {
    throw new Error(`Archivo .docx (${u8.byteLength} B) supera límite cliente de 8 MiB; usa ekovoz audit-external.`);
  }
  const eocdOffset = findZipEndOfCentralDirectory(u8);
  if (eocdOffset < 0) throw new Error("Cabecera ZIP EOCD (0x06054b50) no encontrada en .docx.");
  const view = new DataView(u8.buffer, u8.byteOffset, u8.byteLength);
  const totalEntries = view.getUint16(eocdOffset + 10, true);
  const cdSize = view.getUint32(eocdOffset + 12, true);
  const cdOffset = view.getUint32(eocdOffset + 16, true);
  if (cdOffset + cdSize > eocdOffset) throw new Error("Directorio central ZIP corrupto.");

  let pos = cdOffset;
  const decoder = new TextDecoder("utf-8");
  for (let idx = 0; idx < totalEntries && pos + 46 <= cdOffset + cdSize; idx += 1) {
    if (view.getUint32(pos, true) !== 0x02014b50) break;
    const method = view.getUint16(pos + 10, true);
    const compSize = view.getUint32(pos + 20, true);
    const uncompSize = view.getUint32(pos + 24, true);
    const nameLen = view.getUint16(pos + 28, true);
    const extraLen = view.getUint16(pos + 30, true);
    const commentLen = view.getUint16(pos + 32, true);
    const localOff = view.getUint32(pos + 42, true);
    const name = decoder.decode(u8.subarray(pos + 46, pos + 46 + nameLen));
    pos += 46 + nameLen + extraLen + commentLen;
    if (name !== "word/document.xml") continue;
    if (uncompSize > MAX_DOCX_XML_OUT_BYTES) {
      throw new Error("word/document.xml excede el límite seguro (16 MiB).");
    }
    if (localOff + 30 > u8.byteLength || view.getUint32(localOff, true) !== 0x04034b50) {
      throw new Error("Cabecera local ZIP inválida en word/document.xml.");
    }
    const lfNameLen = view.getUint16(localOff + 26, true);
    const lfExtraLen = view.getUint16(localOff + 28, true);
    const dataStart = localOff + 30 + lfNameLen + lfExtraLen;
    if (dataStart + compSize > u8.byteLength) throw new Error("Datos ZIP truncados.");
    const slice = u8.subarray(dataStart, dataStart + compSize);
    const xml = method === 0 ? decoder.decode(slice) : method === 8 ? await inflateRawBounded(slice) : "";
    if (!xml && method !== 0 && method !== 8) {
      throw new Error(`Método de compresión ZIP (${method}) no soportado; re-guarda como .docx estándar.`);
    }
    return extractParagraphTextFromWordDocumentXml(xml);
  }
  throw new Error("word/document.xml no encontrado dentro del .docx.");
}

export function parseExternalUsfmSnippet(rawText = "") {
  const src = String(rawText ?? "").replace(/\r\n?/g, "\n").trim();
  if (!src) return [];
  let book = "DRAFT";
  let chapter = 1;
  const parsed = [];
  const idMatch = src.match(/^\\id\s+([A-Z0-9]{2,4})/m);
  if (idMatch) book = idMatch[1].toUpperCase();

  if (/(?:^|\s)\\v\s+\d+/m.test(src)) {
    const tokens = src.split(/(?=\\(?:c|v)\s+\d+)/);
    for (const tok of tokens) {
      const cMatch = tok.match(/^\\c\s+(\d+)/);
      if (cMatch) {
        chapter = Math.max(1, Number(cMatch[1]) || 1);
        continue;
      }
      const vMatch = tok.match(/^\\v\s+(\d+)\s+([\s\S]+)/);
      if (vMatch) {
        const verse = Math.max(1, Number(vMatch[1]) || 1);
        const cleanBody = vMatch[2].replace(/\\[a-z0-9*]+\s*/gi, " ").replace(/\s+/g, " ").trim();
        if (cleanBody) parsed.push({ ref: `${book}.${chapter}.${verse}`, chapter, verse, text: cleanBody });
      }
    }
    return parsed;
  }

  const lines = src.split("\n").map((l) => l.trim()).filter(Boolean);
  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i];
    const refLine = line.match(/^([A-Z0-9]{2,4}\.\d+\.\d+)\s*[|\t:]\s*(.+)$/);
    if (refLine) {
      const parts = refLine[1].split(".");
      parsed.push({ ref: refLine[1].toUpperCase(), chapter: Number(parts[1]) || 1, verse: Number(parts[2]) || 1, text: refLine[2].trim() });
    } else {
      const verseNum = i + 1;
      parsed.push({ ref: `${book}.${chapter}.${verseNum}`, chapter, verse: verseNum, text: line });
    }
  }
  return parsed;
}

const NEGATION_MARKERS_LIST = [
  "cham", "ni", "no", "not", "never", "neither", "nor", "pas", "ne", "non",
  "jamais", "jamás", "nunca", "ningún", "ninguno", "nadie", "nada", "tampoco",
  "não", "sem", "kein", "keine", "nicht", "לא", "אל", "אין", "οὐ", "οὐκ", "οὐχ",
  "μή", "لا", "لم", "لن",
];
const NEGATION_MARKERS_REGEX = new RegExp(
  `(?:^|[^\\p{L}\\p{N}_])(?:${NEGATION_MARKERS_LIST.join("|")})(?=$|[^\\p{L}\\p{N}_])`,
  "iu",
);

function normalizeUnicodeSurfaceForLocks(value) {
  return String(value || "").normalize("NFC").replace(/[\uA78C\u2019\u02BC]/g, "'").toLocaleLowerCase();
}

export function verifyLock8PredicativeAndNegation({
  oldSurface = "",
  newSurface = "",
  expectedAgent = "",
  expectedPatient = "",
} = {}) {
  const oldStr = String(oldSurface || "").normalize("NFC").trim();
  const newStr = String(newSurface || "").normalize("NFC").trim();
  const stripSemiticVowelMarks = (s) =>
    s.replace(/[\uA78C\u2019\u02BC]/g, "'").replace(/[\u0591-\u05C7\u064B-\u065F\u0670]/g, "");
  const oldHasNeg = NEGATION_MARKERS_REGEX.test(stripSemiticVowelMarks(oldStr));
  const newHasNeg = NEGATION_MARKERS_REGEX.test(stripSemiticVowelMarks(newStr));
  if (oldStr.length > 0 && newStr.length > 0 && oldHasNeg !== newHasNeg) {
    return {
      passed: false,
      status: "VETO_NEGATION_FLIP",
      reason: "Candado 8 (Jespersen): cambio de polaridad de negación detectado entre superficie original y propuesta.",
    };
  }
  if (expectedAgent && expectedPatient && newStr.length > 0) {
    const lowNew = normalizeUnicodeSurfaceForLocks(newStr);
    if (lowNew.indexOf(normalizeUnicodeSurfaceForLocks(expectedAgent)) === -1 ||
        lowNew.indexOf(normalizeUnicodeSurfaceForLocks(expectedPatient)) === -1) {
      return {
        passed: false,
        status: "VETO_ROLE_OMISSION",
        reason: "Candado 8 (MACULA A0/A1): falta el Agente (A0) o Paciente (A1) en la propuesta.",
      };
    }
  }
  return {
    passed: true,
    status: "PASS",
    reason: "Candado 8 verificado: polaridad de negación y marco predicativo A0/A1 íntegros.",
  };
}

export function validateQuoteBalancePda(surface = "") {
  const str = String(surface || "");
  const stack = [];
  const OPEN_TO_CLOSE = { "«": "»", "‹": "›", "“": "”", "‘": "’" };
  const CLOSE_TO_OPEN = { "»": "«", "›": "‹", "”": "“", "’": "‘" };
  for (let i = 0; i < str.length; i += 1) {
    const ch = str[i];
    if (OPEN_TO_CLOSE[ch]) {
      stack.push({ char: ch, index: i });
    } else if (CLOSE_TO_OPEN[ch]) {
      if (ch === "’" && i > 0 && i + 1 < str.length && /\p{L}/u.test(str[i - 1]) && /\p{L}/u.test(str[i + 1])) continue;
      if (stack.length === 0) {
        return { passed: false, status: "VETO_UNMATCHED_CLOSING_QUOTE", position: i, unmatchedChar: ch, reason: `Candado 6 (PDA Comillas): cierre '${ch}' sin apertura previa en posición ${i}.` };
      }
      const top = stack.pop();
      if (top.char !== CLOSE_TO_OPEN[ch]) {
        return { passed: false, status: "VETO_MISMATCHED_QUOTE_HIERARCHY", position: i, expectedClose: OPEN_TO_CLOSE[top.char], foundClose: ch, reason: `Candado 6 (PDA Comillas): se esperaba cerrar '${OPEN_TO_CLOSE[top.char]}' pero se encontró '${ch}' en posición ${i}.` };
      }
    }
  }
  if (stack.length > 0) {
    const unclosed = stack[stack.length - 1];
    return { passed: false, status: "VETO_UNCLOSED_QUOTE", position: unclosed.index, unclosedChar: unclosed.char, reason: `Candado 6 (PDA Comillas): comilla '${unclosed.char}' abierta en posición ${unclosed.index} sin cierre '${OPEN_TO_CLOSE[unclosed.char]}'.` };
  }
  return { passed: true, status: "PASS", reason: "Candado 6 (PDA Comillas): jerarquía de comillas balanceada." };
}

const LLM_METATEXT_LEAK_REGEX =
  /\b(here is the translation|aqu[ií] tienes la traducci[oó]n|como modelo de ia|as an ai language model|nota del traductor|translator'?s note)\b|\[(?:TODO|FIXME|TRANSLATE|PLACEHOLDER)\]/i;

export function detectLlmMetatextLeak(surface = "") {
  const str = String(surface || "");
  const match = str.match(LLM_METATEXT_LEAK_REGEX);
  if (match) {
    return { passed: false, status: "VETO_LLM_METATEXT_LEAK", leakedFragment: match[0], reason: `Candado 5 (Cero Metatexto): se detectó residuo no bíblico '${match[0]}'.` };
  }
  return { passed: true, status: "PASS", reason: "Candado 5 verificado: cero metatexto." };
}

export function validateAllEightLocksPda({
  oldSurface = "",
  newSurface = "",
  expectedProperNouns = [],
  expectedAgent = "",
  expectedPatient = "",
} = {}) {
  const oldStr = String(oldSurface || "").trim();
  const newStr = String(newSurface || "").trim();
  const p1Pass = !newStr.includes("\uFFFD") && !newStr.includes("\u0000") && newStr === newStr.normalize("NFC");
  let p2Pass = true;
  let lengthRatio = 1.0;
  if (oldStr.length >= 6 && newStr.length > 0) {
    lengthRatio = Number((newStr.length / oldStr.length).toFixed(2));
    p2Pass = lengthRatio >= 0.35 && lengthRatio <= 2.85;
  }
  const p3Pass = oldStr.length === 0 || newStr.length === 0 ||
    (oldStr.match(/\d+/g) || []).join(",") === (newStr.match(/\d+/g) || []).join(",");
  const nouns = Array.isArray(expectedProperNouns) ? expectedProperNouns : [];
  const normNewForMatch = normalizeUnicodeSurfaceForLocks(newStr);
  const p4Pass = newStr.length === 0 || nouns.every((n) => normNewForMatch.includes(normalizeUnicodeSurfaceForLocks(n)));
  const p5Res = detectLlmMetatextLeak(newStr);
  const p6Res = validateQuoteBalancePda(newStr);
  const lock8 = verifyLock8PredicativeAndNegation({ oldSurface: oldStr, newSurface: newStr, expectedAgent, expectedPatient });
  const p7Pass = lock8.status !== "VETO_NEGATION_FLIP";
  const p8Pass = lock8.status !== "VETO_ROLE_OMISSION";
  const locks = [
    { id: "P1", label: "P1 · Unicode NFC", passed: p1Pass },
    { id: "P2", label: `P2 · Ratio (${lengthRatio}x)`, passed: p2Pass },
    { id: "P3", label: "P3 · Numerales", passed: p3Pass },
    { id: "P4", label: "P4 · Nombres Propios", passed: p4Pass },
    { id: "P5", label: "P5 · Cero Metatexto", passed: p5Res.passed },
    { id: "P6", label: "P6 · PDA Comillas", passed: p6Res.passed },
    { id: "P7", label: "P7 · Polaridad Negación", passed: p7Pass },
    { id: "P8", label: "P8 · Marco A0/A1", passed: p8Pass },
  ];
  const allPassed = locks.every((l) => l.passed);
  const firstFailed = locks.find((l) => !l.passed);
  return {
    passed: allPassed,
    status: allPassed ? "PASS_8_LOCKS" : `VETO_${firstFailed.id}`,
    locks,
    quotePda: p6Res,
    metatextCheck: p5Res,
    predicativeCheck: lock8,
  };
}

export function runClientExternalAudit8Locks({
  rawText = "",
  oldSurface = "",
  validateAllEightLocksFn = validateAllEightLocksPda,
} = {}) {
  const entries = parseExternalUsfmSnippet(rawText);
  if (entries.length === 0) {
    return { entriesCount: 0, allPassed: false, passedCount: 0, vetoCount: 0, results: [], auditScope: "client-8locks-local", cliHint: "ekovoz audit-external" };
  }
  const results = entries.map((entry) => {
    const lockRes = validateAllEightLocksFn({ oldSurface, newSurface: entry.text });
    return { ref: entry.ref, text: entry.text, passed: Boolean(lockRes?.passed), status: String(lockRes?.status || "PASS_8_LOCKS"), locks: Array.isArray(lockRes?.locks) ? lockRes.locks : [] };
  });
  const passedCount = results.filter((r) => r.passed).length;
  const vetoCount = results.length - passedCount;
  return { entriesCount: results.length, allPassed: vetoCount === 0, passedCount, vetoCount, results, auditScope: "client-8locks-local", cliHint: "ekovoz audit-external" };
}

export async function auditExternalFileClient({ fileName = "", bytes = null, rawText = "", oldSurface = "" } = {}) {
  const isDocx = /\.docx$/i.test(String(fileName || "")) || (bytes instanceof Uint8Array && bytes.byteLength >= 4 && bytes[0] === 0x50 && bytes[1] === 0x4b);
  let extractedText = String(rawText || "");
  let sourceKind = "text";
  if (isDocx && bytes) {
    extractedText = await extractDocxDocumentXmlText(bytes);
    sourceKind = "docx-client-l0";
  }
  return { sourceKind, extractedText, audit: runClientExternalAudit8Locks({ rawText: extractedText, oldSurface }) };
}

export function sanitizePipeField(value) {
  return String(value ?? "").replace(/[|\r\n]+/g, " ").trim();
}

export const TIER3A_CONTINUUMS = [
  { donor_lang: "quz", target_lang: "quy", asjp_ldnd: 0.0169, sample_projected_cognates: "noqa qam noqanchik huk", sovereign_tier: "Tier3ADialectalWfstProjection" },
  { donor_lang: "quz", target_lang: "quh", asjp_ldnd: 0.0786, sample_projected_cognates: "noqa qam noqanchik uj", sovereign_tier: "Tier3ADialectalWfstProjection" },
  { donor_lang: "nah", target_lang: "nch", asjp_ldnd: 0.0409, sample_projected_cognates: "nehwatl tehwatl tohwanti se", sovereign_tier: "Tier3ADialectalWfstProjection" },
  { donor_lang: "es", target_lang: "pt", asjp_ldnd: 0.3446, sample_projected_cognates: "eu tu nos um", sovereign_tier: "Tier3BMdlAtomicBatchAssisted" },
  { donor_lang: "id", target_lang: "ms", asjp_ldnd: 0.01, sample_projected_cognates: "saya kamu kami satu", sovereign_tier: "Tier3ADialectalWfstProjection" },
];

export const UNCERTAINTY_QUEUE_60 = [
  { rank: 1, verse_id: "ACT.5.8", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 48.0, semantic_uncertainty_u: 0.763, priority_tier: "TIER_3_ROJO_PRIORIDAD_HUMANA" },
  { rank: 2, verse_id: "LUK.11.2", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 48.0, semantic_uncertainty_u: 0.763, priority_tier: "TIER_3_ROJO_PRIORIDAD_HUMANA" },
  { rank: 3, verse_id: "MRK.6.24", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 48.0, semantic_uncertainty_u: 0.761, priority_tier: "TIER_3_ROJO_PRIORIDAD_HUMANA" },
  { rank: 4, verse_id: "MRK.8.27", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 48.0, semantic_uncertainty_u: 0.758, priority_tier: "TIER_3_ROJO_PRIORIDAD_HUMANA" },
  { rank: 5, verse_id: "JHN.18.5", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 48.0, semantic_uncertainty_u: 0.757, priority_tier: "TIER_3_ROJO_PRIORIDAD_HUMANA" },
  { rank: 6, verse_id: "JHN.11.56", rung: "Rung1SwadeshAndNsm65", marginal_gain_bits: 47.0, semantic_uncertainty_u: 0.749, priority_tier: "TIER_3_ROJO_PRIORIDAD_HUMANA" },
];

export const MASTER_CENSUS_SUMMARY = {
  total_world_languages: 7164,
  glottolog_subclades_total: 380,
  macro_regions_12_total: 12,
  macro_regions_12: [
    { id: "R01", name: "Mesoamérica, Andes y Amazonía", languages_count: 1064, anchor_lang: "stp" },
    { id: "R02", name: "Norteamérica Indígena y Ártico", languages_count: 268, anchor_lang: "nv" },
    { id: "R03", name: "Europa Occidental y Mediterráneo", languages_count: 142, anchor_lang: "fr" },
    { id: "R04", name: "Europa Oriental y Eurasia Eslava", languages_count: 144, anchor_lang: "ru" },
    { id: "R05", name: "Anatolia, Cáucaso y Asia Central", languages_count: 158, anchor_lang: "tr" },
    { id: "R06", name: "Medio Oriente y Creciente Fértil", languages_count: 112, anchor_lang: "he" },
    { id: "R07", name: "África del Norte, Sahel y Cuerno de África", languages_count: 486, anchor_lang: "ar" },
    { id: "R08", name: "África Subsahariana, Congo y Golfo de Guinea", languages_count: 1654, anchor_lang: "sw" },
    { id: "R09", name: "Subcontinente Indio e Himalaya", languages_count: 682, anchor_lang: "hi" },
    { id: "R10", name: "Asia Oriental y Meseta Altaica", languages_count: 298, anchor_lang: "zh-Hans" },
    { id: "R11", name: "Sudeste Asiático Continental e Insular", languages_count: 842, anchor_lang: "id" },
    { id: "R12", name: "Oceanía, Papúa Nueva Guinea y Pacífico Sur", languages_count: 1314, anchor_lang: "tpi" },
  ],
};

export const TALLER_CC0_ARTIFACTS = [
  { id: "01_diccionario", file: "01_diccionario_strong_es_glosa.tsv", label: "1. Diccionario Strong ↔ Glosa Puente (TSV)" },
  { id: "02_concordancia", file: "02_concordancia_exhaustiva.tsv", label: "2. Concordancia Exhaustiva por Raíz (TSV)" },
  { id: "03_plantilla", file: "03_plantilla_correcciones_campo.toml", label: "3. Plantilla de Correcciones de Campo L1–L5 (TOML)" },
  { id: "04_historias", file: "04_100_historias_biblicas_orales.md", label: "4. 100 Historias Bíblicas Orales (Markdown)" },
  { id: "05_armonizacion", file: "05_guia_armonizacion_comunitaria_cc0.md", label: "5. Guía de Armonización Comunitaria CC0" },
  { id: "06_escalera250", file: "06_escalera_elicitacion_250_versiculos.tsv", label: "6. Escalera Submodular CELF de 250 Versículos (TSV)" },
];
