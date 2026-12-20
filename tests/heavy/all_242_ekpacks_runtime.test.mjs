import * as _imp0 from "node:assert/strict";
import * as _imp1 from "node:fs";
import * as _imp2 from "node:path";
import * as _imp3 from "node:test";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/data_layer.js";
import * as _imp6 from "../../web/mostrador/data_layer_packs.js";

// === [all_242_ekpacks_runtime.test.mjs] ===
{
const assert = _imp0.default ?? _imp0;
const fs = _imp1.default ?? _imp1;
const path = _imp2.default ?? _imp2;
const test = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { STATUS, createDataLayer } = _imp5;
const { resolveCandidatePackUrls } = _imp6;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const WEB_DIR = path.join(REPO_ROOT, "web");
const PACKS_DIR = path.join(REPO_ROOT, "packs");

function indexCaseSensitiveTree() {
  const exactFiles = new Map();
  const walk = (dir, prefix) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
      if (entry.isDirectory()) walk(full, rel);
      else exactFiles.set(rel, full);
    }
  };
  walk(WEB_DIR, "");
  walk(PACKS_DIR, "packs");
  return exactFiles;
}

test("D13-SEO: 100% (242/242) active ekpacks resolve case-sensitively, verify Ed25519+EM2, and decode live scripture via WASM", async () => {
  const exactFiles = indexCaseSensitiveTree();
  const catalog = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "data", "offline_packs_catalog.json"), "utf8"),
  );
  assert.ok(
    Array.isArray(catalog.packs) && catalog.packs.length >= 242,
    `Expected >= 242 packs in offline_packs_catalog.json, got ${catalog.packs?.length}`,
  );

  const source = {
    isFetchNetworkSource: true,
    async getJson(rel) {
      const p = exactFiles.get(rel);
      return p ? JSON.parse(fs.readFileSync(p, "utf8")) : null;
    },
    async getBytes(rel) {
      const p = exactFiles.get(rel);
      return p ? new Uint8Array(fs.readFileSync(p)) : null;
    },
    async getRangeBytes(rel, s, e) {
      const p = exactFiles.get(rel);
      if (!p) return null;
      const buf = fs.readFileSync(p);
      return new Uint8Array(buf.subarray(s, Math.min(buf.length, e + 1)));
    },
    async getText(rel) {
      const p = exactFiles.get(rel);
      return p ? fs.readFileSync(p, "utf8") : null;
    },
  };

  const layer = createDataLayer({ source, cacheLimit: 64 });
  const failures = [];
  let readyCount = 0;

  for (const item of catalog.packs) {
    const lang = String(item.lang || "").trim();
    const candidates = resolveCandidatePackUrls(lang, { packCatalog: catalog });
    if (candidates.length === 0 || !exactFiles.has(candidates[0])) {
      failures.push({ lang, stage: "route_case_exact", candidates });
      continue;
    }

    let res = await layer.loadChapter({ lang, book: "JHN", chapter: 1 });
    if (
      res.status !== STATUS.READY &&
      (res.reason === "book_missing_in_ekpack" || res.reason === "empty_chapter")
    ) {
      const first = await layer.findFirstAvailableChapter(lang, "JHN");
      if (first && first.book && first.chapter) {
        res = await layer.loadChapter({ lang, book: first.book, chapter: first.chapter });
      }
    }
    if (res.status === STATUS.READY && Array.isArray(res.verses) && res.verses.length > 0) {
      readyCount += 1;
    } else {
      failures.push({ lang, stage: "decode", reason: res.reason, firstCandidate: candidates[0] });
    }
  }

  assert.deepEqual(failures, [], `Runtime failures across ${catalog.packs.length} packs: ${JSON.stringify(failures)}`);
  assert.equal(readyCount, catalog.packs.length);

  // Explicit sentinel assertions covering BCP-47 mixed case & partial portion ladders
  for (const [lang, expectedBook, expectedCh] of [
    ["zh-Hans", "JHN", 1],
    ["zh-Hant", "JHN", 1],
    ["arp", "LUK", 1],
    ["kky", "MAT", 21],
    ["yij", "LUK", 15],
    ["nce", "MRK", 1],
  ]) {
    const found = await layer.findFirstAvailableChapter(lang, "JHN");
    assert.ok(found, `Expected available chapter for ${lang}`);
    assert.equal(found.book, expectedBook);
    assert.equal(found.chapter, expectedCh);
  }
});

test("D2-DESB: vehicular_bridges.json guarda paridad 1:1 con vehicular_bridges.tsv", () => {
  const tsvPath = path.join(REPO_ROOT, "obras", "biblia", "indices", "vehicular_bridges.tsv");
  const jsonPath = path.join(WEB_DIR, "data", "vehicular_bridges.json");
  const tsvLines = fs
    .readFileSync(tsvPath, "utf8")
    .split(/\r?\n/)
    .slice(1)
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith("#"));
  const doc = JSON.parse(fs.readFileSync(jsonPath, "utf8"));
  assert.equal(doc.total_entries, tsvLines.length);
  assert.equal(Object.keys(doc.bridges).length, tsvLines.length);
  assert.equal(doc.bridges.pnb.bridge_iso3, "urd");
  assert.equal(doc.bridges.uzn.bridge_iso3, "rus");
  assert.equal(doc.bridges.amh.bridge_iso3, null);
});

test("D8-GEO: country_noahs_ark.json guarda paridad 1:1 con iso3166_countries.tsv (200/200)", () => {
  const tsvPath = path.join(REPO_ROOT, "obras", "biblia", "indices", "iso3166_countries.tsv");
  const jsonPath = path.join(WEB_DIR, "data", "country_noahs_ark.json");
  const tsvRows = fs
    .readFileSync(tsvPath, "utf8")
    .split(/\r?\n/)
    .slice(1)
    .map((l) => l.trim())
    .filter((l) => l && !l.startsWith("#"))
    .map((l) => l.split("\t"));
  assert.equal(tsvRows.length, 200);
  const tsvPopSum = tsvRows.reduce((acc, cols) => acc + Number(cols[3] || 0), 0);
  const doc = JSON.parse(fs.readFileSync(jsonPath, "utf8"));
  assert.equal(doc.schema_version, "1.3.0");
  assert.equal(doc.total_countries, 200);
  assert.equal(doc.countries.length, 200);
  assert.equal(doc.buckets.length, 5);
  assert.equal(doc.gap_cause_buckets.length, 5);
  assert.ok(Array.isArray(doc.macro_regions) && doc.macro_regions.length === 12, "Deben existir 12 macrorregiones");
  assert.ok(doc.t1_majority_countries >= 100, "T1Majority must be >= 100 countries");
  assert.equal(doc.t1_majority_countries + doc.t1_co_national_countries, doc.t1_native_countries);
  assert.equal(doc.total_population, tsvPopSum);
  const bucketCountries = doc.buckets.reduce((acc, b) => acc + Number(b.country_count || 0), 0);
  const bucketPop = doc.buckets.reduce((acc, b) => acc + Number(b.population || 0), 0);
  assert.equal(bucketCountries, 200);
  assert.equal(bucketPop, tsvPopSum);
  const causeCountries = doc.gap_cause_buckets.reduce((acc, b) => acc + Number(b.country_count || 0), 0);
  const causePop = doc.gap_cause_buckets.reduce((acc, b) => acc + Number(b.population || 0), 0);
  assert.equal(causeCountries, 200);
  assert.equal(causePop, tsvPopSum);
  const regCountries = doc.macro_regions.reduce((acc, r) => acc + Number(r.country_count || 0), 0);
  const regPop = doc.macro_regions.reduce((acc, r) => acc + Number(r.population || 0), 0);
  assert.equal(regCountries, 200);
  assert.equal(regPop, tsvPopSum);
  for (const r of doc.macro_regions) {
    assert.equal(
      Number(r.t1_majority_population)
        + Number(r.t1_co_national_population)
        + Number(r.t2_t3_native_population)
        + Number(r.vehicular_only_population)
        + Number(r.uncovered_zero_population),
      Number(r.population),
      `Conservación intra-región fallida en R${r.macro_region_id}`,
    );
  }
  const censusDoc = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "master_census_summary.json"), "utf8"));
  const tc = censusDoc.tier_completeness;
  assert.ok(tc && Array.isArray(tc.tiers), "tier_completeness.tiers debe existir");
  assert.equal(tc.world_l1_total, tsvPopSum);
  const tierL1Sum = tc.tiers.reduce((acc, t) => acc + Number(t.l1_speakers || 0), 0);
  assert.equal(tierL1Sum, tsvPopSum, "Conservación de masa en tiers[].l1_speakers");
  if (Array.isArray(tc.open_supply_probe_delta_by_tier) && tc.open_supply_probe_delta_by_tier[0] > 0) {
    const t1 = tc.tiers.find((t) => t.tier === "T1");
    assert.ok(t1 && t1.pct_open_capture < 100, "pct_open_capture T1 debe reflejar candidatos 0-NC/0-ND pendientes");
  }
  assert.ok(!doc.buckets.some((b) => String(b.label || "").includes("Brecha Cero")));
  const byIso = new Map(doc.countries.map((c) => [c.iso2, c]));
  assert.equal(byIso.get("RO")?.gap_cause, "reserved_synthetic_pipeline");
  assert.equal(byIso.get("RO")?.status, "uncovered_zero");
  assert.equal(byIso.get("EG")?.gap_cause, "diglossia_literary_bridge");
  const datosSrc = fs.readFileSync(path.join(WEB_DIR, "datos", "datos.js"), "utf8");
  assert.doesNotMatch(datosSrc, /count:\s*(1020|1550|4594)\b/);
  const tsvIso2 = new Set(tsvRows.map((c) => c[0]));
  const jsonIso2 = new Set(doc.countries.map((c) => c.iso2));
  assert.deepEqual([...jsonIso2].sort(), [...tsvIso2].sort());
});
}
