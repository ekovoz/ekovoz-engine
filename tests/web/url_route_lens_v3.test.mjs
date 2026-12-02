import assert from "node:assert/strict";
import test from "node:test";

import {
  WORK_LIFECYCLE,
  createEkovozStore,
  isRegisteredWorkId,
  setActiveWork,
} from "../../web/mostrador/state_store.js";
import {
  FELICES_PLATE_TO_BIBLE_COORDINATE,
  intentToSheetId,
  normalizeRouteDose,
  normalizeRouteIntent,
  parseInitialRouteAndLocale,
  resolveDefaultCorpusLangForUi,
  serializeMostradorRouteQuery,
} from "../../web/mostrador/url_route_lens.js";

test("SLICE_V3HIG_01: url_route_lens parses intent, dose, bridge, profile, and preserves them symmetrically", () => {
  assert.equal(normalizeRouteIntent("improve"), "workshop");
  assert.equal(normalizeRouteIntent("workshop"), "workshop");
  assert.equal(normalizeRouteIntent("", "studio"), "study");
  assert.equal(normalizeRouteDose("2"), 2);
  assert.equal(normalizeRouteDose("dose3"), 3);
  assert.equal(normalizeRouteDose("invalid"), null);
  assert.equal(intentToSheetId("workshop"), "field");
  assert.equal(intentToSheetId("print"), "print");

  const route = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=es&lang=stp&intent=print&dose=2&bridge=fr&profile=06_bilingue_paralela&ref=ROM.1.16",
  });
  assert.equal(route.work, "biblia");
  assert.equal(route.lang, "stp");
  assert.equal(route.intent, "print");
  assert.equal(route.sheet, "print");
  assert.equal(route.dose, 2);
  assert.equal(route.bridge, "fr");
  assert.equal(route.profile, "06_bilingue_paralela");
  assert.equal(route.ref, "ROM.1.16");

  const roundTrip = serializeMostradorRouteQuery({
    activeWork: route.work,
    uiLocale: route.ui,
    lang: route.lang,
    ref: route.ref,
    activeIntent: route.intent,
    activeSheet: route.sheet,
    activeDose: route.dose,
    bridgeLang: route.bridge,
    edition: route.profile,
  });
  const reparsed = parseInitialRouteAndLocale({ search: roundTrip });
  assert.equal(reparsed.intent, "print");
  assert.equal(reparsed.sheet, "print");
  assert.equal(reparsed.dose, 2);
  assert.equal(reparsed.bridge, "fr");
  assert.equal(reparsed.profile, "06_bilingue_paralela");
});

test("SLICE_V3HIG_01_02: R11 draft gate remains enforced and WORK_REGISTRY drives setActiveWork", () => {
  assert.equal(resolveDefaultCorpusLangForUi("zh-Hans"), "zh-Hans");
  assert.equal(Object.keys(FELICES_PLATE_TO_BIBLE_COORDINATE).length, 27);
  assert.equal(isRegisteredWorkId("biblia"), true);
  assert.equal(isRegisteredWorkId("felices"), true);
  assert.equal(isRegisteredWorkId("evangelios"), true);
  assert.equal(isRegisteredWorkId("unknown_work"), false);
  assert.equal(WORK_LIFECYCLE.evangelios, "draft");

  const blocked = parseInitialRouteAndLocale({ search: "?work=evangelios&week=s04" });
  assert.equal(blocked.work, "biblia");
  assert.equal(blocked.blockedDraftWork, "evangelios");

  const customLifecycle = Object.freeze({ ...WORK_LIFECYCLE, salterio: "public" });
  const store = createEkovozStore();
  assert.equal(setActiveWork(store, "felices", customLifecycle), "felices");
  assert.equal(setActiveWork(store, "salterio", customLifecycle), "salterio");
  assert.equal(setActiveWork(store, "nope", customLifecycle), "biblia");
});

test("SLICE_EKO_EXIT_23: 5 real-mission exit drills (persecution stealth, long-tail, tier1, photocopy, offline escape)", async () => {
  const { resolveSafeDownloadFilename } = await import("../../web/mostrador/stealth_filename.js");
  const { partitionLanguagesTier1AndLongTail } = await import("../../web/mostrador/language_selector_view.js");
  const { simulateKanungoSauvolaGeneration } = await import("../../web/mostrador/social_and_photocopy_cards.js");
  const { selectBimodalAirgapChannel } = await import("../../web/mostrador/drawer_share.js");
  const { resolveCapabilityIntentLayer } = await import("../../web/mostrador/dom_projection_contracts.js");

  // (A) Persecution mobile stealth filename hides Bible/language identifiers
  const stealthName = resolveSafeDownloadFilename({ lang: "fa", book: "JHN", chapter: 1, stealthMode: true }, { kind: "pdf_dose1" });
  assert.doesNotMatch(stealthName, /biblia|bible|ekovoz|farsi/i);

  // (B) Long-tail equity without mixing sister-work bn-BD into biblia
  const part = partitionLanguagesTier1AndLongTail([
    { code: "ar" },
    { code: "stp", sovereignSeal: "TIER_2_FIELD_DRAFT" },
    { code: "bn-BD" },
  ], { activeWork: "biblia" });
  assert.equal(part.counts.tier1Count, 1);
  assert.equal(part.counts.longTailCount, 1);

  // (C) Tier 1 Full Bible intent resolves within <= 2 hops
  assert.ok(resolveCapabilityIntentLayer("print").maxHops <= 2);

  // (D) Rural photocopy monotonicity G0 >= G1 >= G3
  const g0 = simulateKanungoSauvolaGeneration(0, 0.25, 300).contrastRatio;
  const g3 = simulateKanungoSauvolaGeneration(3, 0.25, 300).contrastRatio;
  assert.ok(g0 >= g3, `Expected G0(${g0}) >= G3(${g3})`);

  // (E) Shannon-Nyquist payload routing to standalone Quine HTML vs native share
  assert.equal(selectBimodalAirgapChannel(2048).mode, "file-or-quine-html");
  assert.equal(selectBimodalAirgapChannel(1024 * 1024).mode, "file-or-quine-html");
});

test("S_C77_09_11_survival_locales_and_bridge_profile_route_roundtrip", () => {
  for (const loc of ["vie", "mya", "npi", "lao", "sw", "hau"]) {
    assert.equal(resolveDefaultCorpusLangForUi(loc), loc, `${loc} UI must resolve native corpus lang`);
  }
  const parsed = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=es&lang=stp&bridge=es&intent=print&dose=1&profile=01_1col_lectura",
  });
  assert.equal(parsed.lang, "stp");
  assert.equal(parsed.bridge, "es");
  assert.equal(parsed.edition, "01_1col_lectura");
  assert.equal(parsed.profile, "01_1col_lectura");
});

test("S_C77B_03_edition_vs_ortho_profile_disambiguation", () => {
  const parsed = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=ar&lang=ar&intent=print&dose=1&edition=01_1col_lectura&profile=TASHKEEL_STRIPPED&bridge=en",
  });
  assert.equal(parsed.edition, "01_1col_lectura");
  assert.equal(parsed.ortho, "TASHKEEL_STRIPPED");
  assert.equal(parsed.bridge, "en");
  const outQuery = serializeMostradorRouteQuery({
    work: "biblia",
    ui: "ar",
    lang: "ar",
    intent: "print",
    dose: 1,
    edition: "01_1col_lectura",
    ortho: "TASHKEEL_STRIPPED",
    bridge: "en",
  });
  assert.match(outQuery, /edition=01_1col_lectura/);
  assert.match(outQuery, /ortho=TASHKEEL_STRIPPED/);
});
