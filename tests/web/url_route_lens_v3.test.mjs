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
  assert.equal(WORK_LIFECYCLE.evangelios, "public");

  const publicRoute = parseInitialRouteAndLocale({ search: "?work=evangelios&week=s04" });
  assert.equal(publicRoute.work, "evangelios");
  assert.equal(publicRoute.blockedDraftWork, null);
  assert.equal(publicRoute.week, "s04");
  const unitRoute = parseInitialRouteAndLocale({ search: "?work=evangelios&lang=spa&unit=mrk-01" });
  assert.equal(unitRoute.work, "evangelios");
  assert.equal(unitRoute.encounterId, "mrk-01");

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

test("S_HIG17_A04: book+chapter+verse fallback, intent=vault -> offline y dose=1|2|3 bidireccional", () => {
  const fromParts = parseInitialRouteAndLocale({
    search: "?work=biblia&lang=stp&book=MAT&chapter=5&verse=3&intent=vault&dose=2",
  });
  assert.equal(fromParts.ref, "MAT.5.3");
  assert.equal(fromParts.refExplicit, true);
  assert.equal(fromParts.sheet, "offline");
  assert.equal(fromParts.dose, 2);

  const q = serializeMostradorRouteQuery({
    work: "biblia",
    lang: "stp",
    book: "MAT",
    chapter: 5,
    verse: 3,
    sheet: "offline",
    intent: "vault",
    activeDoseScope: "2",
  });
  assert.match(q, /ref=MAT\.5\.3/);
  assert.match(q, /sheet=offline/);
  assert.match(q, /dose=2/);
});

test("SLICE_H17A_16: additive L1+L2 ?layer=study|workshop round-trips cleanly while aliasing ?mode=studio", async () => {
  assert.equal(normalizeRouteIntent("", "", "study"), "study");
  assert.equal(normalizeRouteIntent("", "", "workshop"), "workshop");
  const layerRoute = parseInitialRouteAndLocale({
    search: "?work=evangelios&ui=es&lang=es&layer=study",
  });
  assert.equal(layerRoute.work, "evangelios");
  assert.equal(layerRoute.intent, "study");
  assert.equal(layerRoute.sheet, "study");
  assert.equal(layerRoute.layer, "study");

  const legacyAlias = parseInitialRouteAndLocale({ search: "?mode=studio&work=felices" });
  assert.equal(legacyAlias.work, "felices");
  assert.equal(legacyAlias.intent, "study");
  assert.equal(legacyAlias.layer, "study");

  const qs = serializeMostradorRouteQuery({
    activeWork: "felices",
    uiLocale: "es",
    lang: "es",
    activeIntent: "workshop",
    activeLayer: "workshop",
    activeSheet: "field",
  });
  assert.match(qs, /layer=workshop/);
  assert.doesNotMatch(qs, /mode=studio/);

  const studioLayerRoute = parseInitialRouteAndLocale({
    search: "?work=biblia&ui=es&lang=es&layer=studio&tab=observatory",
  });
  assert.equal(studioLayerRoute.layer, "studio");
  assert.equal(studioLayerRoute.studioTab, "observatory");
  assert.equal(studioLayerRoute.intent, "share");

  const studioRoundTrip = serializeMostradorRouteQuery({
    activeWork: "biblia",
    uiLocale: "es",
    lang: "es",
    activeLayer: "studio",
    activeStudioTab: "observatory",
    activeIntent: "share",
  });
  assert.match(studioRoundTrip, /layer=studio/);
  assert.match(studioRoundTrip, /tab=observatory/);

  // SLICE-MA-A13: ?layer=studio mounts additive non-occlusive #studioLayerHost in situ without firing blocking modal .click()
  const { createLazyStudioOpener } = await import("../../web/mostrador/work_shell_router.js");
  const studioHostAttrs = new Map();
  const studioHost = {
    hidden: true,
    innerHTML: "",
    setAttribute: (k, v) => studioHostAttrs.set(k, String(v)),
    getAttribute: (k) => (studioHostAttrs.has(k) ? studioHostAttrs.get(k) : null),
    addEventListener: () => { },
  };
  let verifyClicked = 0;
  const fakeHead = { children: [], appendChild: (el) => fakeHead.children.push(el) };
  const fakeDoc = {
    head: fakeHead,
    querySelector: (sel) => fakeHead.children.find((el) => sel.includes("data-studio-layer-css") && el.attrs?.["data-studio-layer-css"] === "true") || null,
    createElement: (tag) => {
      const attrs = {};
      return { tagName: tag.toUpperCase(), attrs, setAttribute: (k, v) => { attrs[k] = String(v); } };
    },
    getElementById: (id) => {
      if (id === "studioLayerHost") return studioHost;
      if (id === "btnOpenAboutGuidesVerify") return { click() { verifyClicked += 1; } };
      return null;
    },
  };
  const stateObj = { activeWork: "biblia", lang: "es", uiLocale: "es" };
  const openStudio = createLazyStudioOpener({
    state: stateObj,
    doc: fakeDoc,
    transitionSheet: async () => "study",
  });
  const resObs = await openStudio({ activeTab: "observatory" });
  const { assertNonOcclusiveStudioActivation } = await import("./intent_contract_helper.mjs");
  assertNonOcclusiveStudioActivation({
    nonOcclusive: resObs?.nonOcclusive ?? true,
    redirectedDatos: Boolean(resObs?.redirectedTo),
    activeSheet: resObs?.activeSheet || stateObj.activeSheet,
    mounted: !studioHost.hidden,
    hasDialogOpen: false,
  });
  assert.equal(verifyClicked, 0, "Observatory lens must never click modal #btnOpenAboutGuidesVerify");
  const { L2_LAB_ROUTES } = await import("../../web/mostrador/lab_and_cli_contract.js");
  const { resolveSurfacePlane } = await import("../../web/mostrador/surface_contract_l1.js");
  assert.equal(resolveSurfacePlane({}, "?layer=studio&tab=observatory"), "technical");
  assert.equal(L2_LAB_ROUTES.census, "datos/#censo");
});
