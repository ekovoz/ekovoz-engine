// ============================================================================
// web/shared/lang_geo_core.js — Núcleo Geo/OONI y Embudo 7,164 Lenguas (0 deps DOM/L1)
// Compartido L1 ∩ L2 (`SLICE-AHIG26A-07..11`): macrorregiones, O(1) nibble table,
// sharded index, 3-layer funnel y política OONI/ScriptureEarth.
// ============================================================================

const ISO_MACROLANG_MAP = Object.freeze({
  ar: ["arb", "arz", "apc", "acm", "ary", "arq", "aeb", "ars"],
  ara: ["arb", "arz", "apc", "acm", "ary", "arq", "aeb", "ars"],
  fa: ["pes"], fas: ["pes", "prs"], pes: ["fas", "prs"],
  zh: ["cmn"], zho: ["cmn"], zht: ["cmn"], "zh-hans": ["cmn"], "zh-hant": ["cmn"], cmn: ["zh-hans", "zh-hant"],
  sw: ["swh", "swa"], swa: ["swh", "swc"], swh: ["swa"],
  pus: ["pbt", "pbu", "pst"], pbt: ["pus"], pbu: ["pus"], pst: ["pus"],
  ful: ["fuf", "fuh", "ffm", "fub", "fuc", "fue", "fui", "fuq", "fuv"],
  msa: ["zlm", "ind"], zlm: ["msa", "ind"],
});

export function resolveCanonicalIso3Candidates(rawCode = "") {
  const clean = String(rawCode || "").trim().toLowerCase();
  if (!clean) return [];
  const seen = new Set([clean]);
  const out = [clean];
  for (const mapped of ISO_MACROLANG_MAP[clean] || []) {
    if (mapped && !seen.has(mapped)) {
      seen.add(mapped);
      out.push(mapped);
    }
  }
  return out;
}

export function resolveCountryOoniBridgePolicy(ooniSnapshot = null, countryCode = "") {
  const iso2 = String(countryCode || "").trim().toUpperCase().slice(0, 2);
  const entry = iso2 && ooniSnapshot?.countries ? ooniSnapshot.countries[iso2] || null : null;
  const blocked = Array.isArray(ooniSnapshot?.blocked_countries)
    ? ooniSnapshot.blocked_countries.some((c) => String(c || "").toUpperCase() === iso2)
    : false;
  return {
    regime: String(entry?.regime || ooniSnapshot?.default_regime || "R1"),
    ooniSeStatus: String(entry?.se_status || (blocked ? "blocked" : ooniSnapshot?.default_se_status || "ok")),
  };
}

export function hydrateOoniStateFromSnapshot(state = {}, snapshotDoc = null, countryCode = "") {
  const iso2 = String(countryCode || state?.countryIso2 || "").trim().toUpperCase().slice(0, 2);
  if (!state || typeof state !== "object" || !snapshotDoc || typeof snapshotDoc !== "object" || String(snapshotDoc.status || "").toLowerCase() === "no_sample") {
    const out = { regime: state?.empiricalRegime || "R1", ooniSeStatus: "uncertain_no_sample", preferLocalMirror: true };
    if (state && typeof state === "object") { state.empiricalRegime = out.regime; state.ooniSeStatus = out.ooniSeStatus; state.preferLocalMirror = true; }
    return out;
  }
  const countries = snapshotDoc.countries && typeof snapshotDoc.countries === "object" ? snapshotDoc.countries : {};
  const hasExplicitCountry = Boolean(iso2 && countries[iso2]);
  const isBlocked = Boolean(iso2 && Array.isArray(snapshotDoc.blocked_countries) && snapshotDoc.blocked_countries.map((c) => String(c || "").toUpperCase()).includes(iso2));
  const policy = resolveCountryOoniBridgePolicy(snapshotDoc, iso2);
  const seStatus = !hasExplicitCountry && !isBlocked && (!iso2 || (policy.ooniSeStatus === "ok" && !snapshotDoc.countries?.[iso2]))
    ? "uncertain_no_sample" : policy.ooniSeStatus;
  const preferLocalMirror = seStatus !== "ok";
  state.empiricalRegime = policy.regime;
  state.ooniSeStatus = seStatus;
  state.preferLocalMirror = preferLocalMirror;
  state.ooniReachabilitySnapshot = snapshotDoc;
  return { regime: policy.regime, ooniSeStatus: seStatus, preferLocalMirror };
}

const ISO1_TO_ISO3 = Object.freeze({
  es: "spa", en: "eng", stp: "stp", he: "heb", grc: "grc", ar: "arb", ja: "jpn",
  hi: "hin", pt: "por", fr: "fra", de: "deu", ru: "rus", zh: "cmn",
  "zh-hans": "cmn", "zh-hant": "cmn", ko: "kor", id: "ind", it: "ita",
  tr: "tur", vi: "vie", bn: "ben", ur: "urd", fa: "pes", sw: "swa",
});

const ISO3_TO_ISO1 = Object.freeze({
  ...Object.fromEntries(Object.entries(ISO1_TO_ISO3).map(([k, v]) => [v, k])),
  swh: "sw",
});

const MACRO_REGION_IDS = Object.freeze([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);

const REGION_SLUG_TO_ID = Object.freeze({
  "americas-mesoamerica": 1,
  "americas-andes-amazonia": 1,
  "americas-north": 2,
  "europe-west": 3,
  "europe-east": 4,
  "anatolia-caucasus-central-asia": 5,
  "europe-east-caucasus": 5,
  "mena": 6,
  "africa-north-sahel-horn": 7,
  "africa-subsaharan": 8,
  "africa-west": 8,
  "africa-east-horn": 7,
  "africa-central-south": 8,
  "asia-south": 9,
  "asia-east": 10,
  "asia-southeast": 11,
  "asia-east-se": 11,
  "oceania-pacific": 12,
});

const ISO639_3_NIBBLE_TABLE_8788_B64 =
  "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";

let _cachedIso639NibbleTable8788 = null;

function ensureIso639NibbleTable8788() {
  if (_cachedIso639NibbleTable8788) return _cachedIso639NibbleTable8788;
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  const rev = new Int8Array(128).fill(-1);
  for (let i = 0; i < 64; i += 1) rev[alphabet.charCodeAt(i)] = i;
  const out = new Uint8Array(8788);
  let outPos = 0;
  const n = ISO639_3_NIBBLE_TABLE_8788_B64.length;
  for (let i = 0; i < n && outPos < 8788; i += 4) {
    const v0 = rev[ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i) & 0x7f];
    const v1 = rev[ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i + 1) & 0x7f];
    const c2 = ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i + 2);
    const c3 = ISO639_3_NIBBLE_TABLE_8788_B64.charCodeAt(i + 3);
    const v2 = c2 === 61 ? 0 : rev[c2 & 0x7f];
    const v3 = c3 === 61 ? 0 : rev[c3 & 0x7f];
    const triple = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
    if (outPos < 8788) out[outPos++] = (triple >>> 16) & 0xff;
    if (c2 !== 61 && outPos < 8788) out[outPos++] = (triple >>> 8) & 0xff;
    if (c3 !== 61 && outPos < 8788) out[outPos++] = triple & 0xff;
  }
  _cachedIso639NibbleTable8788 = out;
  return out;
}

export function lookupIso639MacroRegionO1(isoOrLangCode) {
  const table = ensureIso639NibbleTable8788();
  const raw = String(isoOrLangCode || "").trim().toLowerCase();
  const iso3 = ISO1_TO_ISO3[raw] || (raw.includes("-") ? ISO1_TO_ISO3[raw.split("-")[0]] || raw.split("-")[0] : raw);
  if (iso3.length !== 3) {
    return { found: false, iso639_3: iso3, macroRegionId: 1, isLusophone: false, nibble: 0, tableByteLength: table.byteLength };
  }
  const c0 = iso3.charCodeAt(0) - 97;
  const c1 = iso3.charCodeAt(1) - 97;
  const c2 = iso3.charCodeAt(2) - 97;
  if (c0 < 0 || c0 >= 26 || c1 < 0 || c1 >= 26 || c2 < 0 || c2 >= 26) {
    return { found: false, iso639_3: iso3, macroRegionId: 1, isLusophone: false, nibble: 0, tableByteLength: table.byteLength };
  }
  const idx = c0 * 676 + c1 * 26 + c2;
  const nibble = (table[idx >>> 1] >>> ((idx & 1) << 2)) & 0x0f;
  if (nibble === 0) {
    return { found: false, iso639_3: iso3, macroRegionId: 1, isLusophone: false, nibble: 0, tableByteLength: table.byteLength };
  }
  const isLusophone = nibble >= 13;
  const macroRegionId = nibble === 13 ? 1 : nibble === 14 ? 8 : nibble === 15 ? 11 : nibble;
  return { found: true, iso639_3: iso3, macroRegionId, isLusophone, nibble, tableByteLength: table.byteLength };
}

export function resolveMacroRegionId(regionCodeOrId) {
  if (typeof regionCodeOrId === "number" && Number.isInteger(regionCodeOrId) && regionCodeOrId >= 1 && regionCodeOrId <= 12) {
    return regionCodeOrId;
  }
  const str = String(regionCodeOrId || "").trim().toLowerCase();
  if (!str) return null;
  if (REGION_SLUG_TO_ID[str]) return REGION_SLUG_TO_ID[str];
  const m = str.match(/^(?:region[_-]?)?0?([1-9]|1[0-2])$/);
  if (m) return Number(m[1]);
  return null;
}

function normalizeLangSearchToken(input) {
  if (typeof input !== "string") return "";
  return input
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/['’ʼ`´]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9\u0080-\uffff]+/g, " ")
    .trim();
}

export function listMacroRegions(i18n) {
  return MACRO_REGION_IDS.map((id) => {
    const key = `region.${id}`;
    const label = i18n && typeof i18n.t === "function" ? i18n.t(key) : key;
    return { id, key, label, shardFile: `region_${String(id).padStart(2, "0")}.json` };
  });
}

function buildCatalogLookup(catalog) {
  const byIso3 = new Map();
  const byCode = new Map();
  const mergeList = (items, defaults = {}) => {
    if (!Array.isArray(items)) return;
    for (const rawEntry of items) {
      if (!rawEntry || typeof rawEntry.code !== "string") continue;
      const code = rawEntry.code.toLowerCase();
      const iso3 = (rawEntry.iso639_3 || ISO1_TO_ISO3[code] || code).toLowerCase();
      const normalized = {
        ...defaults,
        ...rawEntry,
        code: rawEntry.code,
        iso639_3: iso3,
        direction: rawEntry.direction || rawEntry.dir || defaults.direction || "ltr",
        has_text: rawEntry.has_text ?? defaults.has_text ?? false,
        has_blocks: rawEntry.has_blocks ?? defaults.has_blocks ?? false,
        tier:
          rawEntry.tier ||
          defaults.tier ||
          (rawEntry.sovereign_tier === "TIER_3_PORTION_LADDER"
            ? "tier_3_portion_ladder"
            : rawEntry.draft_status === "seed_draft" ||
              rawEntry.sovereign_tier === "TIER_2_NT_PLUS_OT_SYNTH"
              ? "canonical_nt_human_ot_draft"
              : "canonical_human_complete"),
      };
      if (!byCode.has(code)) byCode.set(code, normalized);
      if (!byIso3.has(iso3)) byIso3.set(iso3, normalized);
    }
  };
  mergeList(catalog?.languages);
  mergeList(catalog?.ekpack_languages_21, { has_text: true, has_blocks: true });
  mergeList(catalog?.tier3_portion_languages, {
    has_text: true,
    has_blocks: false,
    tier: "tier_3_portion_ladder",
  });
  return { byIso3, byCode };
}

function formatBilingualLangLabel(record) {
  const iso = record.iso639_3;
  const cleanAutonym = String(record.autonym || "").replace(new RegExp(`\\s*\\(${iso}\\)\\s*$`, "i"), "").trim();
  const cleanExonym = String(record.exonym || "").replace(new RegExp(`\\s*\\(${iso}\\)\\s*$`, "i"), "").trim();
  if (cleanAutonym && cleanExonym && cleanAutonym.toLowerCase() !== cleanExonym.toLowerCase()) {
    return `${cleanAutonym} · ${cleanExonym} (${iso})`;
  }
  const primary = cleanAutonym || cleanExonym || iso;
  return `${primary} (${iso})`;
}

function enrichLanguageTuple(tuple, macroRegionId, catalogLookup, altNamesList = []) {
  if (!Array.isArray(tuple) || tuple.length < 3) return null;
  const iso639_3 = String(tuple[0] || "").trim().toLowerCase();
  if (!iso639_3) return null;
  const exonym = String(tuple[1] || iso639_3).trim();
  const autonym = String(tuple[2] || exonym).trim();
  const rawSubregions = String(tuple[3] || "");
  const subregions = rawSubregions.split(",").map((s) => s.trim().replace(/_/g, " ")).filter(Boolean);
  const catEntry =
    catalogLookup.byIso3.get(iso639_3) ||
    catalogLookup.byCode.get(iso639_3) ||
    (ISO3_TO_ISO1[iso639_3] ? catalogLookup.byCode.get(ISO3_TO_ISO1[iso639_3]) : null) ||
    null;
  const code = catEntry?.code || ISO3_TO_ISO1[iso639_3] || iso639_3;
  const tier = catEntry?.tier || "glottolog_4_8_index_only";
  const hasText = Boolean(catEntry?.has_text);
  const hasBlocks = Boolean(catEntry?.has_blocks);
  const isDraft = tier === "seed_draft_field_review_l1_l5" || tier === "canonical_nt_human_ot_draft";
  const isTier3Portion = tier === "tier_3_portion_ladder" || catEntry?.sovereign_tier === "TIER_3_PORTION_LADDER";
  const sovereignSeal = !hasText
    ? "TIER_3_4_PIONEER"
    : isTier3Portion
      ? "TIER_3_PORTION_LADDER"
      : isDraft
        ? "TIER_2_FIELD_DRAFT"
        : "TIER_1_CANONICAL";
  const altNames = Array.isArray(altNamesList) ? altNamesList.filter(Boolean) : [];
  const record = {
    iso639_3,
    code,
    exonym: catEntry?.exonym && exonym === iso639_3 ? catEntry.exonym : exonym,
    autonym: catEntry?.autonym && autonym.startsWith(exonym) ? catEntry.autonym : autonym,
    subregions,
    altNames,
    macroRegionId: Number(macroRegionId) || 1,
    hasText,
    hasBlocks,
    tier,
    isDraft,
    sovereignSeal,
    direction: catEntry?.direction || "ltr",
  };
  record.displayLabel = formatBilingualLangLabel(record);
  record._searchText = normalizeLangSearchToken(
    `${record.iso639_3} ${record.code} ${record.autonym} ${record.exonym} ${record.subregions.join(" ")} ${altNames.join(" ")}`,
  );
  return record;
}

function enrichRegionShard(shard, catalog) {
  const lookup = buildCatalogLookup(catalog);
  const macroRegionId = Number(shard?.macro_region_id) || 1;
  const tuples = Array.isArray(shard?.featured_languages) ? shard.featured_languages : [];
  const altByIso = shard?.alt_names && typeof shard.alt_names === "object" ? shard.alt_names : {};
  const languages = [];
  const subregionMap = new Map();
  for (const tuple of tuples) {
    const rawIso = String(tuple?.[0] || "").trim().toLowerCase();
    const rec = enrichLanguageTuple(tuple, macroRegionId, lookup, altByIso[rawIso] || []);
    if (!rec) continue;
    languages.push(rec);
    const tags = rec.subregions.length > 0 ? rec.subregions : ["General"];
    for (const tag of tags) {
      let bucket = subregionMap.get(tag);
      if (!bucket) {
        bucket = [];
        subregionMap.set(tag, bucket);
      }
      bucket.push(rec);
    }
  }
  return {
    macroRegionId,
    totalLanguages: languages.length,
    languages,
    subregions: Array.from(subregionMap.entries()).map(([name, items]) => ({
      code: name,
      name,
      label: `${name} (${items.length})`,
      total: items.length,
      activeCount: items.filter((l) => l.hasText).length,
      languages: items,
    })),
  };
}

export function indexRegionShards(shards, catalog = { languages: [] }) {
  const lookup = buildCatalogLookup(catalog);
  const byIso = new Map();
  const byCode = new Map();
  const byRegion = new Map();
  for (const shard of Array.isArray(shards) ? shards : []) {
    const enriched = enrichRegionShard(shard, catalog);
    byRegion.set(enriched.macroRegionId, enriched);
    for (const rec of enriched.languages) {
      if (!byIso.has(rec.iso639_3)) byIso.set(rec.iso639_3, rec);
      byCode.set(rec.code, rec);
      byCode.set(rec.iso639_3, rec);
    }
  }
  for (const entry of [
    ...(Array.isArray(catalog?.languages) ? catalog.languages : []),
    ...(Array.isArray(catalog?.ekpack_languages_21) ? catalog.ekpack_languages_21 : []),
    ...(Array.isArray(catalog?.tier3_portion_languages) ? catalog.tier3_portion_languages : []),
  ]) {
    const iso3 = (entry.iso639_3 || ISO1_TO_ISO3[entry.code] || entry.code || "").toLowerCase();
    if (!iso3 || byIso.has(iso3)) continue;
    const rec = enrichLanguageTuple(
      [iso3, entry.exonym || entry.code, entry.autonym || entry.code, ""],
      entry.macro_region_id || entry.macro_region || 1,
      lookup,
    );
    if (rec) {
      byIso.set(rec.iso639_3, rec);
      byCode.set(rec.code, rec);
      byCode.set(rec.iso639_3, rec);
    }
  }
  function search(query, options = {}) {
    const normOpts = typeof options === "number" ? { limit: options } : options || {};
    const limit = Number(normOpts.limit) > 0 ? Number(normOpts.limit) : 50;
    const regionFilter = normOpts.macroRegionId ? resolveMacroRegionId(normOpts.macroRegionId) : null;
    const normQuery = normalizeLangSearchToken(query);
    const pool = regionFilter && byRegion.has(regionFilter) ? byRegion.get(regionFilter).languages : Array.from(byIso.values());
    if (!normQuery) {
      return pool.slice().sort((a, b) => Number(b.hasText) - Number(a.hasText) || a.displayLabel.localeCompare(b.displayLabel)).slice(0, limit);
    }
    const queryTokens = normQuery.split(/\s+/).filter(Boolean);
    const macroCandidates = resolveCanonicalIso3Candidates(normQuery);
    const aliasIso = ISO1_TO_ISO3[normQuery] || normQuery;
    const scored = [];
    for (const rec of pool) {
      const hay = rec._searchText;
      let matchesAll = true;
      for (const tok of queryTokens) {
        const tokCands = [tok, ISO1_TO_ISO3[tok] || tok, ...resolveCanonicalIso3Candidates(tok)];
        if (!tokCands.some((c) => hay.includes(c))) { matchesAll = false; break; }
      }
      if (!matchesAll) continue;
      let score = 0;
      if (rec.hasText) score += 1000;
      if (rec.iso639_3 === normQuery || rec.code === normQuery || rec.iso639_3 === aliasIso || macroCandidates.includes(rec.iso639_3)) score += 500;
      else if (normalizeLangSearchToken(rec.autonym).startsWith(normQuery) || normalizeLangSearchToken(rec.exonym).startsWith(normQuery)) score += 200;
      else score += 50;
      scored.push({ rec, score });
    }
    scored.sort((a, b) => b.score - a.score || a.rec.displayLabel.localeCompare(b.rec.displayLabel));
    return scored.slice(0, limit).map((item) => item.rec);
  }
  function listSubregions(macroRegionId) {
    const resolvedId = resolveMacroRegionId(macroRegionId);
    const region = resolvedId ? byRegion.get(resolvedId) : null;
    if (!region) return [];
    return region.subregions.slice().sort((a, b) => b.activeCount - a.activeCount || b.total - a.total || a.name.localeCompare(b.name));
  }
  function listByRegion(macroRegionId, subregionName = "") {
    const resolvedId = resolveMacroRegionId(macroRegionId);
    const region = resolvedId ? byRegion.get(resolvedId) : null;
    if (!region) return [];
    if (!subregionName) {
      return region.languages.slice().sort((a, b) => Number(b.hasText) - Number(a.hasText) || a.displayLabel.localeCompare(b.displayLabel));
    }
    const sub = region.subregions.find((s) => s.name === subregionName || s.code === subregionName);
    if (!sub) return [];
    return sub.languages.slice().sort((a, b) => Number(b.hasText) - Number(a.hasText) || a.displayLabel.localeCompare(b.displayLabel));
  }
  function suggestLayer0({ navigatorLanguages = [], timeZone = "" } = {}) {
    const picked = [];
    const seen = new Set();
    const pushCode = (codeOrIso) => {
      const rec = byCode.get(String(codeOrIso || "").toLowerCase());
      if (rec && !seen.has(rec.iso639_3)) { seen.add(rec.iso639_3); picked.push(rec); }
    };
    for (const raw of navigatorLanguages) {
      const primary = String(raw || "").split(/[-_]/)[0].toLowerCase();
      if (primary) pushCode(primary);
    }
    if (/Mexico|Mazatlan|Monterrey|Chihuahua|Hermosillo|Merida/i.test(String(timeZone || ""))) { pushCode("es"); pushCode("stp"); }
    pushCode("en");
    pushCode("es");
    for (const rec of byIso.values()) {
      if (rec.hasText && !seen.has(rec.iso639_3)) { seen.add(rec.iso639_3); picked.push(rec); }
    }
    return picked;
  }
  return { totalUniqueIso: byIso.size, byIso, byCode, byRegion, search, listSubregions, listByRegion, suggestLayer0 };
}

export const GEOGRAPHIC_MACRO_REGIONS = Object.freeze(
  MACRO_REGION_IDS.map((id) => ({ id, key: `region.${id}`, shardFile: `region_${String(id).padStart(2, "0")}.json` })),
);

export function listCountriesInRegion(indexOrShards, macroRegionId) {
  const idx = indexOrShards && typeof indexOrShards.listSubregions === "function"
    ? indexOrShards : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  return idx.listSubregions(macroRegionId);
}

export function listLanguagesInCountry(indexOrShards, macroRegionId, subregionName = "") {
  const idx = indexOrShards && typeof indexOrShards.listByRegion === "function"
    ? indexOrShards : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  return idx.listByRegion(macroRegionId, subregionName);
}

export function listLanguagesWindow(indexOrShards, { query = "", macroRegionId = 0, subregionName = "", offset = 0, limit = 36 } = {}) {
  const safeCap = Math.max(1, Math.min(36, Number(limit) || 36));
  const cleanOffset = Math.max(0, Number(offset) || 0);
  const idx = indexOrShards && typeof indexOrShards.search === "function"
    ? indexOrShards : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  const full = String(query || "").trim()
    ? idx.search(query, { macroRegionId: macroRegionId || undefined, limit: cleanOffset + safeCap })
    : idx.listByRegion(macroRegionId || 1, subregionName);
  return (Array.isArray(full) ? full : []).slice(cleanOffset, cleanOffset + safeCap);
}

export function buildZeroTyping3LayerFunnel(indexOrShards, {
  navigatorLanguages = [],
  timeZone = "",
  activeWork = "biblia",
  selectedMacroRegionId = null,
  subregionName = "",
  limit = 24,
  i18n = null,
} = {}) {
  const idx = indexOrShards && typeof indexOrShards.suggestLayer0 === "function"
    ? indexOrShards : indexRegionShards(Array.isArray(indexOrShards) ? indexOrShards : []);
  const layer0LocalShelf = idx.suggestLayer0({ navigatorLanguages, timeZone }).slice(0, 8);
  const layer1MacroRegions = listMacroRegions(i18n).map((r) => ({
    ...r,
    subregionCount: idx.listSubregions(r.id).length,
    activeCount: (idx.byRegion?.get?.(r.id)?.languages || []).filter((l) => l.hasText).length,
  }));
  const resolvedReg = selectedMacroRegionId ? resolveMacroRegionId(selectedMacroRegionId) : null;
  const layer2Pool = resolvedReg
    ? idx.listByRegion(resolvedReg, subregionName)
    : Array.from(idx.byIso?.values?.() || []).filter((l) => l.hasText);
  return {
    layers: 3,
    requiresTyping: false,
    activeWork: String(activeWork || "biblia").toLowerCase(),
    layer0LocalShelf,
    layer1MacroRegions,
    layer2WorkLanguages: layer2Pool.slice(0, Math.max(1, Math.min(36, Number(limit) || 24))),
    censusHref: "datos/#censo",
  };
}
