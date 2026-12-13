import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import { formatSeBridgeRecommendationChipHtml } from "../../web/mostrador/bridge_and_chapter.js";
import {
  findDirectSimplexForLang,
  hydrateReactiveMirrorAndOoniContext,
} from "../../web/mostrador/distribution_and_ooni_client.js";
import { resolveSeBridgeRecommendation } from "../../web/mostrador/language_capability_core.js";
import { renderUnified13Plus2SelectorHtml } from "../../web/mostrador/print_unified_options.js";

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE-OPT-A12: se_bridge_index surfaces actionable bridge chip for partial portions (< 66 books)", () => {
  const seBridgeDoc = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/se_bridge_index.json"), "utf8"),
  );
  const rec = resolveSeBridgeRecommendation({
    iso: "stp",
    seBridgeIndex: seBridgeDoc,
    availableBooksCount: 27,
    ssotEntry: { country: "MX" },
  });
  assert.equal(rec.partialCorpus, true);
  assert.equal(rec.hasSeBridge, true);
  assert.equal(rec.recommendedBridgeCode, "es");
  const chipHtml = formatSeBridgeRecommendationChipHtml({
    recommendedBridgeCode: rec.recommendedBridgeCode,
    uiLocale: "es",
  });
  assert.match(chipHtml, /data-bridge-recommend="es"/);
  assert.match(chipHtml, /puente recomendado \(ES\)/);
});

test("SLICE-OPT-A13: hydrateReactiveMirrorAndOoniContext loads local JSONs with zero external network leaks in R4/CN", async () => {
  const mirrorsDoc = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/distribution_mirrors.json"), "utf8"),
  );
  const ooniDoc = JSON.parse(
    fs.readFileSync(path.join(REPO_ROOT, "web/data/ooni_reachability_snapshot.json"), "utf8"),
  );
  const requestedUrls = [];
  const fakeFetch = async (url) => {
    requestedUrls.push(String(url));
    if (String(url).startsWith("http")) {
      throw new Error(`Forbidden external probe in censored regime: ${url}`);
    }
    const payload = String(url).includes("ooni_reachability_snapshot") ? ooniDoc : mirrorsDoc;
    return { ok: true, json: async () => payload };
  };

  const state = { lang: "zh-Hans", countryIso2: "CN" };
  const res = await hydrateReactiveMirrorAndOoniContext({
    state,
    fetchImpl: fakeFetch,
    countryCode: "CN",
  });
  assert.equal(requestedUrls.every((u) => !/^https?:/i.test(u)), true);
  assert.equal(res.ooni.regime, "R4");
  assert.ok(findDirectSimplexForLang(state.distributionMirrors, "es")?.release_url);
});

test("SLICE-OPT-A14: renderUnified13Plus2SelectorHtml hides CLI Braille jargon in visible prose", () => {
  const html = renderUnified13Plus2SelectorHtml({
    state: { activePrintProfileId: "02_2col_pastoral" },
    archiveFullEditions: { total_editions: 221 },
    uiLocale: "es",
  });
  const textOnly = html.replace(/<[^>]+>/g, " ");
  assert.doesNotMatch(textOnly, /11_braille_nemeth_b70|CLI\/archivo/);
  assert.match(textOnly, /Alta visibilidad/);
});

test("SLICE-RC-B12: OONI diagnostic badge stays silent in R1 and absent in Evangelios", async () => {
  const { mountOfflineFontVaultSubpanel } = await import("../../web/mostrador/offline_library_panel.js");
  const renderHostFor = (state) => {
    const host = { innerHTML: "" };
    const doc = {
      getElementById: (id) => (id === "editorialFontPackVaultPanel" ? host : null),
      createElement: () => ({ id: "", innerHTML: "", setAttribute() {}, querySelectorAll: () => [] }),
    };
    mountOfflineFontVaultSubpanel({
      state,
      dataLayer: { getHydratedOfflinePacksCatalog: () => [], getHydratedFontManifest: () => null },
      targetDoc: doc,
      getEl: (id) => (id === "editorialFontPackVaultPanel" ? host : null),
      ensureShareChildHost: () => host,
    });
    return host.innerHTML;
  };
  const r1Html = renderHostFor({ activeWork: "biblia", lang: "es", uiLocale: "es", empiricalRegime: "R1", ooniSeStatus: "ok", preferLocalMirror: false });
  assert.doesNotMatch(r1Html, /data-ooni-status=/, "OONI badge must stay silent in R1");
  const r4BibliaHtml = renderHostFor({ activeWork: "biblia", lang: "es", uiLocale: "es", empiricalRegime: "R4", ooniSeStatus: "blocked", preferLocalMirror: true });
  assert.match(r4BibliaHtml, /data-ooni-status="blocked"/, "OONI badge must still warn in censored Bible R4");
  const evHtml = renderHostFor({ activeWork: "evangelios", lang: "es", uiLocale: "es", empiricalRegime: "R4", ooniSeStatus: "blocked", preferLocalMirror: true });
  assert.doesNotMatch(evHtml, /data-ooni-status=/, "OONI badge must be omitted in Evangelios");
});
