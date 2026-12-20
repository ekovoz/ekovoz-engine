import * as _imp0 from "node:test";
import * as _imp1 from "node:assert/strict";
import * as _imp2 from "node:fs";
import * as _imp3 from "node:path";
import * as _imp4 from "node:url";
import * as _imp5 from "../../web/mostrador/lang_funnel.js";
import * as _imp6 from "../../web/mostrador/i18n.js";
import * as _imp7 from "../no_process_runner.mjs";
import * as _imp8 from "../../web/mostrador/data_layer_packs.js";
import * as _imp9 from "../../web/mostrador/bridge_and_chapter.js";
import * as _imp10 from "../../web/mostrador/chapter_viewport_and_bridge.js";
import * as _imp11 from "../../web/mostrador/drawer_print.js";
import * as _imp12 from "../../web/mostrador/polyglot_picker_view.js";
import * as _imp13 from "../../web/mostrador/mejorar.js";
import * as _imp14 from "node:zlib";
import * as _imp15 from "../../web/mostrador/data_layer.js";

// === [lang_funnel.test.mjs] ===
{
const test = _imp0.default ?? _imp0;
const assert = _imp1.default ?? _imp1;
const fs = _imp2.default ?? _imp2;
const path = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { indexRegionShards, listMacroRegions, resolveMacroRegionId, listCountriesInRegion, searchLanguages } = _imp5;
const { createI18n } = _imp6;
const { runModuleWithoutProcess } = _imp7;

const __dirname = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../web/mostrador");
const WEB_DIR = path.resolve(__dirname, "..");
const SHARDS_DIR = path.join(WEB_DIR, "shards");

function loadAll12Shards() {
  const shards = [];
  for (let i = 1; i <= 12; i++) {
    const file = path.join(SHARDS_DIR, `region_${String(i).padStart(2, "0")}.json`);
    shards.push(JSON.parse(fs.readFileSync(file, "utf8")));
  }
  return shards;
}

const SAMPLE_CATALOG = {
  languages: [
    {
      code: "en",
      iso639_3: "eng",
      autonym: "English",
      exonym: "Inglés",
      direction: "ltr",
      tier: "open_english_world_english_bible",
      has_text: true,
      has_blocks: true,
    },
    {
      code: "es",
      iso639_3: "spa",
      autonym: "Español",
      exonym: "Español",
      direction: "ltr",
      tier: "historical_public_domain_sec_2_2",
      has_text: true,
      has_blocks: true,
    },
    {
      code: "stp",
      iso639_3: "stp",
      autonym: "O'dam (Tepehuano del Sur)",
      exonym: "Tepehuano del Sur",
      direction: "ltr",
      tier: "seed_draft_field_review_l1_l5",
      has_text: true,
      has_blocks: true,
    },
  ],
};

test("region_shards_total_7164_unique_iso", () => {
  const shards = loadAll12Shards();
  const idx = indexRegionShards(shards, SAMPLE_CATALOG);
  assert.equal(idx.totalUniqueIso, 7164);
});

test("search_finds_stp_by_autonym_exonym_and_iso", () => {
  const region01 = JSON.parse(
    fs.readFileSync(path.join(SHARDS_DIR, "region_01.json"), "utf8"),
  );
  const idx = indexRegionShards([region01], SAMPLE_CATALOG);

  for (const q of ["tepehuano", "odam", "O'dam", "stp"]) {
    const hits = idx.search(q);
    assert.ok(
      hits.some((h) => h.iso639_3 === "stp"),
      `Expected search("${q}") to return stp`,
    );
  }
});

test("catalog_join_marks_stp_as_draft_review", () => {
  const region01 = JSON.parse(
    fs.readFileSync(path.join(SHARDS_DIR, "region_01.json"), "utf8"),
  );
  const idx = indexRegionShards([region01], SAMPLE_CATALOG);
  const stp = idx.byIso.get("stp");
  assert.ok(stp);
  assert.equal(stp.hasText, true);
  assert.equal(stp.isDraft, true);
  assert.equal(stp.tier, "seed_draft_field_review_l1_l5");
});

test("region_labels_come_from_i18n_keys", () => {
  const enCatalog = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "i18n", "en.json"), "utf8"),
  );
  const esCatalog = JSON.parse(
    fs.readFileSync(path.join(WEB_DIR, "i18n", "es.json"), "utf8"),
  );
  const i18nEn = createI18n({ locale: "en", catalog: enCatalog, fallbackCatalog: enCatalog });
  const i18nEs = createI18n({ locale: "es", catalog: esCatalog, fallbackCatalog: enCatalog });

  const regionsEn = listMacroRegions(i18nEn);
  const regionsEs = listMacroRegions(i18nEs);
  assert.equal(regionsEn.length, 12);
  assert.equal(regionsEs.length, 12);
  assert.equal(regionsEn[0].key, "region.1");
  assert.equal(regionsEn[0].label, (enCatalog.messages || enCatalog)["region.1"]);
  assert.equal(regionsEs[0].label, (esCatalog.messages || esCatalog)["region.1"]);
  assert.notEqual(regionsEn[0].label, regionsEs[0].label);
});

test("runs_with_process_undefined", () => {
  const out = runModuleWithoutProcess(
    new URL("../../web/mostrador/lang_funnel.js", import.meta.url).href,
    `
      const idx = mod.indexRegionShards([
        {
          macro_region_id: 1,
          featured_languages: [["stp", "Tepehuano del Sur (O'dam)", "O'dam", "Durango,Mezquital"]]
        }
      ], {
        languages: [{ code: "stp", iso639_3: "stp", tier: "seed_draft_field_review_l1_l5", has_text: true }]
      });
      const hits = idx.search("odam");
      if (hits.length !== 1 || hits[0].iso639_3 !== "stp" || !hits[0].isDraft) {
        throw new Error("Unexpected funnel search result: " + JSON.stringify(hits));
      }
      console.log("OK_NO_PROCESS_FUNNEL");
    `,
  );
  assert.match(out, /OK_NO_PROCESS_FUNNEL/);
});

test("resolves_region_slugs_lists_subregions_and_searches_7164_languages", () => {
  assert.equal(resolveMacroRegionId("americas-mesoamerica"), 1);
  assert.equal(resolveMacroRegionId("oceania-pacific"), 12);
  assert.equal(resolveMacroRegionId("region_06"), 6);

  const shards = loadAll12Shards();
  const idx = indexRegionShards(shards, SAMPLE_CATALOG);

  const subregions1 = listCountriesInRegion(idx, "americas-mesoamerica");
  assert.ok(subregions1.length > 0, "Expected subregions for americas-mesoamerica");
  assert.ok(subregions1.some((s) => /Durango|Mezquital|Mexico|Oaxaca/i.test(s.name)));

  const kgvHits = searchLanguages(idx, "kalamang", 10);
  assert.ok(kgvHits.some((h) => h.iso639_3 === "kgv" && h.sovereignSeal === "TIER_3_4_PIONEER"));

  const stpHits = searchLanguages(idx, "tepehuano", { limit: 10 });
  assert.ok(stpHits.some((h) => h.iso639_3 === "stp" && h.sovereignSeal === "TIER_2_FIELD_DRAFT"));
});

test("R45_SLICE_182_lang_funnel_internal_helpers_demoted", async () => {
  const ns = await import("../../web/mostrador/lang_funnel.js");
  for (const sym of [
    "ISO1_TO_ISO3",
    "ISO3_TO_ISO1",
    "MACRO_REGION_IDS",
    "REGION_SLUG_TO_ID",
    "normalizeLangSearchToken",
    "formatBilingualLangLabel",
    "enrichLanguageTuple",
    "enrichRegionShard",
  ]) {
    assert.equal(ns[sym], undefined, `DEB-R45-08: ${sym} must be module-private`);
  }
  assert.equal(typeof ns.indexRegionShards, "function");
  assert.equal(typeof ns.searchLanguages, "function");
});

test("SLICE_EKO_V2G_11_major_open_languages_never_disguised_as_tier4_gmis_celf250", async () => {
  const { resolveHonestSovereignTier, isVerifiedCanonicalTier0Or1 } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");
  for (const majorLang of ["ar", "zh-Hans", "fr", "pt", "ru", "hi", "bn", "ur", "fa", "id", "tr", "it", "ja", "ko", "sw", "de"]) {
    const readyTier = resolveHonestSovereignTier({
      lang: majorLang,
      navStatus: "ready",
      provenance: { sovereign_tier: "tier1_canonical_human_66" },
    });
    assert.equal(readyTier, "TIER_1_OPEN_CANONICAL_66");
    assert.equal(isVerifiedCanonicalTier0Or1(majorLang, { status: "ready", chapter: { provenance: { sovereign_tier: "tier1_canonical_human_66" } } }), true);

    const offlineTier = resolveHonestSovereignTier({
      lang: majorLang,
      navStatus: "unavailable",
    });
    assert.notEqual(
      offlineTier,
      "TIER_4_GMIS_CELF250",
      `DEBRIS-V2G-03: Tier 1 language ${majorLang} must never be disguised as TIER_4_GMIS_CELF250`,
    );
    assert.equal(offlineTier, "TIER_1_PACK_UNREACHABLE");
  }
  assert.equal(resolveHonestSovereignTier({ lang: "kgv", navStatus: "unavailable" }), "TIER_4_GMIS_CELF250");
});

test("SLICE_EKO_V2H_20_all_16_ebible_packs_earn_seal_verified_and_render_single_xor_article", async () => {
  const { deriveEpistemicSeal } = await import("../../web/mostrador/bridge_and_chapter.js");
  const { renderMostradorViewportFromState } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");

  const ebible16 = ["ar", "bn", "de", "fa", "fr", "hi", "id", "it", "ja", "ko", "pt", "ru", "sw", "tr", "ur", "zh-Hans"];
  for (const code of ebible16) {
    const navRes = {
      status: "ready",
      lang: code,
      provenance: { sovereign_tier: "tier1_canonical_human_66" },
      chapter: {
        verses: { "1": `Texto humano verificado (${code})` },
        provenance: { sovereign_tier: "tier1_canonical_human_66" },
      },
    };
    assert.equal(
      deriveEpistemicSeal(navRes, null),
      "seal.verified",
      `SLICE-EKO-V2H-20: ${code} must earn seal.verified from Frame 0 provenance`,
    );

    const vp = {
      innerHTML: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      getAttribute(k) { return this.attrs[k] ?? null; },
    };
    renderMostradorViewportFromState({
      state: {
        lang: code,
        effectiveCorpusLang: code,
        book: "GEN",
        chapter: 1,
        verse: 1,
        register: "intergeneracional",
        rollMode: "chapter",
        lastNavResult: navRes,
        lastDiglossicContext: null,
        lastDiglossicBridgeHtml: "",
      },
      dataLayer: {},
      i18nInstance: null,
      getEl: (id) => (id === "bibleVerseViewport" ? vp : null),
      targetDoc: {},
      force: true,
    });
    assert.equal(
      (vp.innerHTML.match(/<article\b/g) || []).length,
      1,
      `SLICE-EKO-V2H-20: #bibleVerseViewport must render strictly 1 XOR <article> for ${code}`,
    );
  }
});

test("SLICE_EKO_V2I_20_21_o1_8788b_nibble_table_7164_langs_pt_zhhans_bridges_and_stp_nt_vs_ot_tiers", async () => {
  const { lookupIso639MacroRegionO1 } = await import("../../web/mostrador/lang_funnel.js");
  const { REGIONAL_BRIDGE_LANGUAGES_10, deriveEpistemicSeal, resolveRegionalBridgeLanguage21, unpackBookEpistemicTier2Bit } = await import("../../web/mostrador/bridge_and_chapter.js");
  const { resolveHonestSovereignTier } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");
  const { renderMostradorViewportFromState } = await import("../../web/mostrador/chapter_viewport_and_bridge.js");

  // 1. O(1) 8,788 B nibble table resolves all 7,164 living ISO-639-3 languages with 0 RTT
  const shards = loadAll12Shards();
  let verifiedCount = 0;
  for (const sh of shards) {
    for (const tup of sh.featured_languages) {
      const hit = lookupIso639MacroRegionO1(tup[0]);
      assert.equal(hit.tableByteLength, 8788);
      assert.equal(hit.found, true, `Expected O(1) nibble hit for ${tup[0]}`);
      assert.ok(hit.macroRegionId >= 1 && hit.macroRegionId <= 12);
      verifiedCount += 1;
    }
  }
  assert.equal(verifiedCount, 7164);

  // 2. All 10 Regional Bridge languages (including pt and zh-Hans) are reachable 1:1
  const bridgeCodes = new Set(Object.values(REGIONAL_BRIDGE_LANGUAGES_10).map((b) => b.code));
  for (const expectedBridge of ["es", "en", "pt", "fr", "ru", "ar", "sw", "hi", "zh-Hans", "id"]) {
    assert.equal(
      bridgeCodes.has(expectedBridge),
      true,
      `SLICE-EKO-V2I-21: REGIONAL_BRIDGE_LANGUAGES_10 must include ${expectedBridge}`,
    );
  }
  assert.equal(resolveRegionalBridgeLanguage21({ lang: "aan" }).code, "pt");
  assert.equal(resolveRegionalBridgeLanguage21({ bridgeLang: "zh" }).code, "zh-Hans");
  assert.equal(resolveRegionalBridgeLanguage21({ lang: "kgv" }).code, "en");

  // 3. Tier 3 open portion packs (arp, bre, cha) classify as TIER_3_PORTION_LADDER
  for (const t3 of ["arp", "bre", "cha"]) {
    assert.equal(
      resolveHonestSovereignTier({ lang: t3, navStatus: "ready" }),
      "TIER_3_PORTION_LADDER",
    );
  }

  // 4. stp book_epistemic_tiers (17 B): MAT (idx 39 = 0b01) -> seal.verified + canonical monolingual;
  //    GEN (idx 0 = 0b10) -> seal.draft_review + 2-column Diglossic Bridge
  const stpPacked17 = new Uint8Array(17);
  for (let idx = 0; idx < 66; idx += 1) {
    const bits = idx < 39 ? 0b10 : 0b01;
    stpPacked17[idx >>> 2] |= bits << ((idx & 3) * 2);
  }
  assert.equal(unpackBookEpistemicTier2Bit(stpPacked17, "GEN"), 0b10);
  assert.equal(unpackBookEpistemicTier2Bit(stpPacked17, "MAT"), 0b01);

  const stpMatNav = {
    status: "ready",
    lang: "stp",
    book: "MAT",
    provenance: {
      sovereign_tier: "tier2_nt_human_ot_synthesized",
      book_epistemic_tiers: Array.from(stpPacked17),
    },
    chapter: { verses: { "1": "Jir jichgi'ñ gu u'uan na tu'ii' Abaram." } },
  };
  assert.equal(deriveEpistemicSeal(stpMatNav, null), "seal.verified");

  const stpGenNav = {
    status: "ready",
    lang: "stp",
    book: "GEN",
    provenance: {
      sovereign_tier: "tier2_nt_human_ot_synthesized",
      book_epistemic_tiers: Array.from(stpPacked17),
    },
    chapter: { verses: { "1": "Gio' ba' gu Dios jix bhai' mi' bhaan..." } },
  };
  assert.equal(deriveEpistemicSeal(stpGenNav, null), "seal.draft_review");

  const makeVp = () => ({
    innerHTML: "",
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return this.attrs[k] ?? null; },
  });
  const vpMat = makeVp();
  renderMostradorViewportFromState({
    state: {
      lang: "stp",
      effectiveCorpusLang: "stp",
      book: "MAT",
      chapter: 1,
      verse: 1,
      register: "intergeneracional",
      rollMode: "chapter",
      lastNavResult: stpMatNav,
      lastDiglossicContext: { sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH", macroRegion: 1, bridgeCode: "es", bridgeVerses: { "1": "Libro de la genealogía..." }, gmisRows: [] },
    },
    dataLayer: {},
    i18nInstance: null,
    getEl: (id) => (id === "bibleVerseViewport" ? vpMat : null),
    targetDoc: {},
    force: true,
  });
  assert.equal(vpMat.getAttribute("data-book-epistemic-tier-bits"), "1");
  assert.equal(vpMat.innerHTML.includes('data-xor-view="diglossic"'), false);

  const vpGen = makeVp();
  renderMostradorViewportFromState({
    state: {
      lang: "stp",
      effectiveCorpusLang: "stp",
      book: "GEN",
      chapter: 1,
      verse: 1,
      register: "intergeneracional",
      rollMode: "chapter",
      lastNavResult: stpGenNav,
      lastDiglossicContext: { sovereignTier: "TIER_2_NT_PLUS_OT_SYNTH", macroRegion: 1, bridgeCode: "es", bridgeVerses: { "1": "En el principio..." }, gmisRows: [] },
    },
    dataLayer: {},
    i18nInstance: null,
    getEl: (id) => (id === "bibleVerseViewport" ? vpGen : null),
    targetDoc: {},
    force: true,
  });
  assert.equal(vpGen.getAttribute("data-book-epistemic-tier-bits"), "2");
  assert.equal(vpGen.innerHTML.includes('data-xor-view="diglossic"'), true);
});

test("SLICE_EKO_V2J_14_mostrador_routes_tier4_via_8788b_o1_nibble_table_and_revokes_blob_urls", async () => {
  const { createMostradorController } = await import("../../web/mostrador.js");
  const { lookupIso639MacroRegionO1 } = await import("../../web/mostrador/lang_funnel.js");
  const { REGIONAL_BRIDGE_LANGUAGES_10 } = await import("../../web/mostrador/bridge_and_chapter.js");

  const revoked = [];
  const prevUrl = globalThis.URL;
  globalThis.URL = {
    ...prevUrl,
    revokeObjectURL(u) {
      revoked.push(u);
    },
  };

  try {
    const fakeDataLayer = {
      async loadCatalog() {
        return {
          languages: [{ code: "es" }, { code: "en" }, { code: "sw" }, { code: "zh-Hans" }, { code: "pt" }],
          tier3_portion_languages: [{ code: "arp", sovereign_tier: "tier_3_portion_ladder", macro_region: 2 }],
        };
      },
      async loadMatrixChapter() {
        return { status: "ready", rows: [] };
      },
      async navigate({ lang, book, chapter }) {
        const base = {
          status: lang === "es" || lang === "sw" || lang === "zh-Hans" || lang === "pt" ? "ready" : "unavailable",
          lang,
          book,
          chapter: lang === "es" || lang === "sw" || lang === "zh-Hans" || lang === "pt" ? { verses: { "1": `Texto ${lang}` } } : null,
          verses: [],
          provenance: null,
        };
        return { ...base, stale: false };
      },
      async loadChapter({ lang }) {
        return { status: "ready", lang, verses: { "1": `Puente ${lang}` } };
      },
    };

    const controller = createMostradorController({ dataLayer: fakeDataLayer, doc: null });
    controller.state.dose2ObjectUrl = "blob:stale-dose2";
    controller.state.dose3ObjectUrl = "blob:stale-dose3";
    controller.state.editionObjectUrls = { "01_1col_lectura::es::GEN::1::B01": "blob:stale-ed1" };

    await controller.navigate({ lang: "yor", book: "GEN", chapter: 1 });
    assert.ok(revoked.includes("blob:stale-dose2"));
    assert.ok(revoked.includes("blob:stale-dose3"));
    assert.ok(revoked.includes("blob:stale-ed1"));
    assert.equal(controller.state.dose2ObjectUrl, "");
    const yorRoute = lookupIso639MacroRegionO1("yor");
    assert.equal(controller.state.lastDiglossicContext.macroRegion, yorRoute.macroRegionId);
    assert.equal(
      controller.state.lastDiglossicContext.bridgeCode,
      REGIONAL_BRIDGE_LANGUAGES_10[yorRoute.macroRegionId].code,
    );

    await controller.navigate({ lang: "ams", book: "GEN", chapter: 1 });
    const amsRoute = lookupIso639MacroRegionO1("ams");
    assert.equal(controller.state.lastDiglossicContext.macroRegion, amsRoute.macroRegionId);
    assert.equal(
      controller.state.lastDiglossicContext.bridgeCode,
      REGIONAL_BRIDGE_LANGUAGES_10[amsRoute.macroRegionId].code,
    );

    await controller.navigate({ lang: "mam", book: "GEN", chapter: 1 });
    assert.equal(controller.state.lastDiglossicContext.macroRegion, 1);
    assert.equal(controller.state.lastDiglossicContext.bridgeCode, "es");

    await controller.navigate({ lang: "aan", book: "GEN", chapter: 1 });
    assert.equal(controller.state.lastDiglossicContext.bridgeCode, "pt");
  } finally {
    globalThis.URL = prevUrl;
  }
});

test("SLICE_EKO_V2K_18_r03_fr_lusophone_13_15_pt_and_ekpack_21_plus_tier3_portion_funnel", async () => {
  const { lookupIso639MacroRegionO1, indexRegionShards } = await import("../../web/mostrador/lang_funnel.js");
  const { REGIONAL_BRIDGE_LANGUAGES_10, resolveRegionalBridgeLanguage21 } = await import("../../web/mostrador/bridge_and_chapter.js");

  assert.equal(REGIONAL_BRIDGE_LANGUAGES_10[3].code, "fr");
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 3 }).code, "fr");
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 13 }).code, "pt");
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 14 }).code, "pt");
  assert.equal(resolveRegionalBridgeLanguage21({ macroRegion: 15 }).code, "pt");
  assert.equal(resolveRegionalBridgeLanguage21({ lang: "por" }).code, "pt");
  assert.equal(lookupIso639MacroRegionO1("sw").iso639_3, "swa");

  const realCatalog = JSON.parse(fs.readFileSync(path.join(WEB_DIR, "data", "catalog.json"), "utf8"));
  const shards = loadAll12Shards();
  const idx = indexRegionShards(shards, realCatalog);

  assert.equal(idx.byCode.has("epo"), false, "Artificial language epo must stay excluded from catalog");
  for (const code of ["de", "fr", "pt", "sw", "zh-Hans"]) {
    const rec = idx.byCode.get(code);
    assert.ok(rec, `Missing ${code} from catalog ekpack_languages in lang_funnel`);
    assert.equal(rec.hasText, true, `${code} must expose hasText=true`);
    assert.equal(rec.sovereignSeal, "TIER_1_CANONICAL", `${code} must carry TIER_1_CANONICAL`);
  }
  const activeDynamicList = realCatalog.ekpack_languages || realCatalog.ekpack_languages_21 || [];
  if (activeDynamicList.some((x) => x.code === "ron")) {
    for (const promoted of ["ron", "vie", "ces"]) {
      const rec = idx.byCode.get(promoted);
      assert.ok(rec && rec.hasText, `Dynamic catalog must expose ${promoted}`);
    }
  }
  for (const t3 of ["arp", "bre", "cha"]) {
    const rec = idx.byCode.get(t3);
    assert.ok(rec, `Missing Tier 3 portion ${t3} in lang_funnel`);
    assert.equal(rec.hasText, true, `${t3} must expose hasText=true`);
    assert.equal(rec.sovereignSeal, "TIER_3_PORTION_LADDER", `${t3} must expose TIER_3_PORTION_LADDER`);
  }
  const stpRec = idx.byCode.get("stp");
  assert.equal(stpRec.isDraft, true, "stp canonical_nt_human_ot_draft must retain OT draft status");
  assert.equal(stpRec.sovereignSeal, "TIER_2_FIELD_DRAFT");
});

test("SLICE_EKO_V2LB_01_partial_book_seal_reflects_real_book_count_for_arp_bre_cha", async () => {
  const { createMostradorController } = await import("../../web/mostrador.js");
  const sealAttrs = {};
  const sealEl = {
    textContent: "",
    setAttribute(k, v) { sealAttrs[k] = String(v); },
    getAttribute(k) { return sealAttrs[k] ?? null; },
    removeAttribute(k) { delete sealAttrs[k]; },
  };
  const mockDoc = {
    getElementById(id) {
      return id === "epistemicStatusSeal" ? sealEl : null;
    },
  };
  const partialTiers = (verifiedIndices) => {
    const arr = new Array(17).fill(0xff);
    for (const idx of verifiedIndices) {
      arr[idx >>> 2] &= ~(0b11 << ((idx & 3) * 2));
      arr[idx >>> 2] |= 0b01 << ((idx & 3) * 2);
    }
    return arr;
  };
  const arpTiers = partialTiers([41]);
  const breTiers = partialTiers([39, 40, 41, 42]);
  const ctrl = createMostradorController({
    doc: mockDoc,
    dataLayer: {
      async loadCatalog() {
        return {
          tier3_portion_languages: [
            { code: "arp", canonical_books_present: 1, bookEpistemicTiers: arpTiers },
            { code: "bre", canonical_books_present: 4, bookEpistemicTiers: breTiers },
          ],
        };
      },
      async navigate({ lang, book }) {
        const tiers = lang === "arp" ? arpTiers : breTiers;
        return {
          status: "ready",
          stale: false,
          lang,
          book,
          provenance: { sovereign_tier: "tier_3_portion_ladder", book_epistemic_tiers: tiers },
          chapter: { verses: { "1": "Porción canónica." }, provenance: { sovereign_tier: "tier_3_portion_ladder", book_epistemic_tiers: tiers } },
        };
      },
    },
  });

  await ctrl.navigate({ lang: "arp", book: "LUK", chapter: 1 }, mockDoc);
  assert.equal(sealEl.getAttribute("data-verified-book-count"), "1");
  assert.doesNotMatch(sealEl.textContent, /66/);
  assert.match(sealEl.textContent, /1 Canonical Book|1 Libro Canónico/);

  await ctrl.navigate({ lang: "bre", book: "MAT", chapter: 1 }, mockDoc);
  assert.equal(sealEl.getAttribute("data-verified-book-count"), "4");
  assert.doesNotMatch(sealEl.textContent, /66/);
  assert.match(sealEl.textContent, /4 Canonical Books|4 Libros Canónicos/);

  // GAP-V2LC-04 + ARB-EKOVOZ-113: Navegar arp (1 libro) -> es (66 libros) -> stp (27 libros) sin veneno de caché
  const fullController = createMostradorController({
    doc: mockDoc,
    dataLayer: {
      async loadCatalog() {
        return {
          languages: [{ code: "es", canonical_books_present: 66 }],
          tier3_portion_languages: [{ code: "arp", canonical_books_present: 1, bookEpistemicTiers: arpTiers }],
        };
      },
      async navigate({ lang, book }) {
        if (lang === "arp") {
          return {
            status: "ready",
            stale: false,
            lang,
            book,
            provenance: { sovereign_tier: "tier_3_portion_ladder", book_epistemic_tiers: arpTiers },
            chapter: { verses: { "1": "Porción arp." }, provenance: { sovereign_tier: "tier_3_portion_ladder", book_epistemic_tiers: arpTiers } },
          };
        }
        return {
          status: "ready",
          stale: false,
          lang,
          book,
          provenance: { sovereign_tier: "tier_1_canonical" },
          chapter: { verses: { "1": "En el principio." }, provenance: { sovereign_tier: "tier_1_canonical" } },
        };
      },
    },
  });
  await fullController.navigate({ lang: "arp", book: "LUK", chapter: 1 }, mockDoc);
  assert.equal(sealEl.getAttribute("data-verified-book-count"), "1");
  await fullController.navigate({ lang: "es", book: "GEN", chapter: 1 }, mockDoc);
  assert.equal(sealEl.getAttribute("data-verified-book-count"), "66");
  assert.match(sealEl.textContent, /66 Canonical Books|66 Libros Canónicos/);
});

test("SLICE_EKO_V2LC_A04_lang_funnel_nibble_table_byte_parity_with_rust_bin", async () => {
  const { lookupIso639MacroRegionO1 } = await import("../../web/mostrador/lang_funnel.js");
  const binPath = path.resolve(WEB_DIR, "..", "obras/biblia/polyglot_matrix/iso639_3_region_nibbles.bin");
  const expected = new Uint8Array(fs.readFileSync(binPath));
  assert.equal(expected.length, 8788, "iso639_3_region_nibbles.bin must measure exact 8,788 B");
  const funnelSrc = fs.readFileSync(path.join(WEB_DIR, "mostrador", "lang_funnel.js"), "utf8");
  const m = funnelSrc.match(/ISO639_3_NIBBLE_TABLE_8788_B64\s*=\s*"([^"]+)"/);
  assert.ok(m, "ISO639_3_NIBBLE_TABLE_8788_B64 literal must exist in lang_funnel.js");
  const actual = new Uint8Array(Buffer.from(m[1], "base64"));
  assert.equal(actual.length, 8788, "Decoded Base64 nibble table must equal 8,788 B");
  let diffCount = 0;
  for (let i = 0; i < 8788; i += 1) {
    if (actual[i] !== expected[i]) diffCount += 1;
  }
  assert.equal(diffCount, 0, `Expected 0 byte discrepancies between lang_funnel.js and Rust .bin, found ${diffCount}`);
  assert.equal(lookupIso639MacroRegionO1("agr").isLusophone, false);
  assert.equal(lookupIso639MacroRegionO1("swh").isLusophone, false);
  assert.equal(lookupIso639MacroRegionO1("ind").isLusophone, false);
  assert.equal(lookupIso639MacroRegionO1("por").isLusophone, true);
});

test("SLICE_EKO_EXIT_06_decoupled_language_selector_separates_tier1_longtail_and_sister_works", async () => {
  const { localizeBridgeLangSelectLabels, partitionLanguagesTier1AndLongTail, renderDecoupledLanguageSelectorHtml } = await import("../../web/mostrador/lang_funnel.js");
  const sample = [
    { code: "es", displayLabel: "Español" },
    { code: "en", displayLabel: "English" },
    { code: "stp", displayLabel: "O'dam Tepehuano", sovereignSeal: "TIER_2_FIELD_DRAFT" },
    { code: "kgv", displayLabel: "Kalamang", sovereignSeal: "TIER_3_4_PIONEER" },
    { code: "bn-BD", displayLabel: "বাংলা বাংলাদেশ" },
    { code: "gn", displayLabel: "Guarani" },
  ];
  const bibliaSplit = partitionLanguagesTier1AndLongTail(sample, { activeWork: "biblia", previewEvangelios: false });
  assert.equal(bibliaSplit.counts.tier1Count, 2);
  assert.equal(bibliaSplit.counts.longTailCount, 2);
  assert.equal(bibliaSplit.counts.totalCount, 4);
  assert.equal(bibliaSplit.tier1.some((x) => x.code === "bn-BD" || x.code === "gn"), false);

  const felicesSplit = partitionLanguagesTier1AndLongTail(sample, { activeWork: "felices", previewEvangelios: false });
  assert.equal(felicesSplit.longTail.some((x) => x.code === "bn-BD"), true);

  const html = renderDecoupledLanguageSelectorHtml({ entries: sample, activeLang: "stp", activeWork: "biblia", uiLocale: "es" });
  assert.match(html, /data-tier1-count="2"/);
  assert.match(html, /data-longtail-count="2"/);
  assert.doesNotMatch(html, /bn-BD/);
  assert.doesNotMatch(html, /\bstyle="/i);

  const fakeSelect = { options: [{ value: "", textContent: "Bridge: Auto" }, { value: "es", textContent: "Bridge: ES" }] };
  localizeBridgeLangSelectLabels(fakeSelect, "es");
  assert.equal(fakeSelect.options[0].textContent, "Puente: Automático");
  assert.equal(fakeSelect.options[1].textContent, "Puente: ES");
});

test("S_SE1_07_alt_names_and_macrolanguage_search_recall", async () => {
  const { indexRegionShards, searchLanguages } = await import("../../web/mostrador/lang_funnel.js");
  const r1 = JSON.parse(fs.readFileSync(path.resolve(WEB_DIR, "shards/region_01.json"), "utf8"));
  const r7 = JSON.parse(fs.readFileSync(path.resolve(WEB_DIR, "shards/region_07.json"), "utf8"));
  const r9 = JSON.parse(fs.readFileSync(path.resolve(WEB_DIR, "shards/region_09.json"), "utf8"));
  const catalog = JSON.parse(fs.readFileSync(path.resolve(WEB_DIR, "data/catalog.json"), "utf8"));
  const idx = indexRegionShards([r1, r7, r9], catalog);

  const byLocalAlt = searchLanguages(idx, "Af-Soomaali", { limit: 5 });
  assert.ok(byLocalAlt.some((r) => r.iso639_3 === "som"), "alt_names search for Af-Soomaali must match som");

  const byMacro = searchLanguages(idx, "pus", { limit: 10 });
  assert.ok(byMacro.some((r) => r.iso639_3 === "pbt" || r.iso639_3 === "pbu" || r.iso639_3 === "pus"), "macrolanguage pus must recall Pashto varieties");
});

test("SLICE-HIG17B-06: zero-typing 3-layer funnel and no wildcard Oceania fallback", async () => {
  const { buildZeroTyping3LayerFunnel } = await import("../../web/mostrador/lang_funnel.js");
  assert.equal(resolveMacroRegionId(""), null);
  assert.equal(resolveMacroRegionId("unknown-slug"), null);
  assert.equal(resolveMacroRegionId("oceania-pacific"), 12);

  const shards = loadAll12Shards();
  const idx = indexRegionShards(shards, SAMPLE_CATALOG);
  const funnel = buildZeroTyping3LayerFunnel(idx, {
    navigatorLanguages: ["es-MX", "en-US"],
    timeZone: "America/Mexico_City",
    activeWork: "biblia",
  });
  assert.equal(funnel.layers, 3);
  assert.equal(funnel.requiresTyping, false);
  assert.ok(funnel.layer0LocalShelf.length >= 2);
  assert.equal(funnel.layer1MacroRegions.length, 12);
  assert.ok(funnel.layer2WorkLanguages.length <= 12, "b in [6, 12] ceiling must cap layer2WorkLanguages");
  assert.equal(funnel.censusHref, "datos/#censo");
  assert.ok(funnel.layer2WorkLanguages.some((l) => l.code === "es" || l.code === "en"));
});
}

// === [language_capability_core.test.mjs] ===
{
const { describe, it } = _imp0;
const assert = _imp1.default ?? _imp1;
const fs = _imp2.default ?? _imp2;
const path = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { SUPPORTED_I18N_LOCALES, getHostedCorpusCount, isHostedCorpusLanguage, loadSeBridgeIndexSingleFlight, pickSupportedAssetLocale, resolveLanguageCapabilities } = _imp5;
const { CORE_WEB_BOOK_NAMES_LANGS } = _imp8;
const { ensureVehicularBridgesLoaded, resolveRegionalBridgeLanguage21 } = _imp9;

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
}

// === [polyglot_7k_and_workshop_v3.test.mjs] ===
{
const assert = _imp1.default ?? _imp1;
const fs = _imp2.default ?? _imp2;
const path = _imp3.default ?? _imp3;
const test = _imp0.default ?? _imp0;
const { fileURLToPath } = _imp4;
const { resolveSelectableBridgeLang } = _imp10;
const { hydrateImproveDrawerPanel } = _imp11;
const { POLYGLOT_RECYCLED_WINDOW_CAP, bindCorpusPolyglotAndUiPreferences, renderPolyglotRecycledWindow } = _imp12;
const { renderWorkshopSubmitTrayHtml } = _imp13;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("SLICE_V3HIG_10: stage_dom_bindings <= 1400 LOC, uiLocale en languagePickerDialog y ventana reciclada <= 12 filas", async () => {
  const bindingsLoc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/stage_dom_bindings.js"), "utf8").split(/\r?\n/).length;
  assert.ok(bindingsLoc <= 1400, `stage_dom_bindings.js must be <= 1400 LOC, got ${bindingsLoc}`);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  const topIdx = indexHtml.indexOf('id="sovereignTopBar"');
  const popIdx = indexHtml.indexOf('id="appearancePopover"');
  const appBtnIdx = indexHtml.indexOf('id="btnAppearanceMenu"');
  const langDlgIdx = indexHtml.indexOf('id="languagePickerDialog"');
  const ulsIdx = indexHtml.indexOf('id="ulsTriggerBtn"');
  assert.ok(topIdx > 0 && appBtnIdx > topIdx && appBtnIdx < popIdx && langDlgIdx > popIdx && ulsIdx > langDlgIdx, "Standalone Aa trigger sits in top bar and #ulsTriggerBtn lives inside #languagePickerDialog (D05/D08)");
  assert.match(indexHtml, /id="bibleBridgeLangSelect"/);
  assert.match(indexHtml, /id="polyglotRecycledListHost"/);

  const synthetic80 = Array.from({ length: 80 }, (_, i) => ({
    code: `l${i}`,
    iso639_3: `l${String(i).padStart(2, "0")}`,
    displayLabel: `Lang ${i}`,
  }));
  const created = [];
  const host = {
    children: [],
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    appendChild(el) { this.children.push(el); created.push(el); },
  };
  const doc = {
    createElement: (tag) => ({
      tag,
      hidden: false,
      textContent: "",
      attrs: {},
      setAttribute(k, v) { this.attrs[k] = String(v); },
      removeAttribute(k) { delete this.attrs[k]; },
    }),
  };
  const rendered = renderPolyglotRecycledWindow(host, synthetic80, { activeLang: "l5", targetDoc: doc });
  assert.equal(rendered.length, POLYGLOT_RECYCLED_WINDOW_CAP);
  assert.equal(created.length, POLYGLOT_RECYCLED_WINDOW_CAP);
  renderPolyglotRecycledWindow(host, synthetic80.slice(0, 12), { activeLang: "l1", targetDoc: doc });
  assert.equal(created.length, POLYGLOT_RECYCLED_WINDOW_CAP, "DOM pool must be recycled without allocating extra nodes");

  let navArgs = null;
  const listeners = {};
  const bridgeNode = { value: "en", addEventListener(ev, fn) { listeners[ev] = fn; } };
  const st = { book: "JHN", chapter: 1, lang: "fr", register: "bilingue" };
  bindCorpusPolyglotAndUiPreferences({
    state: st,
    dataLayer: null,
    targetDoc: { getElementById: (id) => (id === "bibleBridgeLangSelect" ? bridgeNode : null) },
    getEl: (id) => (id === "bibleBridgeLangSelect" ? bridgeNode : null),
    navigate: async (args) => { navArgs = args; },
    setUiLocale: async () => { },
  });
  await listeners.change?.({ target: { value: "ar" } });
  assert.equal(st.bridgeLang, "ar");
  assert.deepEqual(navArgs, { lang: "fr", register: "bilingue" });

  const pickerSrc = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador/polyglot_picker_view.js"), "utf8");
  assert.match(pickerSrc, /projectOnDemandSilWindow/);
  assert.match(pickerSrc, /windowHost\.hidden\s*=\s*true/);

  // D3-HIG12: ISO deduplication (stp 1x), #bibleSelectLang preserved during search, no #btnCorpusOfflineDownload gateway
  assert.doesNotMatch(indexHtml, /id="btnCorpusOfflineDownload"/);
  assert.doesNotMatch(pickerSrc, /langSelect\.innerHTML\s*=/);
  const stpSearchHost = { children: [], attrs: {}, hidden: false, innerHTML: "", setAttribute(k, v) { this.attrs[k] = String(v); }, appendChild(c) { this.children.push(c); }, addEventListener() { } };
  const fakeLangSel = { value: "es", innerHTML: '<option value="es">ES</option><option value="stp">STP</option>', addEventListener() { } };
  let filterHandler = null;
  const fakeFilterInp = { value: "", addEventListener(ev, fn) { if (ev === "input") filterHandler = fn; } };
  const mockGet = (id) => ({ quickLangFilterInput: fakeFilterInp, polyglotRecycledListHost: stpSearchHost, bibleSelectLang: fakeLangSel }[id] || null);
  bindCorpusPolyglotAndUiPreferences({
    state: { lang: "es", uiLocale: "es" },
    dataLayer: {
      async loadCatalog() {
        return {
          languages: [
            { code: "stp", iso639_3: "stp", name: "Southeastern Tepehuan", displayLabel: "O'dam (stp)" },
            { code: "stp", iso639_3: "stp", name: "O'dam SIL", displayLabel: "O'dam Tepehuano (stp)" },
          ],
        };
      },
      async loadAllRegionShards() { return []; },
    },
    targetDoc: { getElementById: mockGet },
    getEl: mockGet,
    navigate: async () => { },
    setUiLocale: async () => { },
  });
  await filterHandler?.({ target: { value: "stp" } });
  const visibleStp = stpSearchHost.innerHTML.match(/data-corpus-lang="stp"/g) || [];
  assert.equal(visibleStp.length, 1, "stp must be deduplicated strictly to 1 entry in SIL search");
  assert.match(fakeLangSel.innerHTML, /value="es"/, "#bibleSelectLang options must never be overwritten during search");
});

test("SLICE_V3HIG_11: resolveSelectableBridgeLang soporta cualquier par .ekpack (fr<->ar) y puente regional Tier 4", () => {
  assert.equal(resolveSelectableBridgeLang({ curLang: "fr", state: { bridgeLang: "ar" } }), "ar");
  assert.equal(resolveSelectableBridgeLang({ curLang: "zh-Hans", state: { bridgeLang: "de" } }), "de");
  const lusophoneTier4 = resolveSelectableBridgeLang({ curLang: "xwa" });
  assert.equal(typeof lusophoneTier4, "string");
  assert.ok(lusophoneTier4.length >= 2);
});

test("SLICE_V3HIG_12: Taller unificado apunta al selector global sin duplicar conmutadores de idioma", async () => {
  const trayAr = renderWorkshopSubmitTrayHtml({ lang: "ar", uiLocale: "en", trayItems: [] });
  assert.match(trayAr, /data-lang="ar"/);
  assert.doesNotMatch(trayAr, /id="tallerExtraLangSelect"/);

  const catalogEl = { id: "tallerArtifactsCatalog", innerHTML: "", addEventListener() { } };
  const dynamicEl = { id: "tallerArtifactsDynamicList", innerHTML: "" };
  const containerEl = { innerHTML: "", attrs: {}, setAttribute(k, v) { this.attrs[k] = String(v); }, removeAttribute() { } };
  const els = new Map([
    ["tallerArtifactsCatalog", catalogEl],
    ["tallerArtifactsDynamicList", dynamicEl],
    ["socraticElicitorContainer", containerEl],
    ["cascadeImpactPreviewList", { innerHTML: "" }],
  ]);
  const mod = await import("../../web/mostrador/mejorar.js");
  await hydrateImproveDrawerPanel({
    state: {
      lang: "ar",
      uiLocale: "es",
      book: "JHN",
      chapter: 1,
      verse: 1,
      activeSheet: "field",
      activeSubtabBySheet: { field: "audit" },
      lastNavResult: { chapter: { verses: { 1: "في البدء" } } },
    },
    targetDoc: { getElementById: (id) => els.get(id) || null, querySelectorAll: () => [] },
    getEl: (id) => els.get(id) || null,
    getI18n: () => null,
    loadImproveModule: async () => mod,
    dataLayer: {
      async loadFieldWorkshopData() { return null; },
      async loadElicitationLadder250() { return []; },
      async loadChapterMatrix() { return { rows: [] }; },
    },
  });
  assert.equal(containerEl.attrs["data-field-workshop-lang"], "ar");
  assert.equal(containerEl.attrs["data-taller-32-packs"], "32");
  assert.equal(containerEl.attrs["data-eight-locks"], "8");
  assert.match(dynamicEl.innerHTML, /id="workshopSubmitPanel"/);

  const { renderEditorialAuditAttestationHtml } = await import("../../web/datos/authenticity_lab.js");
  const attNoFlag = renderEditorialAuditAttestationHtml({ uiLocale: "es" });
  assert.match(attNoFlag, /id="observatoryAuditTelemetryDetails"/, "Observatory 7K telemetry must render without ?plane=technical");
});

test("SLICE_R11_UI_LANG_SWAP: clicking #ulsTriggerBtn swaps trigger in place with #langSelect and calls showPicker", () => {
  const listeners = new Map();
  let pickerOpened = 0;
  let localeSet = "";
  const trigger = {
    hidden: false,
    attrs: {},
    setAttribute(k, v) { this.attrs[k] = String(v); },
    focus() {},
    addEventListener(ev, fn) { listeners.set(`trigger:${ev}`, fn); },
  };
  const selectEl = {
    hidden: true,
    value: "en",
    focus() {},
    showPicker() { pickerOpened += 1; },
    addEventListener(ev, fn) { listeners.set(`select:${ev}`, fn); },
  };
  const getEl = (id) => (id === "ulsTriggerBtn" ? trigger : id === "langSelect" ? selectEl : null);
  bindCorpusPolyglotAndUiPreferences({
    state: { lang: "es", uiLocale: "es" },
    dataLayer: null,
    targetDoc: { getElementById: getEl },
    getEl,
    setUiLocale: async (loc) => { localeSet = loc; },
  });
  listeners.get("trigger:click")();
  assert.equal(trigger.hidden, true);
  assert.equal(selectEl.hidden, false);
  assert.equal(pickerOpened, 1);
  listeners.get("select:blur")();
  assert.equal(trigger.hidden, false);
  assert.equal(selectEl.hidden, true);
});

test("S_SE1_08_scriptureearth_bridge_banner_localization_and_r3_filter", async () => {
  const { renderScriptureEarthBridgeBannerHtml } = await import("../../web/mostrador/polyglot_picker_view.js");
  const { lookupSeBridgeForIso, SE_CAP_BITS } = await import("../../web/mostrador/lang_funnel.js");
  const seIdx = {
    schema: "se-bridge-v1",
    items: {
      tuk: [2104, SE_CAP_BITS.SAB_TEXT | SE_CAP_BITS.APP | SE_CAP_BITS.MULTI_ROD],
      acm: [625, SE_CAP_BITS.VIDEO | SE_CAP_BITS.YOUVERSION | SE_CAP_BITS.GRN],
    },
  };
  const mTuk = lookupSeBridgeForIso(seIdx, "tuk", { uiLocale: "ru", regime: "R5", ooniSeStatus: "ok" });
  assert.ok(mTuk && mTuk.url === "https://scriptureearth.org/00rus.php?idx=2104");
  const html = renderScriptureEarthBridgeBannerHtml(mTuk, { uiLocale: "ru", langLabel: "Türkmen (tuk)" });
  assert.match(html, /target="_blank" rel="noopener noreferrer"/);
  assert.match(html, /https:\/\/scriptureearth\.org\/00rus\.php\?idx=2104/);
  assert.equal(lookupSeBridgeForIso(seIdx, "acm", { uiLocale: "ar", regime: "R3" }), null);
  assert.equal(renderScriptureEarthBridgeBannerHtml(null), "");
});

test("SLICE_H17A_01: auth audit dialog hydrates on whitespace-only host and geo selects auto-populate", async () => {
  const { bindChromeAndPlaneEvents } = await import("../../web/mostrador/surface_compositor.js");
  const listeners = new Map();
  const auditSummary = { innerHTML: "" };
  const auditDialog = { open: false, showModal() { this.open = true; }, close() { this.open = false; } };
  const auditBtn = { addEventListener(ev, fn) { listeners.set(ev, fn); } };
  const statusEl = { innerHTML: "   " };
  const els = new Map([
    ["btnOpenAboutGuidesVerify", auditBtn],
    ["authenticityAuditDialog", auditDialog],
    ["authenticityAuditSummaryNote", auditSummary],
    ["editorialAuditStatusPanel", statusEl],
  ]);
  bindChromeAndPlaneEvents({
    state: { lang: "es", uiLocale: "es" },
    targetDoc: { getElementById: (id) => els.get(id) || null, activeElement: null },
    getEl: (id) => els.get(id) || null,
    syncUrlFromState: () => {},
  });
  listeners.get("click")?.();
  assert.equal(auditDialog.open, true);
  assert.match(auditSummary.innerHTML, /Verificación Local|Authenticity/);

  const { mountCensusGeoExplorer } = await import("../../web/datos/census_geo_explorer.js");
  const regSel = { innerHTML: "", value: "", options: [], addEventListener() {} };
  const countrySel = { innerHTML: "", value: "", options: [], addEventListener() {} };
  const explorer = mountCensusGeoExplorer({
    state: { lang: "es", uiLocale: "es", regionCode: 1 },
    dataLayer: {
      async loadCatalog() { return { languages: [{ code: "es", iso639_3: "spa", macroRegionId: 1, country: "MX" }] }; },
      async loadAllRegionShards() { return [{ macro_region_id: 1, languages: [{ code: "es", iso639_3: "spa", subregion: "Mexico" }] }]; },
    },
    targetDoc: { getElementById: (id) => (id === "bibleSelectRegion" ? regSel : id === "bibleSelectCountry" ? countrySel : null) },
    getEl: (id) => (id === "bibleSelectRegion" ? regSel : id === "bibleSelectCountry" ? countrySel : null),
  });
  await explorer.hydrate();
  assert.match(regSel.innerHTML, /<option value="1"/);
});

test("SLICE_V3HIG_10B: contextual country Noah's Ark card lives in census_geo_explorer.js and L1 links to datos/#censo", async () => {
  const { renderCountryContextCardHtml } = await import("../../web/datos/census_geo_explorer.js");
  const cardHtml = renderCountryContextCardHtml({
    countryEntry: {
      iso2: "EG",
      name_es: "Egipto",
      name_en: "Egypt",
      population: 116538000,
      status: "vehicular_only",
      matched_bridge_iso3: "arb",
      primary_l1_iso3: ["arz"],
    },
    licensingTargets: [{ iso639_3: "arz", l1_speakers: 76000000 }],
    ooniSeStatus: "blocked",
    uiLocale: "es",
  });
  assert.match(cardHtml, /data-country-context-iso2="EG"/);
  assert.match(cardHtml, /Solo puente vehicular regional/);
  assert.match(cardHtml, /Licencia restrictiva: ARZ/);
  assert.match(cardHtml, /Espejo local recomendado/);
  assert.doesNotMatch(cardHtml, />OONI:/);
  assert.match(cardHtml, /datos\/\?territory=EG&amp;ui=es#cobertura/);

  const indexHtml = fs.readFileSync(path.join(REPO_ROOT, "web/index.html"), "utf8");
  assert.match(indexHtml, /id="linkMoreDataPortal"[^>]*href="datos\/"/);
  assert.doesNotMatch(indexHtml, /id="linkOpenCensusFromFunnel"/);
  assert.doesNotMatch(indexHtml, /id="bibleGeoFunnel"/);
  assert.doesNotMatch(indexHtml, /id="corpusCountryContextCard"/);
});
}

// === [unhosted_language_journey.test.mjs] ===
{
const { describe, it } = _imp0;
const assert = _imp1.default ?? _imp1;
const fs = _imp2.default ?? _imp2;
const path = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { gzipSync } = _imp14;
const { ensureSupportedLocaleAssetsLoaded, loadSeBridgeIndexSingleFlight } = _imp5;
const { STATUS, createDataLayer } = _imp15;
const { ensureVehicularBridgesLoaded, resolveRegionalBridgeLanguage21 } = _imp9;
const { indexRegionShards, searchLanguages } = _imp5;
const { lookupSeBridgeForIso } = _imp5;
const { bindCorpusPolyglotAndUiPreferences, renderScriptureEarthBridgeBannerHtml } = _imp12;
const { renderProgressiveTwoStrataDiglossicBridge } = _imp10;
const { renderMostradorViewportFromState } = _imp10;

const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function diskJsonSource(requestedLog = []) {
  return {
    async getJson(rel) {
      requestedLog.push(rel);
      const p = path.join(REPO_ROOT, "web", rel);
      if (fs.existsSync(p)) {
        return JSON.parse(fs.readFileSync(p, "utf8"));
      }
      throw new Error(`Unexpected 404 for ${rel}`);
    },
    async getBytes() { return null; },
  };
}

describe("OLA-LC1 E2E Oracle: unhosted language journey (tzh, hch/Wixarika, amh)", () => {
  it("D6_LC_zero_404_specs_for_unhosted_catalog_languages_tzh_hch_amh", async () => {
    const requestedUrls = [];
    const instrumentedFetch = async (url) => {
      requestedUrls.push(String(url));
      const rel = String(url).replace(/^\.?\//, "");
      const diskPath = path.join(REPO_ROOT, "web", rel);
      if (!fs.existsSync(diskPath)) {
        throw new Error(`Unexpected speculative 404 fetch: ${url}`);
      }
      return { ok: true, json: async () => JSON.parse(fs.readFileSync(diskPath, "utf8")) };
    };

    const dlReqs = [];
    const layer = createDataLayer({ source: diskJsonSource(dlReqs), cacheLimit: 16 });
    for (const iso of ["tzh", "hch", "amh"]) {
      await ensureSupportedLocaleAssetsLoaded({
        loc: iso,
        uiCache: new Map(),
        felicesCache: new Map(),
        fetchImpl: instrumentedFetch,
      });
      const bn = await layer.loadBookNames(iso);
      const ui = await layer.loadUiCatalog(iso);
      assert.equal(bn, null);
      assert.equal(ui, null);
    }

    const forbidden = /(?:i18n|felices|book_names)\/(?:tzh|hch|amh)\.json/;
    for (const u of [...requestedUrls, ...dlReqs]) {
      assert.doesNotMatch(u, forbidden, `Speculative 404 request detected: ${u}`);
    }
  });

  it("D3_D5_D7_single_flight_amh_english_bridge_and_reader_se_banner_continuity", async () => {
    const seIndexPath = path.join(REPO_ROOT, "web/data/se_bridge_index.json");
    const vbPath = path.join(REPO_ROOT, "web/data/vehicular_bridges.json");
    const shards = Array.from({ length: 12 }, (_, idx) => {
      const f = path.join(REPO_ROOT, `web/shards/region_${String(idx + 1).padStart(2, "0")}.json`);
      return JSON.parse(fs.readFileSync(f, "utf8"));
    });
    const regionIdx = indexRegionShards(shards, { languages: [] });
    assert.ok(searchLanguages(regionIdx, "Wixarika").some((x) => x.iso639_3 === "hch"));

    let seFetches = 0;
    const seFetch = async () => {
      seFetches += 1;
      await new Promise((r) => setTimeout(r, 10));
      return { ok: true, json: async () => JSON.parse(fs.readFileSync(seIndexPath, "utf8")) };
    };
    const batch = await Promise.all(Array.from({ length: 6 }, () => loadSeBridgeIndexSingleFlight(seFetch)));
    assert.equal(seFetches, 1);
    const seIdx = batch[0];

    await ensureVehicularBridgesLoaded(async () => ({
      ok: true,
      json: async () => JSON.parse(fs.readFileSync(vbPath, "utf8")),
    }));
    const amhBridge = resolveRegionalBridgeLanguage21({ lang: "amh" });
    assert.equal(amhBridge.code, "en");
    assert.notEqual(amhBridge.code, "fr");

    const expectedIdx = { tzh: "179", hch: "60", amh: "639" };
    for (const iso of ["tzh", "hch", "amh"]) {
      const match = lookupSeBridgeForIso(seIdx, iso, { uiLocale: "es", regime: "R1", ooniSeStatus: "ok" });
      const banner = renderScriptureEarthBridgeBannerHtml(match, { uiLocale: "es", langLabel: iso.toUpperCase() });
      assert.match(banner, new RegExp(`https://scriptureearth\\.org/00spa\\.php\\?idx=${expectedIdx[iso]}`));

      const viewport = {
        attributes: {},
        innerHTML: "",
        setAttribute(k, v) { this.attributes[k] = String(v); },
        querySelector() { return null; },
      };
      renderMostradorViewportFromState({
        state: {
          book: "JHN",
          chapter: 1,
          verse: 1,
          lang: iso,
          uiLocale: "es",
          register: "normal",
          lastNavResult: { status: STATUS.UNAVAILABLE, reason: "pack_not_found", chapter: null },
          lastSeBridgeBannerHtml: banner,
          lastDiglossicBridgeHtml: "",
        },
        escapeHtml: (s) => String(s),
        getEl: (id) => (id === "bibleVerseViewport" ? viewport : null),
        targetDoc: null,
        i18nInstance: { locale: "es", t: (k) => k },
        force: true,
      });
      assert.match(viewport.innerHTML, /data-se-bridge-reader-banner="true"/);
      assert.match(viewport.innerHTML, new RegExp(`00spa\\.php\\?idx=${expectedIdx[iso]}`));
    }
  });

  it("D8_D9_D4_humanized_gmis_summary_css_containment_and_263_labels", async () => {
    const html = renderProgressiveTwoStrataDiglossicBridge({
      lang: "tzh",
      book: "JHN",
      chapter: 1,
      selectedVerse: 1,
      register: "normal",
      sovereignTier: "TIER_4_GMIS_CELF250",
      macroRegion: 1,
      bridgeVerses: { "1": "En el principio era el Verbo.", "3": "Todas las cosas por él fueron hechas." },
      gmisRows: [
        {
          verse: 1,
          c05_orig_text: "Ἐν ἀρχῇ",
          c08_morph_code: "PREP N-DSF",
          c13_nsm_65: "NSM_65:LN:67.65;CONCEPTICON:1505_BEGINNING|EVENT ACTION( )|SDBH:006642001001000|PRIM:TIEMPO CUANDO HAY LUZ[G0746]|CLICS3:START~BEGIN",
        },
        {
          verse: 3,
          c05_orig_text: "πάντα",
          c08_morph_code: "CONJ",
          c13_nsm_65: "FUNC:PREP|FUNC:CONJ|FUNC:REL",
        },
      ],
    });
    assert.match(html, /data-maternal-stratum="GMIS_SCAFFOLD"/);
    assert.match(html, /data-epistemic-honesty="ZERO_SYNTHETIC_BIBLE"/);
    const summaries = [...html.matchAll(/<summary[^>]*diglossic-foveal-summary[^>]*>([\s\S]*?)<\/summary>/g)].map((m) => m[1]);
    assert.equal(summaries.length, 2, "Both verse 1 and verse 3 summaries must render");
    assert.match(summaries[0], /Tiempo cuando hay luz/);
    assert.doesNotMatch(
      summaries[0],
      /(?:NSM_65:|CONCEPTICON:|SDBH:|LN:\d|MACULA:|PRIM:|CLICS3:|FUNC:|EVENT\s+ACTION|OBJECT\s+SUBSTANCE|BEGINNING)/i,
    );
    assert.match(summaries[1], /Borrador comunitario/);
    assert.doesNotMatch(summaries[1], /FUNC:/i);

    const drawer = {
      open: true,
      attrs: {},
      removeAttribute(k) { delete this.attrs[k]; },
      addEventListener() {},
    };
    const corpusBtn = {
      attrs: { "aria-expanded": "true" },
      setAttribute(k, v) { this.attrs[k] = String(v); },
    };
    let hostClickHandler = null;
    const windowHost = {
      addEventListener(ev, fn) { if (ev === "click") hostClickHandler = fn; },
    };
    let navigatedLang = null;
    const els = {
      languagePickerDialog: drawer,
      bibleLanguageAndRegisterDrawer: drawer,
      sovereignCorpusLangBtn: corpusBtn,
      polyglotRecycledListHost: windowHost,
    };
    bindCorpusPolyglotAndUiPreferences({
      state: { activeWork: "biblia", lang: "es", uiLocale: "es", register: "normal", _packs24HydratedFromManifest: true },
      dataLayer: null,
      targetDoc: {},
      getEl: (id) => els[id] || null,
      navigate: async ({ lang }) => { navigatedLang = lang; },
    });
    assert.equal(typeof hostClickHandler, "function");
    await hostClickHandler({ target: { getAttribute: (k) => (k === "data-corpus-lang" ? "tzh" : null) } });
    assert.equal(navigatedLang, "tzh");
    assert.equal(drawer.open, false);
    assert.equal(corpusBtn.attrs["aria-expanded"], "false");

    const css = fs.readFileSync(path.join(REPO_ROOT, "web/mostrador.css"), "utf8");
    assert.ok(gzipSync(Buffer.from(css, "utf8"), { level: 9 }).length <= 12288);
    assert.match(css, /\.diglossic-parallel-row>\*[^}]*min-width:0/);
    assert.match(css, /overflow-wrap:anywhere/);

    const esJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/es.json"), "utf8"));
    const enJson = JSON.parse(fs.readFileSync(path.join(REPO_ROOT, "web/i18n/en.json"), "utf8"));
    assert.match(esJson.messages["corpus.verified.heading"], /\(262\)/);
    assert.match(enJson.messages["corpus.verified.heading"], /\(262\)/);
    assert.doesNotMatch(esJson.messages["corpus.verified.heading"], /\(100\)/);
  });
});
}

// === [scriptureearth_bridge.test.mjs] ===
{
const test = _imp0.default ?? _imp0;
const assert = _imp1.default ?? _imp1;
const fs = _imp2.default ?? _imp2;
const path = _imp3.default ?? _imp3;
const { fileURLToPath } = _imp4;
const { SE_CAP_BITS, SE_NAV_BY_LOCALE, buildScriptureEarthUrl, formatSeCapabilityBadges, lookupSeBridgeForIso, resolveCanonicalIso3Candidates, shouldSurfaceSeBridge } = _imp5;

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

test("SLICE_MA_B05: drawer_study <= 1400 LOC, visible 5..18 word pager, native SE+OONI+vehicular_bridges banner", async () => {
  const studyLoc = fs.readFileSync(path.join(ROOT, "web/mostrador/drawer_study.js"), "utf8").split(/\r?\n/).length;
  assert.ok(studyLoc <= 1400, `drawer_study.js must be <= 1400 LOC (got ${studyLoc})`);

  const { renderStudyWordPagerHtml } = await import("../../web/mostrador/estudio.js");
  const pagerHtml = renderStudyWordPagerHtml({ page: 1, totalPages: 1, totalItems: 6, startIndex: 0, endIndex: 6, pageSize: 18, uiLocale: "es" });
  assert.match(pagerHtml, /id="studyWordPagerBar"/);
  assert.match(pagerHtml, /data-study-pager-window="5-18"/);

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
}
