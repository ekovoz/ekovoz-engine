import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import {
  SE_CAP_BITS,
  SE_NAV_BY_LOCALE,
  buildScriptureEarthUrl,
  formatSeCapabilityBadges,
  lookupSeBridgeForIso,
  resolveCanonicalIso3Candidates,
  shouldSurfaceSeBridge,
} from "../../web/mostrador/se_bridge_core.js";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..", "..");

function dirSizeBytes(dir) {
  let total = 0;
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) total += dirSizeBytes(full);
    else if (ent.isFile()) total += fs.statSync(full).size;
  }
  return total;
}

test("S_SE1_02_macrolanguage_multi_rod_nav10_and_r3_r5_gate", () => {
  const heCandidates = resolveCanonicalIso3Candidates("he");
  assert.ok(heCandidates.includes("heb"));
  assert.ok(resolveCanonicalIso3Candidates("pus").includes("pbt"));
  assert.ok(resolveCanonicalIso3Candidates("ful").includes("fuf"));
  assert.ok(resolveCanonicalIso3Candidates("sw").includes("swh"));
  assert.ok(resolveCanonicalIso3Candidates("zh-Hant").includes("cmn"));

  const tukMask = SE_CAP_BITS.SAB_TEXT | SE_CAP_BITS.APP | SE_CAP_BITS.MULTI_ROD | SE_CAP_BITS.YOUVERSION;

  assert.equal(Object.keys(SE_NAV_BY_LOCALE).length, 12);
  assert.equal(buildScriptureEarthUrl(2104, "ar"), "https://scriptureearth.org/00arb.php?idx=2104");
  assert.equal(buildScriptureEarthUrl(2104, "ru"), "https://scriptureearth.org/00rus.php?idx=2104");
  assert.equal(buildScriptureEarthUrl(2104, "es"), "https://scriptureearth.org/00spa.php?idx=2104");
  assert.equal(buildScriptureEarthUrl(2104, "zh-Hans"), "https://scriptureearth.org/00cmn.php?idx=2104");
  assert.equal(buildScriptureEarthUrl(2104, "hi"), "https://scriptureearth.org/00eng.php?idx=2104");

  const externalOnlyMask = SE_CAP_BITS.VIDEO | SE_CAP_BITS.YOUVERSION | SE_CAP_BITS.GRN;
  assert.equal(shouldSurfaceSeBridge({ mask: externalOnlyMask, regime: "R1" }), true);
  assert.equal(shouldSurfaceSeBridge({ mask: externalOnlyMask, regime: "R3" }), false);
  assert.equal(shouldSurfaceSeBridge({ mask: externalOnlyMask, regime: "R5" }), false);

  assert.equal(shouldSurfaceSeBridge({ mask: tukMask, regime: "R5", ooniSeStatus: "ok" }), true);
  assert.equal(shouldSurfaceSeBridge({ mask: tukMask, regime: "R5", ooniSeStatus: "blocked" }), false);

  const mockIndex = { schema: "se-bridge-v1", items: { pbt: [915, SE_CAP_BITS.PDF_TEXT | SE_CAP_BITS.AUDIO], acm: [625, externalOnlyMask] } };
  const match = lookupSeBridgeForIso(mockIndex, "pus", { uiLocale: "fa", regime: "R3" });
  assert.ok(match && match.iso === "pbt" && match.hasDirectContent === true);
  assert.ok(match.badges.includes("PDF") && match.badges.includes("Audio"));
  assert.equal(lookupSeBridgeForIso(mockIndex, "acm", { uiLocale: "ar", regime: "R3" }), null);
  assert.ok(formatSeCapabilityBadges(tukMask, "en").includes("Web Text"));
});

test("S_SE1_06_materialized_index_shards_budget_scott_offer_and_zero_secrets", () => {
  const idxPath = path.join(ROOT, "web", "data", "se_bridge_index.json");
  assert.ok(fs.existsSync(idxPath), "Missing web/data/se_bridge_index.json");
  const idxBytes = fs.statSync(idxPath).size;
  assert.ok(idxBytes <= 80_000, `se_bridge_index.json exceeds 80 KB budget: ${idxBytes} B`);

  const idxRaw = fs.readFileSync(idxPath, "utf8");
  assert.doesNotMatch(idxRaw, /\?key=[A-Za-z0-9]{16,}|SCRIPTUREEARTH_API_KEY\s*[:=]\s*["']?[A-Za-z0-9]{16,}/i);
  const idx = JSON.parse(idxRaw);
  assert.equal(idx.schema, "se-bridge-v1");
  assert.ok(Object.keys(idx.items).length >= 3900, "Expected >= 3900 SE ISOs indexed");
  const tuk = idx.items.tuk;
  assert.ok(Array.isArray(tuk) && (tuk[1] & SE_CAP_BITS.SAB_TEXT) !== 0, "tuk must pick Iran SAB variant");

  let totalAltCount = 0;
  for (let i = 1; i <= 12; i += 1) {
    const sp = path.join(ROOT, "web", "shards", `region_${String(i).padStart(2, "0")}.json`);
    const shard = JSON.parse(fs.readFileSync(sp, "utf8"));
    assert.ok(Array.isArray(shard.featured_languages) && shard.featured_languages.length > 0);
    assert.ok(Array.isArray(shard.featured_languages[0]) && shard.featured_languages[0].length === 4, `Shard ${i} must preserve 4-tuple contract`);
    assert.ok(shard.alt_names && typeof shard.alt_names === "object", `Shard ${i} missing alt_names`);
    totalAltCount += Object.values(shard.alt_names).reduce((a, arr) => a + arr.length, 0);
  }
  assert.ok(totalAltCount >= 10_000, `Expected >= 10,000 deduplicated alt_names, got ${totalAltCount}`);

  const csvPath = path.join(ROOT, "obras", "biblia", "campo", "scriptureearth_other_links_offer.csv");
  const csvLines = fs.readFileSync(csvPath, "utf8").trim().split(/\r?\n/);
  const lote1 = csvLines.filter((l) => l.startsWith("Lote1_Simplex24,"));
  assert.equal(lote1.length, 22, `Expected exactly 22 Lote1 core Simplex PDFs missing on SE, got ${lote1.length}`);
  for (const row of lote1) {
    assert.match(row, /https:\/\/ekovoz\.github\.io\/pdf\/[^,]+\//);
    assert.match(row, /https:\/\/archive\.org\/download\/ekovoz-open-bible-john-simplex-24\//);
  }

  const webBytes = dirSizeBytes(path.join(ROOT, "web"));
  assert.ok(webBytes < 30_000_000, `web/ physical budget exceeded: ${webBytes} B >= 30,000,000 B`);
});

test("SLICE_MA_B05: drawer_study < 600 LOC, visible 5..18 word pager, native SE+OONI+vehicular_bridges banner", async () => {
  const studyLoc = fs.readFileSync(path.join(ROOT, "web/mostrador/drawer_study.js"), "utf8").split(/\r?\n/).length;
  assert.ok(studyLoc < 600, `drawer_study.js must be < 600 LOC (got ${studyLoc})`);

  const { renderStudyWordPagerHtml } = await import("../../web/mostrador/study_word_pager.js");
  const pagerHtml = renderStudyWordPagerHtml({ page: 1, totalPages: 1, totalItems: 6, startIndex: 0, endIndex: 6, pageSize: 18, uiLocale: "es" });
  assert.match(pagerHtml, /id="studyWordPagerBar"/);
  assert.match(pagerHtml, /5–18/);

  const { renderScriptureEarthBridgeBannerHtml } = await import("../../web/mostrador/polyglot_picker_view.js");
  const seCard = renderScriptureEarthBridgeBannerHtml(
    { iso: "pbt", url: "https://scriptureearth.org/00fas.php?idx=915", badges: ["PDF", "Audio"] },
    { uiLocale: "es", langLabel: "Pashto", ooniSeStatus: "blocked", regime: "R4", hasVehicularBridges: true },
  );
  assert.match(seCard, /data-ooni-status="blocked"/);
  assert.match(seCard, /data-vehicular-bridges="true"/);
  assert.match(seCard, /Puentes regionales activos/);
  assert.doesNotMatch(seCard, /datos\/#cobertura/);
});
