// ============================================================================
// web/mostrador/distribution_and_ooni_client.js — Cargador L0 Perezoso (0 KB Cold Boot)
// Carga bajo demanda `data/distribution_mirrors.json` (7 ZIPs diáspora + 24 PDFs Simplex)
// y `data/ooni_reachability_snapshot.json` (estado empírico OONI) sin usar Node.
// ============================================================================

import { SE_DIRECT_VALUE_MASK, resolveCountryOoniBridgePolicy } from "./se_bridge_core.js";

const memCache = new Map();

async function fetchJsonLazy(relPath, { baseUrl = "", fetchImpl = globalThis.fetch, force = false } = {}) {
  const key = `${baseUrl}::${relPath}`;
  if (!force && memCache.has(key)) return memCache.get(key);
  if (typeof fetchImpl !== "function") return null;
  const p = (async () => {
    try {
      const resp = await fetchImpl(`${baseUrl}${relPath}`, { cache: "no-store" });
      if (!resp || !resp.ok) return null;
      return await resp.json();
    } catch {
      return null;
    }
  })();
  memCache.set(key, p);
  const resolved = await p;
  if (!resolved) memCache.delete(key);
  return resolved;
}

export function loadDistributionMirrors(opts = {}) {
  return fetchJsonLazy("data/distribution_mirrors.json", opts);
}

export function loadOoniReachabilitySnapshot(opts = {}) {
  return fetchJsonLazy("data/ooni_reachability_snapshot.json", opts);
}

export function findDirectSimplexForLang(mirrorsDoc = null, langCode = "es") {
  const clean = String(langCode || "es").trim().toLowerCase();
  const base = clean.split(/[-_]/)[0];
  const list = Array.isArray(mirrorsDoc?.direct_simplex_pdfs) ? mirrorsDoc.direct_simplex_pdfs : [];
  return (
    list.find((item) => String(item?.lang || "").trim().toLowerCase() === clean && (Number(item?.mask ?? SE_DIRECT_VALUE_MASK) & SE_DIRECT_VALUE_MASK) !== 0) ||
    list.find((item) => String(item?.lang || "").trim().toLowerCase() === clean) ||
    list.find((item) => String(item?.lang || "").trim().toLowerCase() === base) ||
    null
  );
}

export function listRegionalDiasporaZips(mirrorsDoc = null) {
  return Array.isArray(mirrorsDoc?.regional_zips) ? mirrorsDoc.regional_zips : [];
}

export function hydrateOoniStateFromSnapshot(state = {}, snapshotDoc = null, countryCode = "") {
  const iso2 = String(countryCode || state?.countryIso2 || "").trim().toUpperCase().slice(0, 2);
  if (!state || typeof state !== "object" || !snapshotDoc || typeof snapshotDoc !== "object" || String(snapshotDoc.status || "").toLowerCase() === "no_sample") {
    const out = { regime: state?.empiricalRegime || "R1", ooniSeStatus: "uncertain_no_sample", preferLocalMirror: true };
    if (state && typeof state === "object") {
      state.empiricalRegime = out.regime;
      state.ooniSeStatus = out.ooniSeStatus;
      state.preferLocalMirror = true;
    }
    return out;
  }
  const countries = snapshotDoc.countries && typeof snapshotDoc.countries === "object" ? snapshotDoc.countries : {};
  const hasExplicitCountry = Boolean(iso2 && countries[iso2]);
  const blockedList = Array.isArray(snapshotDoc.blocked_countries)
    ? snapshotDoc.blocked_countries.map((c) => String(c || "").toUpperCase())
    : [];
  const isBlocked = Boolean(iso2 && blockedList.includes(iso2));
  const policy = resolveCountryOoniBridgePolicy(snapshotDoc, iso2);
  const seStatus = !hasExplicitCountry && !isBlocked && (!iso2 || policy.ooniSeStatus === "ok" && !snapshotDoc.countries?.[iso2])
    ? (snapshotDoc.countries && Object.keys(snapshotDoc.countries).length > 0 && !iso2 ? "uncertain_no_sample" : !hasExplicitCountry && iso2 ? "uncertain_no_sample" : policy.ooniSeStatus)
    : policy.ooniSeStatus;
  const preferLocalMirror = seStatus !== "ok";
  state.empiricalRegime = policy.regime;
  state.ooniSeStatus = seStatus;
  state.preferLocalMirror = preferLocalMirror;
  state.ooniReachabilitySnapshot = snapshotDoc;
  return { regime: policy.regime, ooniSeStatus: seStatus, preferLocalMirror };
}

export function isRestrictedNetworkRegime(regime = "R1") {
  return /^R[345]$/i.test(String(regime || "R1").trim());
}

export async function hydrateReactiveMirrorAndOoniContext({
  state = {},
  baseUrl = "",
  fetchImpl = globalThis.fetch,
  countryCode = "",
  userInitiated = true,
} = {}) {
  const regimeNow = String(state?.empiricalRegime || "R1").trim().toUpperCase();
  if (!userInitiated && isRestrictedNetworkRegime(regimeNow)) {
    return {
      mirrorsDoc: state?.distributionMirrors || null,
      snapshotDoc: state?.ooniReachabilitySnapshot || null,
      ooni: {
        regime: regimeNow,
        ooniSeStatus: state?.ooniSeStatus || "uncertain_no_sample",
        preferLocalMirror: true,
        skippedPassiveProbe: true,
      },
    };
  }
  const [mirrorsDoc, snapshotDoc] = await Promise.all([
    state?.distributionMirrors || loadDistributionMirrors({ baseUrl, fetchImpl }),
    state?.ooniReachabilitySnapshot || loadOoniReachabilitySnapshot({ baseUrl, fetchImpl }),
  ]);
  if (mirrorsDoc && state && typeof state === "object") {
    state.distributionMirrors = mirrorsDoc;
  }
  const ooni = hydrateOoniStateFromSnapshot(state, snapshotDoc, countryCode);
  return { mirrorsDoc, snapshotDoc, ooni };
}
