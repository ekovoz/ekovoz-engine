import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import {
  indexRegionShards,
  listMacroRegions,
  resolveMacroRegionId,
  listCountriesInRegion,
  searchLanguages,
} from "../../web/mostrador/lang_funnel.js";
import { createI18n } from "../../web/mostrador/i18n.js";
import { runModuleWithoutProcess } from "../no_process_runner.mjs";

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
  const { resolveHonestSovereignTier, isVerifiedCanonicalTier0Or1 } = await import(
    "../../web/mostrador/diglossic_chapter_renderer.js"
  );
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
  const { renderMostradorViewportFromState } = await import("../../web/mostrador/mostrador_viewport_dose1.js");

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
  const {
    REGIONAL_BRIDGE_LANGUAGES_10,
    deriveEpistemicSeal,
    resolveRegionalBridgeLanguage21,
    unpackBookEpistemicTier2Bit,
  } = await import("../../web/mostrador/bridge_and_chapter.js");
  const { resolveHonestSovereignTier } = await import(
    "../../web/mostrador/diglossic_chapter_renderer.js"
  );
  const { renderMostradorViewportFromState } = await import(
    "../../web/mostrador/mostrador_viewport_dose1.js"
  );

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
  const { REGIONAL_BRIDGE_LANGUAGES_10, resolveRegionalBridgeLanguage21 } = await import(
    "../../web/mostrador/bridge_and_chapter.js"
  );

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
  const {
    localizeBridgeLangSelectLabels,
    partitionLanguagesTier1AndLongTail,
    renderDecoupledLanguageSelectorHtml,
  } = await import("../../web/mostrador/language_selector_view.js");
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
  assert.equal(funnel.censusHref, "datos/#censo");
  assert.ok(funnel.layer2WorkLanguages.some((l) => l.code === "es" || l.code === "en"));
});
