// @ekovoz-spec[OLA-SE1 | D2-SE..D6-SE | S-SE1-02]
// Nucleo puro L0 para puente Ekovoz <-> ScriptureEarth (0 dependencias, Node + Navegador ESM).

const ISO_MACROLANG_MAP = Object.freeze({
  es: ["spa"], spa: ["es"], en: ["eng"], eng: ["en"], fr: ["fra"], fra: ["fr"],
  pt: ["por"], por: ["pt"], de: ["deu"], deu: ["de"], it: ["ita"], ita: ["it"],
  ru: ["rus"], rus: ["ru"], ja: ["jpn"], jpn: ["ja"], ko: ["kor"], kor: ["ko"],
  hi: ["hin"], hin: ["hi"], bn: ["ben"], ben: ["bn"], ur: ["urd"], urd: ["ur"],
  id: ["ind"], ind: ["id"], tr: ["tur"], tur: ["tr"], vi: ["vie"], vie: ["vi"],
  he: ["heb"], heb: ["he"],
  ar: ["arb"], arb: ["ara", "arz", "apc"],
  ara: ["arb", "arz", "apc", "ary", "arq", "acm", "aeb", "ayl", "apd", "shu", "mey"],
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

export const SE_CAP_BITS = Object.freeze({
  PDF_TEXT: 1,
  SAB_TEXT: 2,
  AUDIO: 4,
  APP: 8,
  VIDEO: 16,
  YOUVERSION: 32,
  GRN: 64,
  MULTI_ROD: 128,
});

export const SE_DIRECT_VALUE_MASK =
  SE_CAP_BITS.PDF_TEXT | SE_CAP_BITS.SAB_TEXT | SE_CAP_BITS.AUDIO | SE_CAP_BITS.APP;

export const SE_NAV_BY_LOCALE = Object.freeze({
  en: "00eng.php", es: "00spa.php", pt: "00por.php", fr: "00fra.php", nl: "00nld.php",
  de: "00deu.php", zh: "00cmn.php", "zh-hans": "00cmn.php", "zh-hant": "00cmn.php",
  ko: "00kor.php", ru: "00rus.php", ar: "00arb.php",
});

export function buildScriptureEarthUrl(idx, uiLocale = "en") {
  const numIdx = Number(idx);
  if (!Number.isInteger(numIdx) || numIdx <= 0) return "";
  const clean = String(uiLocale || "en").trim().toLowerCase();
  const base = clean.split(/[-_]/)[0];
  const nav = SE_NAV_BY_LOCALE[clean] || SE_NAV_BY_LOCALE[base] || "00eng.php";
  return `https://scriptureearth.org/${nav}?idx=${numIdx}`;
}

export function shouldSurfaceSeBridge({ mask = 0, regime = "R1", ooniSeStatus = "ok" } = {}) {
  const m = Number(mask) || 0;
  if (m === 0) return false;
  const reg = String(regime || "R1").trim().toUpperCase();
  const isRestricted = reg.startsWith("R3") || reg.startsWith("R4") || reg.startsWith("R5");
  if (!isRestricted) return true;
  if (String(ooniSeStatus || "").trim().toLowerCase() === "blocked") return false;
  return (m & SE_DIRECT_VALUE_MASK) !== 0;
}

export function formatSeCapabilityBadges(mask = 0, uiLocale = "es") {
  const m = Number(mask) || 0;
  const isEn = String(uiLocale || "es").trim().toLowerCase().startsWith("en");
  const badges = [];
  if (m & SE_CAP_BITS.PDF_TEXT) badges.push("PDF");
  if (m & SE_CAP_BITS.SAB_TEXT) badges.push(isEn ? "Web Text" : "Texto web");
  if (m & SE_CAP_BITS.AUDIO) badges.push("Audio");
  if (m & SE_CAP_BITS.APP) badges.push("App");
  if (m & SE_CAP_BITS.VIDEO) badges.push(isEn ? "Video" : "Video");
  if (m & SE_CAP_BITS.YOUVERSION) badges.push("YouVersion");
  if (m & SE_CAP_BITS.GRN) badges.push("GRN");
  return badges;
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

export function lookupSeBridgeForIso(seIndex, isoOrCode, { uiLocale = "es", regime = "R1", ooniSeStatus = "ok", ooniSnapshot = null, countryCode = "" } = {}) {
  const items = seIndex?.items || seIndex || {};
  if (!items || typeof items !== "object") return null;
  const derived = ooniSnapshot ? resolveCountryOoniBridgePolicy(ooniSnapshot, countryCode) : null;
  const effectiveRegime = regime !== "R1" ? regime : derived?.regime || regime;
  const effectiveStatus = ooniSeStatus !== "ok" ? ooniSeStatus : derived?.ooniSeStatus || ooniSeStatus;
  for (const cand of resolveCanonicalIso3Candidates(isoOrCode)) {
    const raw = items[cand];
    if (!Array.isArray(raw) || raw.length < 2) continue;
    const idx = Number(raw[0] || 0);
    const mask = Number(raw[1] || 0);
    if (!shouldSurfaceSeBridge({ mask, regime: effectiveRegime, ooniSeStatus: effectiveStatus })) return null;
    const url = buildScriptureEarthUrl(idx, uiLocale);
    if (!url) return null;
    return {
      iso: cand,
      idx,
      mask,
      url,
      badges: formatSeCapabilityBadges(mask, uiLocale),
      hasDirectContent: (mask & SE_DIRECT_VALUE_MASK) !== 0,
    };
  }
  return null;
}
