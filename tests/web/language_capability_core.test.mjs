import { describe, it } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import {
  SUPPORTED_I18N_LOCALES,
  getHostedCorpusCount,
  isHostedCorpusLanguage,
  loadSeBridgeIndexSingleFlight,
  pickSupportedAssetLocale,
  resolveLanguageCapabilities,
} from "../../web/mostrador/language_capability_core.js";
import { CORE_WEB_BOOK_NAMES_LANGS } from "../../web/mostrador/pack_route_resolver.js";
import {
  ensureVehicularBridgesLoaded,
  resolveRegionalBridgeLanguage21,
} from "../../web/mostrador/bridge_and_chapter.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

describe("OLA-LC1 Phase 1: L0 language_capability_core, single-flight & vehicular bridges", () => {
  it("S_LC1_01_finite_asset_sets_match_disk_and_pick_locale_avoids_missing_isos", () => {
    const diskI18n = new Set(
      fs.readdirSync(path.join(REPO_ROOT, "web/i18n"))
        .filter((f) => f.endsWith(".json") && f !== "index.json")
        .map((f) => f.replace(/\.json$/, "")),
    );
    const diskFelices = new Set(
      fs.readdirSync(path.join(REPO_ROOT, "web/data/felices"))
        .filter((f) => f.endsWith(".json"))
        .map((f) => f.replace(/\.json$/, "")),
    );
    const diskBookNames = new Set(
      fs.readdirSync(path.join(REPO_ROOT, "web/data/book_names"))
        .filter((f) => f.endsWith(".json"))
        .map((f) => f.replace(/\.json$/, "")),
    );

    assert.deepEqual([...SUPPORTED_I18N_LOCALES].sort(), [...diskI18n].sort());
    for (const loc of diskFelices) {
      assert.equal(resolveLanguageCapabilities(loc).hasFelices, true, `missing felices locale ${loc}`);
    }
    assert.deepEqual([...CORE_WEB_BOOK_NAMES_LANGS].sort(), [...diskBookNames].sort());

    assert.equal(pickSupportedAssetLocale("es-MX", SUPPORTED_I18N_LOCALES), "es");
    assert.equal(pickSupportedAssetLocale("zh-hans", SUPPORTED_I18N_LOCALES), "zh-Hans");
    assert.equal(pickSupportedAssetLocale("tzh", SUPPORTED_I18N_LOCALES), null);
    assert.equal(resolveLanguageCapabilities("hch").hasFelices, false);
    assert.equal(pickSupportedAssetLocale("amh", CORE_WEB_BOOK_NAMES_LANGS), null);
  });

  it("S_LC1_01_single_flight_coalesces_6_concurrent_calls_and_recovers_after_failure", async () => {
    let calls = 0;
    const mockFetch = async () => {
      calls += 1;
      await new Promise((r) => setTimeout(r, 15));
      return {
        ok: true,
        json: async () => ({ schema: "se-bridge-v1", items: { tzh: [179, 26] } }),
      };
    };

    const results = await Promise.all(
      Array.from({ length: 6 }, () => loadSeBridgeIndexSingleFlight(mockFetch)),
    );
    assert.equal(calls, 1);
    for (const r of results) {
      assert.deepEqual(r.items.tzh, [179, 26]);
    }
    const cachedFollowUp = await loadSeBridgeIndexSingleFlight(mockFetch);
    assert.equal(calls, 1);
    assert.deepEqual(cachedFollowUp.items.tzh, [179, 26]);

    let failAttempts = 0;
    const flakyFetch = async () => {
      failAttempts += 1;
      if (failAttempts === 1) return { ok: false };
      return { ok: true, json: async () => ({ schema: "se-bridge-v1", items: { amh: [639, 10] } }) };
    };
    const firstTry = await loadSeBridgeIndexSingleFlight(flakyFetch);
    assert.deepEqual(firstTry.items, {});
    const secondTry = await loadSeBridgeIndexSingleFlight(flakyFetch);
    assert.equal(failAttempts, 2);
    assert.deepEqual(secondTry.items.amh, [639, 10]);
  });

  it("S_LC1_03_hosted_corpus_detection_and_263_count_replace_hardcoded_fossil_set", () => {
    const manifest = JSON.parse(
      fs.readFileSync(path.join(REPO_ROOT, "web/data/offline_packs_catalog.json"), "utf8"),
    );
    const expectedHostedCount = manifest.packs.length;
    assert.ok(expectedHostedCount >= 262, `expected >= 262 hosted corpora, got ${expectedHostedCount}`);
    assert.equal(getHostedCorpusCount({ offlinePacksCatalog: manifest }), expectedHostedCount);
    assert.equal(isHostedCorpusLanguage("hau", { offlinePacksCatalog: manifest }), true);
    assert.equal(isHostedCorpusLanguage("tzh", { offlinePacksCatalog: manifest }), false);
    assert.equal(isHostedCorpusLanguage("amh", { offlinePacksCatalog: manifest }), false);

    const caps = resolveLanguageCapabilities("amh", { offlinePacksCatalog: manifest });
    assert.equal(caps.isHosted, false);
    assert.equal(caps.hasI18n, false);
    assert.equal(caps.hasFelices, false);
    assert.equal(caps.hasDataBookNames, false);
    assert.equal(caps.hostedCorpusCount, expectedHostedCount);
  });

  it("S_LC1_02_amh_resolves_english_not_french_before_and_after_ssot_load", async () => {
    assert.equal(resolveRegionalBridgeLanguage21({ lang: "amh" }).code, "en");
    assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 8 }).code, "sw");
    assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 3 }).code, "fr");

    const vbDoc = JSON.parse(
      fs.readFileSync(path.join(REPO_ROOT, "web/data/vehicular_bridges.json"), "utf8"),
    );
    await ensureVehicularBridgesLoaded(async () => ({
      ok: true,
      json: async () => vbDoc,
    }));
    const amhBridge = resolveRegionalBridgeLanguage21({ lang: "amh" });
    assert.notEqual(amhBridge.code, "fr");
    assert.equal(amhBridge.code, "en");
  });
});
